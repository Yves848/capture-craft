//! Les raccourcis globaux : le principal — `⇧⌘4` sous macOS, `Impr. écran` sous Windows et
//! Linux —, et celui de chaque préréglage (issue #34, ADR 0035).
//!
//! Sur un clavier AZERTY de Mac, le `4` est la valeur majuscule de la touche `'` : `⇧⌘4`
//! se tape donc tel quel, `⇧` faisant déjà partie de l'accord.
//!
//! La panne silencieuse : **le raccourci déjà pris**. Sous macOS, `⇧⌘4` appartient au
//! système tant qu'on ne l'a pas désactivé, et l'enregistrement du nôtre réussit quand
//! même — c'est la capture du système qui part. Sous Windows 11, `Impr. écran` ouvre l'Outil
//! Capture par défaut. Ni l'un ni l'autre ne se voit à l'enregistrement : on lit le réglage
//! du système, et [`juger`] dit ce qu'il en est — à l'accueil, que l'utilisateur voit à
//! chaque lancement. Le raccourci d'un préréglage se juge de même ([`juger_un_prereglage`]) :
//! refusé, ou gardé par macOS, il se dit à l'accueil et sous son préréglage.

use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};

use ccraft_coeur::{Accord, Modificateur, Touche};
use eframe::egui;
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

use crate::langue::tr;
use crate::selection::verrou;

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
            Verdict::Pret => (tr().raccourci.pret)(touche),
            Verdict::PrisParLeSysteme { reglage } => {
                (tr().raccourci.pris_par_le_systeme)(touche, reglage)
            }
            Verdict::Refuse { raison, conseil } => match conseil {
                Some(conseil) => (tr().raccourci.refuse_avec_conseil)(touche, raison, conseil),
                None => (tr().raccourci.refuse)(touche, raison),
            },
            Verdict::Incertain { raison } => (tr().raccourci.incertain)(touche, raison),
        }
    }

    /// Une phrase pour le raccourci `touche` du préréglage `nom`, à l'accueil et sous le
    /// préréglage : ce qu'il faut faire pour qu'il marche.
    pub fn phrase_de_prereglage(&self, nom: &str, touche: &str) -> String {
        let r = &tr().raccourci;
        match self {
            Verdict::Pret => (r.prereglage_pret)(nom, touche),
            Verdict::PrisParLeSysteme { reglage } => (r.prereglage_pris)(nom, touche, reglage),
            Verdict::Refuse { raison, conseil } => {
                (r.prereglage_refuse)(nom, touche, raison, conseil.unwrap_or(r.autre_raccourci))
            }
            Verdict::Incertain { raison } => (r.prereglage_incertain)(nom, touche, raison),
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
    // Le réglage qui rend la touche, à dire mot pour mot, dans la langue du système.
    let r = &tr().raccourci;
    match (systeme, enregistrement) {
        // macOS accepte l'enregistrement d'un raccourci que le système garde : seul le
        // réglage dit qui recevra la touche.
        (Systeme::MacOs, Ok(())) if le_systeme_la_garde => Verdict::PrisParLeSysteme {
            reglage: r.reglage_macos,
        },
        (Systeme::MacOs, Ok(())) => match reglage {
            EtatSysteme::Illisible(e) => Verdict::Incertain {
                raison: (r.reglage_macos_illisible)(e),
            },
            _ => Verdict::Pret,
        },
        (Systeme::MacOs, Err(raison)) => Verdict::Refuse {
            raison,
            conseil: le_systeme_la_garde.then_some(r.reglage_macos),
        },
        (Systeme::Windows, Err(raison)) if le_systeme_la_garde => Verdict::Refuse {
            raison,
            conseil: Some(r.reglage_windows),
        },
        (Systeme::Windows, Err(raison)) => Verdict::Refuse {
            raison,
            conseil: Some(r.autre_application),
        },
        (Systeme::Windows, Ok(())) if le_systeme_la_garde => Verdict::Incertain {
            raison: (r.outil_capture)(r.reglage_windows),
        },
        (Systeme::Windows | Systeme::Linux, Ok(())) => Verdict::Pret,
        // Hyprland donne la touche à autre chose — Omarchy, à sa propre capture.
        (Systeme::Linux, Err(raison)) if le_systeme_la_garde => Verdict::Refuse {
            raison,
            conseil: Some(r.reglage_hyprland),
        },
        (Systeme::Linux, Err(raison)) => Verdict::Refuse {
            raison,
            conseil: (*reglage == EtatSysteme::SansObjet).then_some(r.wayland),
        },
    }
}

/// La touche, pour les messages.
pub fn etiquette() -> &'static str {
    etiquette_sur(Systeme::ICI)
}

/// La touche du raccourci principal, telle qu'on la lit sur `systeme`.
fn etiquette_sur(systeme: Systeme) -> &'static str {
    match systeme {
        Systeme::MacOs => "⇧⌘4",
        Systeme::Windows | Systeme::Linux => tr().raccourci.impr_ecran,
    }
}

fn touche() -> HotKey {
    match Systeme::ICI {
        Systeme::MacOs => HotKey::new(Some(Modifiers::META | Modifiers::SHIFT), Code::Digit4),
        Systeme::Windows | Systeme::Linux => HotKey::new(None, Code::PrintScreen),
    }
}

/// Ce qui a été pressé : le raccourci principal, ou celui d'un préréglage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Declencheur {
    Direct,
    Principal,
    Prereglage(Accord),
}

