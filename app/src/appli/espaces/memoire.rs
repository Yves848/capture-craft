//! L'état de l'éditeur n'appartient ni au profil de capture ni au document.
//! Seuls des nombres, des énumérations et les empreintes des écrans vont sur disque.
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Espace {
    #[default]
    Express,
    Documentation,
    Confidentiel,
    Comparaison,
    Studio,
    Personnalise,
}
impl Espace {
    pub const TOUS: [Self; 6] = [
        Self::Express,
        Self::Documentation,
        Self::Confidentiel,
        Self::Comparaison,
        Self::Studio,
        Self::Personnalise,
    ];
    pub fn nom(self) -> &'static str {
        let t = &tr().espaces;
        [
            t.express,
            t.documentation,
            t.prive,
            t.comparaison,
            t.studio,
            t.personnalise,
        ][self as usize]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Panneau {
    Bibliotheque,
    Objets,
    Proprietes,
}
impl Panneau {
    pub const TOUS: [Self; 3] = [Self::Bibliotheque, Self::Objets, Self::Proprietes];
    pub fn nom(self) -> &'static str {
        let t = &tr().espaces;
        [t.bibliotheque, t.objets, t.reglages][self as usize]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Bordure {
    Gauche,
    Droite,
    Bas,
}
impl Bordure {
    pub const TOUTES: [Self; 3] = [Self::Bas, Self::Gauche, Self::Droite];
    pub fn nom(self) -> &'static str {
        let t = &tr().espaces;
        [t.gauche, t.droite, t.bas][self as usize]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct PlacePanneau {
    pub ouvert: bool,
    pub bord: Bordure,
    pub largeur: f32,
    pub hauteur: f32,
}
impl PlacePanneau {
    fn nouveau(ouvert: bool, bord: Bordure, largeur: f32) -> Self {
        Self {
            ouvert,
            bord,
            largeur,
            hauteur: 215.,
        }
    }
    pub fn taille(self) -> f32 {
        if self.bord == Bordure::Bas {
            self.hauteur
        } else {
            self.largeur
        }
    }
    pub fn dimensionner(&mut self, n: f32) {
        if self.bord == Bordure::Bas {
            self.hauteur = n.clamp(136., 500.)
        } else {
            self.largeur = n.clamp(185., 620.)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct DispositionEspace {
    pub panneaux: [PlacePanneau; 3],
    pub devant: Panneau,
}
impl DispositionEspace {
    pub fn initiale(e: Espace) -> Self {
        use Bordure::*;
        use Espace::*;
        use Panneau::*;
        let (bibliotheque, objets, proprietes, devant) = match e {
            Express => (true, false, false, Bibliotheque),
            Documentation => (true, true, false, Objets),
            Confidentiel => (false, true, false, Objets),
            Comparaison => (true, false, false, Bibliotheque),
            Studio => (true, false, true, Proprietes),
            Personnalise => (false, true, true, Objets),
        };
        Self {
            devant,
            panneaux: [
                PlacePanneau::nouveau(
                    bibliotheque,
                    Gauche,
                    if e == Comparaison {
                        320.
                    } else {
                        LARGEUR_DU_TIROIR
                    },
                ),
                PlacePanneau::nouveau(objets, Droite, 266.),
                PlacePanneau::nouveau(
                    proprietes,
                    if e == Personnalise { Gauche } else { Droite },
                    264.,
                ),
            ],
        }
    }
    pub fn place(&self, p: Panneau) -> PlacePanneau {
        self.panneaux[p as usize]
    }
    pub fn devant(&self, liste: &[Panneau]) -> Option<Panneau> {
        if liste.contains(&self.devant) {
            Some(self.devant)
        } else {
            liste.first().copied()
        }
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Ecran {
    pub actif: Espace,
    plans: [DispositionEspace; 6],
}
impl Default for Ecran {
    fn default() -> Self {
        Self {
            actif: Espace::Express,
            plans: Espace::TOUS.map(DispositionEspace::initiale),
        }
    }
}
impl Ecran {
    pub fn plan(&self) -> DispositionEspace {
        self.plans[self.actif as usize]
    }
    pub fn modifier(&mut self) -> &mut DispositionEspace {
        &mut self.plans[self.actif as usize]
    }
    pub fn reinitialiser(&mut self) {
        *self.modifier() = DispositionEspace::initiale(self.actif);
    }
    pub fn ouvrir(&mut self, p: Panneau, ouvert: bool) {
        let plan = self.modifier();
        plan.panneaux[p as usize].ouvert = ouvert;
        if ouvert {
            plan.devant = p;
        }
    }
}

#[derive(Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct Fichier {
    version: u8,
    ecrans: BTreeMap<String, Ecran>,
}
impl Fichier {
    fn decoder(b: &[u8]) -> Option<Self> {
        if b.len() > 256 * 1024 {
            return None;
        }
        let mut f: Self = serde_json::from_slice(b).ok()?;
        if f.version != 1
            || f.ecrans.len() > 24
            || f.ecrans
                .keys()
                .any(|k| k.len() != 64 || !k.bytes().all(|v| v.is_ascii_hexdigit()))
        {
            return None;
        }
        for e in f.ecrans.values_mut() {
            for p in &mut e.plans {
                for v in &mut p.panneaux {
                    v.largeur = v.largeur.clamp(185., 620.);
                    v.hauteur = v.hauteur.clamp(136., 500.);
                }
            }
        }
        Some(f)
    }
}

#[derive(Default)]
pub(super) struct Memoire {
    chemin: Option<PathBuf>,
    origine: Option<Vec<u8>>,
    affectations: Fichier,
    pub cle: String,
    pub ecran: Ecran,
    pub incident: bool,
    /// L'écran de la fenêtre, d'après la dernière réponse de Hyprland.
    #[cfg(target_os = "linux")]
    montre: Option<crate::linux::hyprland::Reperes>,
    #[cfg(target_os = "linux")]
    demande: Option<std::sync::mpsc::Receiver<Option<crate::linux::hyprland::Reperes>>>,
    #[cfg(target_os = "linux")]
    interroge: Option<Instant>,
}

/// La clé d'un écran : son empreinte, pour que rien ne s'en lise sur le disque.
fn identite(taille: Vec2, densite: f32, sortie: &str) -> String {
    let (l, h) = (taille.x.round(), taille.y.round());
    let id = format!("{l}x{h}@{}-{sortie}", (densite * 100.).round());
    ccraft_coeur::empreinte_sha256(id.as_bytes())
}

impl Memoire {
    pub fn ouvrir(cfg: &Partage) -> Self {
        let Ok(cfg) = cfg.fichier() else {
            return Self::default();
        };
        Self::charger(cfg.with_file_name("espaces.json"))
    }
    fn charger(chemin: PathBuf) -> Self {
        let original = match std::fs::symlink_metadata(&chemin) {
            Ok(m) if m.is_file() && m.len() <= 256 * 1024 => std::fs::read(&chemin).ok(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Self {
                    chemin: Some(chemin),
                    affectations: Fichier {
                        version: 1,
                        ..Default::default()
                    },
                    ..Default::default()
                };
            }
            _ => None,
        };
        if let Some(f) = original.as_deref().and_then(Fichier::decoder) {
            Self {
                chemin: Some(chemin),
                origine: original,
                affectations: f,
                ..Default::default()
            }
        } else {
            Self {
                incident: true,
                ..Default::default()
            }
        }
    }
    pub fn ecrire(&mut self, prive: bool) {
        if prive
            || self.incident
            || self.cle.is_empty()
            || self.affectations.ecrans.get(&self.cle) == Some(&self.ecran)
        {
            return;
        }
        let Some(p) = &self.chemin else { return };
        if self.affectations.ecrans.len() >= 24 && !self.affectations.ecrans.contains_key(&self.cle)
        {
            self.affectations.ecrans.pop_first();
        }
        self.affectations
            .ecrans
            .insert(self.cle.clone(), self.ecran.clone());
        let res = || -> std::io::Result<Vec<u8>> {
            let octets = serde_json::to_vec(&self.affectations)?;
            std::fs::create_dir_all(p.parent().unwrap())?;
            if std::fs::read(p).ok() != self.origine {
                return Err(std::io::ErrorKind::AlreadyExists.into());
            }
            crate::disque::poser(
                &p.with_extension(format!("tmp-{}", std::process::id())),
                p,
                &octets,
            )?;
            Ok(octets)
        };
        match res() {
            Ok(b) => self.origine = Some(b),
            Err(_) => self.incident = true,
        }
    }
    fn basculer(&mut self, cle: String, tiroir: bool) -> bool {
        if self.cle == cle {
            return false;
        }
        self.ecran = self
            .affectations
            .ecrans
            .get(&cle)
            .cloned()
            .unwrap_or_else(|| {
                let mut initial = Ecran::default();
                if self.cle.is_empty() {
                    initial.ouvrir(Panneau::Bibliotheque, tiroir);
                }
                initial
            });
        self.cle = cle;
        true
    }
    pub fn suivre(&mut self, ctx: &egui::Context, titre: &str, tiroir: bool) -> bool {
        #[cfg(target_os = "linux")]
        {
            self.interroger(ctx, titre);
            if let Some(m) = &self.montre {
                let [l, h] = m.taille.map(|v| v as f32);
                let id = identite(Vec2::new(l, h), m.echelle as f32, &m.nom);
                return self.basculer(id, tiroir);
            }
        }
        let (taille, densite) = ctx.input(|i| {
            (
                i.viewport().monitor_size,
                i.viewport().native_pixels_per_point,
            )
        });
        let Some(s) = taille.filter(|v| v.is_finite() && v.x > 0. && v.y > 0.) else {
            if !self.cle.is_empty() {
                return false;
            }
            return self.basculer(ccraft_coeur::empreinte_sha256(b"local"), tiroir);
        };
        let sortie = self.sortie(ctx, titre).unwrap_or_default();
        let id = identite(s, densite.unwrap_or(1.), &sortie);
        self.basculer(id, tiroir)
    }
    /// Demande de temps en temps à Hyprland l'écran de la fenêtre titrée `titre`.
    #[cfg(target_os = "linux")]
    fn interroger(&mut self, ctx: &egui::Context, titre: &str) {
        use crate::linux::hyprland;
        if !hyprland::present() || titre.is_empty() {
            return;
        }
        if let Some(rx) = &self.demande
            && let Ok(v) = rx.try_recv()
        {
            if v.is_some() {
                self.montre = v;
            }
            self.demande = None;
        }
        if self.demande.is_none() && self.interroge.is_none_or(|t| t.elapsed().as_millis() > 800) {
            self.interroge = Some(Instant::now());
            let (tx, rx) = std::sync::mpsc::channel();
            self.demande = Some(rx);
            let fenetre = ctx.viewport_id();
            let ctx = ctx.clone();
            let titre = titre.to_owned();
            std::thread::spawn(move || {
                let _ = tx.send(hyprland::ecran_de(&titre));
                ctx.request_repaint_of(fenetre);
            });
        }
    }
    /// Tant que Hyprland n'a pas répondu, et sur un autre bureau.
    #[cfg(target_os = "linux")]
    fn sortie(&self, _: &egui::Context, _: &str) -> Option<String> {
        None
    }
    #[cfg(target_os = "windows")]
    fn sortie(&self, ctx: &egui::Context, _: &str) -> Option<String> {
        use windows::Win32::{
            Foundation::POINT,
            Graphics::Gdi::{
                GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFOEXW, MonitorFromPoint,
            },
        };
        let p = ctx.input(|i| i.viewport().inner_rect)?.center() * ctx.pixels_per_point();
        let mut info = MONITORINFOEXW::default();
        info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
        // Structure de la bonne taille et moniteur de la fenêtre courante.
        unsafe {
            let m = MonitorFromPoint(
                POINT {
                    x: p.x as i32,
                    y: p.y as i32,
                },
                MONITOR_DEFAULTTONEAREST,
            );
            GetMonitorInfoW(m, &mut info.monitorInfo)
                .as_bool()
                .then(|| String::from_utf16_lossy(&info.szDevice))
        }
    }
    #[cfg(target_os = "macos")]
    fn sortie(&self, ctx: &egui::Context, _: &str) -> Option<String> {
        use objc2_app_kit::NSScreen;
        let p = ctx.input(|i| i.viewport().inner_rect)?.center() * ctx.zoom_factor();
        let liste = NSScreen::screens(objc2::MainThreadMarker::new()?);
        let h = liste.firstObject()?.frame().size.height;
        for e in liste.iter() {
            let f = e.frame();
            let (x, y) = (p.x as f64, h - p.y as f64);
            if x >= f.origin.x
                && y >= f.origin.y
                && x < f.origin.x + f.size.width
                && y < f.origin.y + f.size.height
            {
                return Some(format!("{}-{}", f.origin.x, f.origin.y));
            }
        }
        None
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    fn sortie(&self, _: &egui::Context, _: &str) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::empreinte_sha256;

    fn chemin(nom: &str) -> PathBuf {
        std::env::temp_dir()
            .join(format!("ccraft-poste-{}-{nom}", std::process::id()))
            .join("espaces.json")
    }

    /// 166.2 : un écran débranché, winit garde sa taille quand Hyprland nomme déjà l'autre. La
    /// disposition se cherchait, et s'écrivait, pour un écran qui n'existe pas.
    #[cfg(target_os = "linux")]
    #[test]
    fn la_disposition_suit_l_ecran_restant_quand_l_autre_est_debranche() {
        use crate::linux::hyprland::Reperes;
        let mut m = Memoire::charger(chemin("debranche"));
        let mut suivre = |montre: Option<(&str, [f64; 2], f64)>| {
            m.montre = montre.map(|(nom, taille, echelle)| Reperes {
                nom: nom.into(),
                taille,
                echelle,
            });
            let vue = egui::ViewportInfo {
                monitor_size: Some(Vec2::new(960., 540.)),
                native_pixels_per_point: Some(2.),
                ..Default::default()
            };
            let entree = egui::RawInput {
                viewports: [(egui::ViewportId::ROOT, vue)].into_iter().collect(),
                ..Default::default()
            };
            let ctx = egui::Context::default();
            let mut sortie = ctx.run_ui(entree, |ui| {
                m.suivre(ui.ctx(), "", false);
            });
            sortie.textures_delta.clear();
            m.cle.clone()
        };
        let cle = |id: &str| empreinte_sha256(id.as_bytes());
        assert_eq!(suivre(None), cle("960x540@200-"));
        let externe = ("DP-2", [960., 540.], 2.);
        assert_eq!(suivre(Some(externe)), cle("960x540@200-DP-2"));
        let portable = ("eDP-1", [1440.2, 810.1], 1.3333334);
        assert_eq!(suivre(Some(portable)), cle("1440x810@133-eDP-1"));
    }

    #[test]
    fn chaque_ecran_retrouve_ses_six_espaces_sans_chemin_ni_texte_du_document() {
        let p = chemin("ecrans");
        let (a, b) = (empreinte_sha256(b"bureau"), empreinte_sha256(b"portable"));
        let mut m = Memoire::charger(p.clone());
        assert!(m.basculer(a.clone(), false));
        assert!(!m.ecran.plan().place(Panneau::Bibliotheque).ouvert);
        for (i, e) in Espace::TOUS.into_iter().enumerate() {
            m.ecran.actif = e;
            m.ecran.ouvrir(Panneau::Proprietes, true);
            let reglage = &mut m.ecran.modifier().panneaux[Panneau::Proprietes as usize];
            reglage.bord = Bordure::Bas;
            reglage.dimensionner(170. + i as f32);
        }
        let attendu = m.ecran.clone();
        m.ecrire(true);
        assert!(!p.exists());
        m.ecrire(false);
        assert!(!m.incident);
        assert!(m.basculer(b.clone(), false));
        assert_eq!(m.ecran, Ecran::default());
        m.ecran.actif = Espace::Studio;
        m.ecrire(false);
        let brut = std::fs::read_to_string(&p).unwrap();
        assert!(!brut.contains("bureau") && !brut.contains("portable") && !brut.contains('/'));
        let mut m = Memoire::charger(p.clone());
        assert!(m.basculer(a, true));
        assert_eq!(m.ecran, attendu);
        m.ecran.reinitialiser();
        assert_eq!(
            m.ecran.plan(),
            DispositionEspace::initiale(Espace::Personnalise)
        );
        m.ecran.actif = Espace::Documentation;
        assert_eq!(m.ecran.plan().place(Panneau::Proprietes).hauteur, 171.);
        assert!(m.basculer(b, true));
        assert_eq!(m.ecran.actif, Espace::Studio);
        std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
    }

    #[test]
    fn le_fichier_inconnu_ou_modifie_ailleurs_reste_intact_et_les_tailles_sont_bornees() {
        let p = chemin("lecture");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        let cle = empreinte_sha256(b"ecran");
        for brut in [
            "{",
            r#"{"version":2,"ecrans":{}}"#,
            r#"{"version":1,"ecrans":{"nom":{}}}"#,
        ] {
            std::fs::write(&p, brut).unwrap();
            let mut m = Memoire::charger(p.clone());
            assert!(m.incident);
            m.basculer(cle.clone(), true);
            m.ecran.actif = Espace::Studio;
            m.ecrire(false);
            assert_eq!(std::fs::read_to_string(&p).unwrap(), brut);
        }
        let mut f = Fichier {
            version: 1,
            ..Default::default()
        };
        let v = &mut f.ecrans.entry(cle.clone()).or_default().modifier().panneaux[0];
        v.largeur = 10000.;
        v.hauteur = -42.;
        std::fs::write(&p, serde_json::to_vec(&f).unwrap()).unwrap();
        let mut m = Memoire::charger(p.clone());
        m.basculer(cle, true);
        let v = m.ecran.plan().panneaux[0];
        assert_eq!((v.largeur, v.hauteur), (620., 136.));
        std::fs::write(&p, b"autre").unwrap();
        m.ecran.actif = Espace::Comparaison;
        m.ecrire(false);
        assert!(m.incident);
        assert_eq!(std::fs::read(&p).unwrap(), b"autre");
        std::fs::remove_dir_all(p.parent().unwrap()).unwrap();
    }
}