/// La touche que ce système enregistre pour `declencheur` : le menu de l'icône la montre
/// telle quelle sous macOS (issue #61).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn touche_du(declencheur: Declencheur) -> HotKey {
    match declencheur {
        Declencheur::Direct => touche_direct(),
        Declencheur::Principal => touche(),
        Declencheur::Prereglage(accord) => touche_de(accord, Systeme::ICI),
    }
}

/// `declencheur` tel qu'on le lit sur `systeme` : `⇧⌘4`, `Impr. écran`, `Ctrl+Maj+C`.
pub fn etiquette_du(declencheur: Declencheur, systeme: Systeme) -> String {
    match declencheur {
        Declencheur::Direct => tr().direct.raccourci.into(),
        Declencheur::Principal => etiquette_sur(systeme).to_owned(),
        Declencheur::Prereglage(accord) => etiquette_de(accord, systeme),
    }
}

/// La touche d'un préréglage pour `global-hotkey`, sur ce système : `commande` est ⌘ sous
/// macOS et Ctrl ailleurs. La touche est nommée par sa place, comme `Code` ; macOS
/// l'enregistre par sa place, Windows et Linux par son étiquette — les mêmes pour les
/// touches qu'admet un préréglage, en AZERTY comme en QWERTY (ADR 0035).
pub fn touche_de(accord: Accord, systeme: Systeme) -> HotKey {
    let modificateur = match (accord.avec(), systeme) {
        (Modificateur::Commande, Systeme::MacOs) => Modifiers::META,
        (Modificateur::Commande, Systeme::Windows | Systeme::Linux) => Modifiers::CONTROL,
        (Modificateur::Option, _) => Modifiers::ALT,
    };
    HotKey::new(
        Some(modificateur | Modifiers::SHIFT),
        code_de(accord.touche()),
    )
}

fn code_de(touche: Touche) -> Code {
    let nom = match touche {
        Touche::Lettre(c) => format!("Key{c}"),
        Touche::Chiffre(n) => format!("Digit{n}"),
        Touche::Fonction(n) => format!("F{n}"),
    };
    Code::from_str(&nom).expect("chaque touche d'un préréglage a son code")
}

/// Un raccourci de préréglage tel qu'on le lit sur ce système : `⇧⌘C`, `⌥⇧F5` sous macOS,
/// dans l'ordre des menus d'Apple ; `Ctrl+Maj+C`, `Alt+Maj+F5` ailleurs.
pub fn etiquette_de(accord: Accord, systeme: Systeme) -> String {
    let touche = accord.touche().nom();
    let avec = modificateurs(accord.avec(), systeme);
    match systeme {
        Systeme::MacOs => format!("{avec}{touche}"),
        Systeme::Windows | Systeme::Linux => format!("{avec}+{touche}"),
    }
}

/// Les modificateurs d'un préréglage, comme les montre [`etiquette_de`] : `⇧⌘`, `Ctrl+Maj`.
pub fn modificateurs(avec: Modificateur, systeme: Systeme) -> String {
    let r = &tr().raccourci;
    match (systeme, avec) {
        (Systeme::MacOs, Modificateur::Commande) => "⇧⌘".into(),
        (Systeme::MacOs, Modificateur::Option) => "⌥⇧".into(),
        (_, Modificateur::Commande) => r.ctrl_maj.into(),
        (_, Modificateur::Option) => r.alt_maj.into(),
    }
}

/// Juge le raccourci d'un préréglage. `pris` : le réglage du système qui garde la touche,
/// quand macOS la garde — l'enregistrement y réussit quand même.
pub fn juger_un_prereglage(
    enregistrement: Result<(), String>,
    pris: Option<&'static str>,
) -> Verdict {
    match (enregistrement, pris) {
        (Ok(()), Some(reglage)) => Verdict::PrisParLeSysteme { reglage },
        (Ok(()), None) => Verdict::Pret,
        (Err(raison), _) => Verdict::Refuse {
            raison,
            conseil: Some(tr().raccourci.autre_raccourci),
        },
    }
}

/// La raison d'un refus d'enregistrement, lisible : `global-hotkey` écrit la touche refusée
/// en structure de Rust.
fn raison(erreur: &global_hotkey::Error) -> String {
    match erreur {
        global_hotkey::Error::AlreadyRegistered(_) => tr().raccourci.deja_pris.to_owned(),
        autre => autre.to_string(),
    }
}

/// Le verdict de chaque raccourci de préréglage, que lisent les réglages.
#[derive(Clone, Default)]
pub struct Etats(Arc<Mutex<Vec<(Accord, Verdict)>>>);

impl Etats {
    /// Ce qu'on sait du raccourci `accord` ; `None` tant qu'il n'a pas été enregistré.
    pub fn verdict(&self, accord: Accord) -> Option<Verdict> {
        verrou(&self.0)
            .iter()
            .find(|(a, _)| *a == accord)
            .map(|(_, v)| v.clone())
    }
}

/// Pourquoi un raccourci n'a pas été enregistré.
struct Rejet {
    raison: String,
    /// Ce que l'on sait du réglage qui la garde. Sans lui, on le lit dans le système.
    reglage: Option<EtatSysteme>,
}

impl From<global_hotkey::Error> for Rejet {
    fn from(erreur: global_hotkey::Error) -> Rejet {
        Rejet {
            raison: raison(&erreur),
            reglage: None,
        }
    }
}

/// Qui enregistre les raccourcis : le système, par `global-hotkey` ; sous Linux, Hyprland, que
/// Wayland laisse seul juge des touches (ADR 0057).
enum Gestionnaire {
    Systeme(GlobalHotKeyManager),
    #[cfg(target_os = "linux")]
    Hyprland,
}

impl Gestionnaire {
    fn nouveau() -> Result<Gestionnaire, Rejet> {
        #[cfg(target_os = "linux")]
        if crate::linux::hyprland::present() {
            return Ok(Gestionnaire::Hyprland);
        }
        Ok(Gestionnaire::Systeme(GlobalHotKeyManager::new()?))
    }

    fn enregistrer(&self, touche: HotKey) -> Result<(), Rejet> {
        match self {
            Gestionnaire::Systeme(g) => Ok(g.register(touche)?),
            #[cfg(target_os = "linux")]
            Gestionnaire::Hyprland => {
                use crate::linux::hyprland::{Refus, lier};
                lier(&touche_de_hyprland(touche), &touche.id().to_string()).map_err(|refus| {
                    match refus {
                        Refus::Tenue(par) => Rejet {
                            raison: (tr().raccourci.hyprland_la_donne)(&par),
                            reglage: Some(EtatSysteme::Actif),
                        },
                        Refus::DejaOuverte => Rejet {
                            raison: tr().raccourci.deja_ouverte.into(),
                            // Rien à régler : l'autre instance les rend en se fermant.
                            reglage: Some(EtatSysteme::Desactive),
                        },
                        Refus::Echec(raison) => Rejet {
                            raison,
                            reglage: None,
                        },
                    }
                })
            }
        }
    }

    fn retirer(&self, touche: HotKey) {
        match self {
            Gestionnaire::Systeme(g) => {
                let _ = g.unregister(touche);
            }
            #[cfg(target_os = "linux")]
            Gestionnaire::Hyprland => {
                crate::linux::hyprland::delier(&touche_de_hyprland(touche));
            }
        }
    }
}

/// Une touche comme Hyprland la désigne : par sa place sur le clavier, ce que nomme `Code`.
#[cfg(target_os = "linux")]
fn touche_de_hyprland(touche: HotKey) -> crate::linux::hyprland::Touche {
    use crate::linux::hyprland::{ALT, CTRL, MAJ, Touche};
    let nom = touche.key.to_string();
    // Les codes d'evdev : les rangées du clavier, de gauche à droite, nommées en QWERTY.
    let dans = |rangee: &str, debut: u32, c: char| rangee.find(c).map(|i| debut + i as u32);
    let (code, etiquette) = if let Some(c) = nom.strip_prefix("Key").and_then(|n| n.chars().next())
    {
        let code = dans("QWERTYUIOP", 16, c)
            .or_else(|| dans("ASDFGHJKL", 30, c))
            .or_else(|| dans("ZXCVBNM", 44, c));
        (code, c.to_string())
    } else if let Some(c) = nom.strip_prefix("Digit").and_then(|n| n.chars().next()) {
        (dans("1234567890", 2, c), c.to_string())
    } else if let Some(n) = nom.strip_prefix('F').and_then(|n| n.parse::<u32>().ok()) {
        let code = match n {
            1..=10 => Some(58 + n),
            11 | 12 => Some(76 + n),
            _ => None,
        };
        (code, nom.clone())
    } else {
        ((nom == "PrintScreen").then_some(99), "PRINT".to_owned())
    };
    let mut masque = 0;
    for (modificateur, bit) in [
        (Modifiers::SHIFT, MAJ),
        (Modifiers::CONTROL, CTRL),
        (Modifiers::ALT, ALT),
    ] {
        if touche.mods.contains(modificateur) {
            masque |= bit;
        }
    }
    Touche {
        masque,
        // xkb compte huit de plus qu'evdev.
        code: code.map_or(0, |c| c + 8),
        noms: vec![etiquette],
    }
}

/// Le raccourci d'un préréglage, et ce qu'on en sait.
pub struct Inscription {
    pub accord: Accord,
    touche: HotKey,
    enregistre: bool,
    pub verdict: Verdict,
}

/// Les raccourcis enregistrés, et ce qu'on en sait.
pub struct Raccourcis {
    direct: bool,
    gestionnaire: Option<Gestionnaire>,
    touche: HotKey,
    enregistre: bool,
    presses: Receiver<GlobalHotKeyEvent>,
    /// Le système vient d'oublier nos raccourcis : Hyprland a relu sa configuration.
    oublies: Arc<AtomicBool>,
    /// Le verdict du raccourci principal.
    pub verdict: Verdict,
    prereglages: Vec<Inscription>,
    etats: Etats,
}

static DIRECT: AtomicBool = AtomicBool::new(false);
pub(crate) fn direct_disponible() -> bool {
    DIRECT.load(Ordering::Acquire)
}
fn touche_direct() -> HotKey {
    HotKey::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::F8)
}

impl Raccourcis {
    /// Enregistre le raccourci principal. Chaque pression réveille l'interface, même cachée.
    pub fn installer(ctx: &egui::Context) -> Raccourcis {
        let (vers, presses) = mpsc::channel();
        let reveil = ctx.clone();
        let oublies = Arc::new(AtomicBool::new(false));
        #[cfg(target_os = "linux")]
        suivre_hyprland(ctx, &vers, &oublies);
        GlobalHotKeyEvent::set_event_handler(Some(move |evenement| {
            let _ = vers.send(evenement);
            reveil.request_repaint();
        }));
        let mut raccourcis = Raccourcis {
            gestionnaire: None,
            direct: false,
            touche: touche(),
            enregistre: false,
            presses,
            oublies,
            verdict: Verdict::Pret,
            prereglages: Vec::new(),
            etats: Etats::default(),
        };
        raccourcis.reessayer();
        raccourcis
    }

    /// Ce que les réglages lisent des raccourcis des préréglages.
    pub fn etats(&self) -> Etats {
        self.etats.clone()
    }

    pub fn prereglages(&self) -> &[Inscription] {
        &self.prereglages
    }

    /// Le gestionnaire, créé s'il ne l'est pas encore ; sa création ratée, la raison.
    fn gestionnaire(&mut self) -> Result<&Gestionnaire, Rejet> {
        if self.gestionnaire.is_none() {
            self.gestionnaire = Some(Gestionnaire::nouveau()?);
        }
        Ok(self.gestionnaire.as_ref().expect("créé juste avant"))
    }

    /// Enregistre à nouveau ce qui ne l'est pas — après qu'on a rendu la touche dans les
    /// réglages du système, ou ailleurs —, et relit le réglage du système.
    pub fn reessayer(&mut self) {
        self.verdict = match self.enregistrer_le_principal() {
            Ok(()) => juger(Systeme::ICI, Ok(()), &reglage_du_systeme()),
            Err(Rejet { raison, reglage }) => {
                let reglage = reglage.unwrap_or_else(reglage_du_systeme);
                juger(Systeme::ICI, Err(raison), &reglage)
            }
        };
        self.inscrire_les_prereglages();
        self.inscrire_le_direct();
    }

    fn inscrire_le_direct(&mut self) {
        if self
            .prereglages
            .iter()
            .any(|i| i.touche.id() == touche_direct().id())
        {
            if self.direct
                && let Some(g) = &self.gestionnaire
            {
                g.retirer(touche_direct());
            }
            self.direct = false;
            DIRECT.store(false, Ordering::Release);
            return;
        }
        if !self.direct {
            self.direct = self
                .gestionnaire()
                .and_then(|g| g.enregistrer(touche_direct()))
                .is_ok();
            DIRECT.store(self.direct, Ordering::Release);
        }
    }

    /// Pose à nouveau ce que le système a oublié. Rend vrai s'il l'avait fait : les verdicts
    /// ont pu changer — la touche rendue dans la configuration de Hyprland est prise aussitôt.
    pub fn suivre_le_systeme(&mut self) -> bool {
        if !self.oublies.swap(false, Ordering::AcqRel) {
            return false;
        }
        self.enregistre = false;
        self.direct = false;
        for inscription in &mut self.prereglages {
            inscription.enregistre = false;
        }
        self.reessayer();
        true
    }

    fn enregistrer_le_principal(&mut self) -> Result<(), Rejet> {
        if !self.enregistre {
            let touche = self.touche;
            self.gestionnaire()?.enregistrer(touche)?;
            self.enregistre = true;
        }
        Ok(())
    }

    /// Accorde les raccourcis enregistrés à ceux des préréglages : retire ceux qui ne
    /// servent plus, enregistre les nouveaux. À chaque changement de la configuration.
    pub fn accorder(&mut self, accords: &[Accord]) {
        let anciens = std::mem::take(&mut self.prereglages);
        for ancienne in &anciens {
            if ancienne.enregistre
                && !accords.contains(&ancienne.accord)
                && let Some(gestionnaire) = &self.gestionnaire
            {
                gestionnaire.retirer(ancienne.touche);
            }
        }
        let mut anciens: Vec<Option<Inscription>> = anciens.into_iter().map(Some).collect();
        for accord in accords {
            let gardee = anciens
                .iter_mut()
                .find(|a| a.as_ref().is_some_and(|a| a.accord == *accord))
                .and_then(Option::take);
            self.prereglages.push(gardee.unwrap_or_else(|| Inscription {
                accord: *accord,
                touche: touche_de(*accord, Systeme::ICI),
                enregistre: false,
                verdict: Verdict::Pret,
            }));
        }
        // Une touche choisie par l'utilisateur garde la priorité.
        self.inscrire_le_direct();
        self.inscrire_les_prereglages();
    }

    /// Enregistre les raccourcis des préréglages qui ne le sont pas, et juge chacun.
    fn inscrire_les_prereglages(&mut self) {
        let mut prereglages = std::mem::take(&mut self.prereglages);
        for inscription in &mut prereglages {
            let enregistrement = if inscription.enregistre {
                Ok(())
            } else {
                self.gestionnaire()
                    .and_then(|g| g.enregistrer(inscription.touche))
                    .map_err(|rejet| rejet.raison)
            };
            inscription.enregistre = enregistrement.is_ok();
            inscription.verdict =
                juger_un_prereglage(enregistrement, pris_par_le_systeme(inscription.accord));
        }
        self.prereglages = prereglages;
        *verrou(&self.etats.0) = self
            .prereglages
            .iter()
            .map(|i| (i.accord, i.verdict.clone()))
            .collect();
    }

    /// Ce qui a été pressé depuis la dernière fois — le plus récent, si plusieurs l'ont été.
    pub fn presse(&self) -> Option<Declencheur> {
        let mut presse = None;
        while let Ok(evenement) = self.presses.try_recv() {
            if evenement.state != HotKeyState::Pressed {
                continue;
            }
            if self.direct && evenement.id == touche_direct().id() {
                presse = Some(Declencheur::Direct);
            } else if self.enregistre && evenement.id == self.touche.id() {
                presse = Some(Declencheur::Principal);
            } else if let Some(inscription) = self
                .prereglages
                .iter()
                .find(|i| i.enregistre && i.touche.id() == evenement.id)
            {
                presse = Some(Declencheur::Prereglage(inscription.accord));
            }
        }
        presse
    }
}

/// Sous Linux, Hyprland garde un raccourci après la fin de l'application : la touche ne ferait
/// plus rien jusqu'à ce qu'il relise sa configuration.
#[cfg(target_os = "linux")]
impl Drop for Raccourcis {
    fn drop(&mut self) {
        let Some(gestionnaire @ Gestionnaire::Hyprland) = &self.gestionnaire else {
            return;
        };
        // Quitter pendant une sélection laisserait le bureau sans ses animations.
        #[cfg(target_os = "linux")]
        crate::linux::hyprland::fermer_la_selection();
        if self.direct {
            gestionnaire.retirer(touche_direct());
        }
        if self.enregistre {
            gestionnaire.retirer(self.touche);
        }
        for inscription in self.prereglages.iter().filter(|i| i.enregistre) {
            gestionnaire.retirer(inscription.touche);
        }
    }
}

/// Fait suivre ce que dit Hyprland : nos raccourcis pressés, et sa configuration relue, qui
/// efface nos règles de fenêtres et nos raccourcis.
#[cfg(target_os = "linux")]
fn suivre_hyprland(
    ctx: &egui::Context,
    vers: &mpsc::Sender<GlobalHotKeyEvent>,
    oublies: &Arc<AtomicBool>,
) {
    use crate::linux::hyprland::{self, Evenement};
    let (reveil, vers, oublies) = (ctx.clone(), vers.clone(), Arc::clone(oublies));
    // Sans ce fil, les raccourcis se posent et ne rendent rien ; sans Hyprland, c'est
    // `global-hotkey` qui parle.
    let _ = hyprland::ecouter(move |evenement| {
        match evenement {
            Evenement::Rechargee => {
                hyprland::redire_les_regles();
                oublies.store(true, Ordering::Release);
            }
            Evenement::Raccourci(id) => {
                let Ok(id) = id.parse() else { return };
                let _ = vers.send(GlobalHotKeyEvent {
                    id,
                    state: HotKeyState::Pressed,
                });
            }
        }
        reveil.request_repaint_of(egui::ViewportId::ROOT);
    });
}

/// Le réglage de macOS qui garde la touche de ce préréglage, s'il la garde.
#[cfg(target_os = "macos")]
fn pris_par_le_systeme(accord: Accord) -> Option<&'static str> {
    macos::raccourcis_du_systeme().ok().and_then(|entrees| {
        macos_garde(accord, &entrees).then_some(tr().raccourci.reglage_macos_clavier)
    })
}

#[cfg(not(target_os = "macos"))]
fn pris_par_le_systeme(_accord: Accord) -> Option<&'static str> {
    None
}

/// Une entrée des raccourcis symboliques de macOS : son numéro, si elle est active, et sa
/// touche — le code de touche de Carbon et les modificateurs —, quand elle en dit une.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntreeDuSysteme {
    pub numero: i64,
    pub active: bool,
    pub parametres: Option<(i64, i64)>,
}

/// Les modificateurs des raccourcis symboliques : ⇧, ⌃, ⌥, ⌘. Le bit de la touche fn, que
/// portent les touches de fonction, ne compte pas.
const MASQUE_DES_MODIFICATEURS: i64 = 0x20000 | 0x40000 | 0x80000 | 0x100000;

/// Les raccourcis de capture de macOS qu'un préréglage peut viser, et qui valent tant que le
/// système ne les a pas écrits : ⇧⌘3 (numéro 28) et ⇧⌘5 (numéro 184).
const PAR_DEFAUT_DE_MACOS: [(i64, i64, i64); 2] = [(28, 20, 0x120000), (184, 23, 0x120000)];

/// macOS garde-t-il la touche de ce préréglage ? Une entrée active sur la même touche, ou un
/// raccourci de capture d'usine que le système n'a pas écrit.
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
fn macos_garde(accord: Accord, entrees: &[EntreeDuSysteme]) -> bool {
    let code = code_de_carbon(accord.touche());
    let modificateurs = 0x20000
        | match accord.avec() {
            Modificateur::Commande => 0x100000,
            Modificateur::Option => 0x80000,
        };
    let meme = |(c, m): (i64, i64)| c == code && m & MASQUE_DES_MODIFICATEURS == modificateurs;
    entrees
        .iter()
        .any(|e| e.active && e.parametres.is_some_and(meme))
        || PAR_DEFAUT_DE_MACOS
            .iter()
            .any(|&(numero, c, m)| meme((c, m)) && !entrees.iter().any(|e| e.numero == numero))
}

/// Le code de touche de Carbon — celui du clavier ANSI, à la même place sur un AZERTY.
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
fn code_de_carbon(touche: Touche) -> i64 {
    match touche {
        Touche::Lettre(c) => match c {
            'B' => 11,
            'C' => 8,
            'D' => 2,
            'E' => 14,
            'F' => 3,
            'G' => 5,
            'H' => 4,
            'I' => 34,
            'J' => 38,
            'K' => 40,
            'L' => 37,
            'N' => 45,
            'O' => 31,
            'P' => 35,
            'R' => 15,
            'S' => 1,
            'T' => 17,
            'U' => 32,
            'V' => 9,
            'X' => 7,
            'Y' => 16,
            _ => -1,
        },
        Touche::Chiffre(n) => [29, 18, 19, 20, 21, 23, 22, 26, 28, 25]
            .get(usize::from(n))
            .copied()
            .unwrap_or(-1),
        Touche::Fonction(n) => [122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111]
            .get(usize::from(n).wrapping_sub(1))
            .copied()
            .unwrap_or(-1),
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
        || (tr().raccourci.code)(i64::from(code.0)),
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

/// ⇧⌘4 dans les raccourcis symboliques de macOS : le code de touche 21 (le `4` du clavier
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
    use std::ffi::c_void;

    use objc2_core_foundation::{
        CFArray, CFBoolean, CFDictionary, CFNumber, CFPreferencesAppSynchronize,
        CFPreferencesCopyAppValue, CFRetained, CFString, CFType, Type,
    };

    use super::{EntreeDuSysteme, EtatSysteme, macos_de};

    fn cherche(dico: &CFDictionary, cle: &str) -> Option<CFRetained<CFType>> {
        let cle = CFString::from_str(cle);
        let v = unsafe { dico.value((&*cle as *const CFString).cast()) };
        unsafe { (v as *const CFType).as_ref() }.map(|t| t.retain())
    }

    /// Un nombre, écrit en nombre ou en texte : le système écrit les deux — l'entrée 61 d'un
    /// Mac d'Yves porte ses paramètres en texte.
    fn nombre(t: &CFType) -> Option<i64> {
        t.downcast_ref::<CFNumber>()
            .and_then(CFNumber::as_i64)
            .or_else(|| {
                t.downcast_ref::<CFString>()
                    .and_then(|s| s.to_string().trim().parse().ok())
            })
    }

    /// Tous les raccourcis symboliques ; `Ok(None)` si le système n'en a jamais écrit.
    fn tous() -> Result<Option<CFRetained<CFDictionary>>, String> {
        let domaine = CFString::from_static_str("com.apple.symbolichotkeys");
        // Le réglage peut avoir changé depuis le lancement : on relit le disque.
        CFPreferencesAppSynchronize(&domaine);
        let Some(tous) =
            CFPreferencesCopyAppValue(&CFString::from_static_str("AppleSymbolicHotKeys"), &domaine)
        else {
            return Ok(None);
        };
        tous.downcast::<CFDictionary>().map(Some).map_err(|_| {
            crate::langue::tr()
                .raccourci
                .reglage_pas_un_dictionnaire
                .into()
        })
    }

    /// Une entrée : si elle est active, et ses paramètres — (caractère, code de touche,
    /// modificateurs) — dont on garde les deux derniers.
    fn lire_l_entree(entree: &CFDictionary) -> (bool, Option<(i64, i64)>) {
        let actif = match cherche(entree, "enabled") {
            Some(v) => match v.downcast_ref::<CFBoolean>() {
                Some(b) => b.as_bool(),
                None => nombre(&v).is_none_or(|n| n != 0),
            },
            None => true,
        };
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
        (actif, parametres)
    }

    /// Le raccourci « Enregistrer une image de la zone sélectionnée dans un fichier » :
    /// le numéro 30 des raccourcis symboliques de macOS.
    pub fn raccourci_du_systeme() -> EtatSysteme {
        let tous = match tous() {
            // Jamais modifié : le système garde ses raccourcis par défaut.
            Ok(None) => return EtatSysteme::ParDefaut,
            Ok(Some(tous)) => tous,
            Err(e) => return EtatSysteme::Illisible(e),
        };
        let Some(entree) = cherche(&tous, "30") else {
            return EtatSysteme::ParDefaut;
        };
        let Some(entree) = entree.downcast_ref::<CFDictionary>() else {
            return EtatSysteme::Illisible(
                crate::langue::tr()
                    .raccourci
                    .entree_pas_un_dictionnaire
                    .into(),
            );
        };
        let (actif, parametres) = lire_l_entree(entree);
        macos_de(actif, parametres)
    }

    /// Toutes les entrées des raccourcis symboliques, pour juger le raccourci d'un
    /// préréglage. Une entrée qui ne se lit pas est passée : elle ne dit pas de touche.
    pub fn raccourcis_du_systeme() -> Result<Vec<EntreeDuSysteme>, String> {
        let Some(tous) = tous()? else {
            return Ok(Vec::new());
        };
        let nombre_d_entrees = usize::try_from(tous.count()).unwrap_or(0);
        let mut cles = vec![std::ptr::null::<c_void>(); nombre_d_entrees];
        let mut valeurs = vec![std::ptr::null::<c_void>(); nombre_d_entrees];
        // SAFETY : deux tableaux de la taille du dictionnaire, que le système remplit de
        // pointeurs empruntés, lus avant qu'il ne soit relâché.
        unsafe { tous.keys_and_values(cles.as_mut_ptr(), valeurs.as_mut_ptr()) };
        Ok(cles
            .iter()
            .zip(&valeurs)
            .filter_map(|(cle, valeur)| {
                let cle = unsafe { (*cle as *const CFType).as_ref() }?;
                let numero = nombre(cle)?;
                let entree = unsafe { (*valeur as *const CFType).as_ref() }?
                    .downcast_ref::<CFDictionary>()?;
                let (active, parametres) = lire_l_entree(entree);
                Some(EntreeDuSysteme {
                    numero,
                    active,
                    parametres,
                })
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Critère 228.1 : l'événement d'un raccourci arrive à toutes les instances. Celle qui ne l'a
    /// pas posé n'y répond pas, sinon une pression lance deux captures.
    #[test]
    fn une_touche_qu_on_ne_tient_pas_ne_declenche_rien() {
        let (vers, presses) = mpsc::channel();
        let accord = Accord::nouveau(Modificateur::Commande, Touche::Lettre('C')).unwrap();
        let mut r = Raccourcis {
            direct: false,
            gestionnaire: None,
            touche: touche(),
            enregistre: false,
            presses,
            oublies: Default::default(),
            verdict: Verdict::Pret,
            prereglages: vec![Inscription {
                accord,
                touche: touche_de(accord, Systeme::ICI),
                enregistre: false,
                verdict: Verdict::Pret,
            }],
            etats: Etats::default(),
        };
        let presser = |touche: HotKey| {
            let state = HotKeyState::Pressed;
            vers.send(GlobalHotKeyEvent {
                id: touche.id(),
                state,
            })
            .unwrap();
        };
        for touche in [r.touche, touche_direct(), r.prereglages[0].touche] {
            presser(touche);
            assert_eq!(r.presse(), None);
        }
        r.enregistre = true;
        r.prereglages[0].enregistre = true;
        presser(r.touche);
        assert_eq!(r.presse(), Some(Declencheur::Principal));
        presser(r.prereglages[0].touche);
        assert_eq!(r.presse(), Some(Declencheur::Prereglage(accord)));
    }

    /// La garde du raccourci déjà pris. Sous macOS, l'enregistrement réussit alors que le
    /// système garde ⇧⌘4 : un verdict tiré du seul enregistrement dirait « prêt », et la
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

    /// Omarchy donne Impr. écran à sa propre capture : le verdict dit la ligne qui la rend. Hors
    /// de Hyprland, il dit pourquoi X11 n'y peut rien.
    #[test]
    fn sous_linux_un_refus_dit_comment_rendre_la_touche() {
        let refus = || Err("déjà donnée".to_string());
        let phrase = juger(Systeme::Linux, refus(), &EtatSysteme::Actif).phrase("Impr. écran");
        assert!(phrase.contains("hl.unbind(\"PRINT\")"), "{phrase}");
        let phrase = juger(Systeme::Linux, refus(), &EtatSysteme::SansObjet).phrase("Impr. écran");
        assert!(
            phrase.contains("X11") && !phrase.contains("hl.unbind"),
            "{phrase}"
        );
    }

    /// Chaque touche qu'admet un préréglage a son code pour Hyprland : un code nul poserait un
    /// raccourci que rien ne déclenche.
    #[cfg(target_os = "linux")]
    #[test]
    fn chaque_touche_a_sa_place_pour_hyprland() {
        use crate::linux::hyprland::{CTRL, MAJ};
        let mut codes = Vec::new();
        for touche in Touche::toutes() {
            // `commande+maj+4` est refusé : le raccourci principal de macOS.
            let Ok(accord) = Accord::nouveau(Modificateur::Commande, touche) else {
                continue;
            };
            let t = touche_de_hyprland(touche_de(accord, Systeme::Linux));
            assert_eq!(t.masque, CTRL | MAJ, "{touche:?}");
            assert!(t.code > 8, "{touche:?}");
            codes.push(t.code);
        }
        let nombre = codes.len();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), nombre, "deux touches au même code");
        // Relevés au banc : C, 1, F5 et Impr. écran.
        let code = |texte: &str| touche_de_hyprland(touche_de(accord(texte), Systeme::Linux)).code;
        assert_eq!(code("commande+maj+C"), 54);
        assert_eq!(code("commande+maj+1"), 10);
        assert_eq!(code("option+maj+F5"), 71);
        let impr = touche_de_hyprland(HotKey::new(None, Code::PrintScreen));
        assert_eq!((impr.masque, impr.code), (0, 107));
    }

    #[test]
    fn chaque_verdict_se_dit_avec_la_touche() {
        let phrase = juger(Systeme::MacOs, Ok(()), &EtatSysteme::ParDefaut).phrase("⇧⌘4");
        assert!(
            phrase.starts_with("⇧⌘4") && phrase.contains("Réglages Système"),
            "{phrase}"
        );
        assert!(Verdict::Pret.est_pret());
    }

    fn accord(texte: &str) -> Accord {
        Accord::lire(texte).unwrap()
    }

    /// Chaque touche qu'admet un préréglage a son code pour `global-hotkey`, et `commande`
    /// est ⌘ sous macOS, Ctrl ailleurs.
    #[test]
    fn chaque_touche_d_un_prereglage_s_enregistre() {
        for touche in Touche::toutes() {
            let accord = Accord::nouveau(Modificateur::Option, touche).unwrap();
            let attendu = match touche {
                Touche::Lettre(c) => format!("Key{c}"),
                Touche::Chiffre(n) => format!("Digit{n}"),
                Touche::Fonction(n) => format!("F{n}"),
            };
            for systeme in [Systeme::MacOs, Systeme::Windows, Systeme::Linux] {
                let touche = touche_de(accord, systeme);
                assert_eq!(touche.key.to_string(), attendu);
                assert_eq!(touche.mods, Modifiers::ALT | Modifiers::SHIFT);
            }
            assert!(code_de_carbon(touche) >= 0, "{touche:?}");
        }
        let c = accord("commande+maj+C");
        assert_eq!(
            touche_de(c, Systeme::MacOs).mods,
            Modifiers::META | Modifiers::SHIFT
        );
        for systeme in [Systeme::Windows, Systeme::Linux] {
            assert_eq!(
                touche_de(c, systeme).mods,
                Modifiers::CONTROL | Modifiers::SHIFT
            );
        }
        // Deux préréglages n'ont jamais la même touche que le raccourci principal.
        for touche in Touche::toutes() {
            for avec in Modificateur::TOUS {
                if let Ok(accord) = Accord::nouveau(avec, touche) {
                    assert_ne!(touche_de(accord, Systeme::ICI).id(), super::touche().id());
                }
            }
        }
    }

    #[test]
    fn l_etiquette_suit_le_systeme() {
        assert_eq!(
            etiquette_de(accord("commande+maj+C"), Systeme::MacOs),
            "⇧⌘C"
        );
        assert_eq!(
            etiquette_de(accord("option+maj+F5"), Systeme::MacOs),
            "⌥⇧F5"
        );
        let windows = etiquette_de(accord("commande+maj+C"), Systeme::Windows);
        assert!(
            windows.starts_with("Ctrl+") && windows.ends_with("+C"),
            "{windows}"
        );
        let linux = etiquette_de(accord("option+maj+3"), Systeme::Linux);
        assert!(
            linux.starts_with("Alt+") && linux.ends_with("+3"),
            "{linux}"
        );
    }

    /// Les raccourcis symboliques lus sur le Mac d'Yves le 2026-11-21 : les captures du
    /// système désactivées (28 à 31, 184), ⌥⌘D actif pour le Dock (52), et une entrée aux
    /// paramètres sans touche (16).
    fn mac_d_yves() -> Vec<EntreeDuSysteme> {
        let e = |numero, active, parametres| EntreeDuSysteme {
            numero,
            active,
            parametres,
        };
        vec![
            e(16, false, None),
            e(28, false, Some((20, 1179648))),
            e(29, false, Some((20, 1441792))),
            e(30, false, Some((21, 1179648))),
            e(31, false, Some((21, 1441792))),
            e(36, true, Some((103, 8388608))),
            e(52, true, Some((2, 1572864))),
            e(184, false, Some((23, 1179648))),
        ]
    }

    /// La garde du raccourci de préréglage gardé par macOS : l'enregistrement réussit, et
    /// seule la lecture des réglages du système dit que la touche ne nous parviendra pas.
    #[test]
    fn macos_garde_les_touches_de_ses_raccourcis_actifs() {
        let mac = mac_d_yves();
        // Désactivés sur ce Mac : ⇧⌘3 et ⇧⌘5 sont libres.
        assert!(!macos_garde(accord("commande+maj+3"), &mac));
        assert!(!macos_garde(accord("commande+maj+5"), &mac));
        assert!(!macos_garde(accord("commande+maj+C"), &mac));
        // Jamais écrits : macOS les garde.
        for numero in [28, 184] {
            let sans: Vec<_> = mac.iter().copied().filter(|e| e.numero != numero).collect();
            let chiffre = if numero == 28 { 3 } else { 5 };
            let accord = Accord::nouveau(Modificateur::Commande, Touche::Chiffre(chiffre)).unwrap();
            assert!(macos_garde(accord, &sans), "{numero}");
            assert!(macos_garde(accord, &[]), "{numero}");
        }
        // Une entrée active déplacée sur ⇧⌘D, puis sur ⌥⇧F11 — le bit de fn ne compte pas.
        let mut deplacee = mac.clone();
        deplacee.push(EntreeDuSysteme {
            numero: 999,
            active: true,
            parametres: Some((2, 0x120000)),
        });
        assert!(macos_garde(accord("commande+maj+D"), &deplacee));
        assert!(!macos_garde(accord("option+maj+D"), &deplacee));
        deplacee.push(EntreeDuSysteme {
            numero: 998,
            active: true,
            parametres: Some((103, 0xA0000 | 8388608)),
        });
        assert!(macos_garde(accord("option+maj+F11"), &deplacee));
        assert!(!macos_garde(accord("commande+maj+F11"), &deplacee));
    }

    /// Les codes de Carbon, recoupés avec ceux qu'écrit macOS dans ses raccourcis : ⇧⌘3,
    /// ⇧⌘4, ⇧⌘5, ⌥⌘D, F11, F12, et ⌃1 — le `&` d'un AZERTY.
    #[test]
    fn les_codes_de_carbon_sont_ceux_de_macos() {
        for (touche, code) in [
            (Touche::Chiffre(3), 20),
            (Touche::Chiffre(4), 21),
            (Touche::Chiffre(5), 23),
            (Touche::Chiffre(1), 18),
            (Touche::Lettre('D'), 2),
            (Touche::Fonction(11), 103),
            (Touche::Fonction(12), 111),
        ] {
            assert_eq!(code_de_carbon(touche), code, "{touche:?}");
        }
        let mut codes: Vec<_> = Touche::toutes().into_iter().map(code_de_carbon).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(
            codes.len(),
            Touche::toutes().len(),
            "deux touches, un même code"
        );
    }

    #[test]
    fn un_prereglage_se_juge_comme_le_principal() {
        assert_eq!(juger_un_prereglage(Ok(()), None), Verdict::Pret);
        assert!(matches!(
            juger_un_prereglage(Ok(()), Some("Clavier")),
            Verdict::PrisParLeSysteme { reglage: "Clavier" }
        ));
        assert!(matches!(
            juger_un_prereglage(Err("déjà pris".into()), None),
            Verdict::Refuse {
                conseil: Some(_),
                ..
            }
        ));
    }
}
