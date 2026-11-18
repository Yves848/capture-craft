//! Windows Graphics Capture, par la bibliothèque `windows-capture`.
//!
//! Une session par écran, arrêtée à la première image reçue. La bordure de capture est
//! demandée absente : c'est ce qui n'est possible qu'à partir de Windows 11.

use super::{Ecran, Prise};
use crate::geometrie::ImageRvba;
use std::sync::mpsc::{self, Sender};
use std::time::{Duration, Instant};
use windows_capture::capture::{Context, GraphicsCaptureApiHandler};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::InternalCaptureControl;
use windows_capture::monitor::Monitor;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};

type Erreur = Box<dyn std::error::Error + Send + Sync>;

struct UneImage {
    vers: Sender<Result<ImageRvba, String>>,
}

impl GraphicsCaptureApiHandler for UneImage {
    type Flags = Sender<Result<ImageRvba, String>>;
    type Error = Erreur;

    fn new(ctx: Context<Self::Flags>) -> Result<Self, Self::Error> {
        Ok(Self { vers: ctx.flags })
    }

    fn on_frame_arrived(
        &mut self,
        frame: &mut Frame,
        controle: InternalCaptureControl,
    ) -> Result<(), Self::Error> {
        let resultat = (|| -> Result<ImageRvba, String> {
            let tampon = frame.buffer().map_err(|e| format!("lecture de l'image : {e}"))?;
            let (largeur, hauteur) = (tampon.width(), tampon.height());
            let mut sans_remplissage = Vec::new();
            let octets = tampon.as_nopadding_buffer(&mut sans_remplissage).to_vec();
            let attendu = largeur as usize * hauteur as usize * 4;
            if octets.len() != attendu {
                return Err(format!("{} octets reçus, {attendu} attendus", octets.len()));
            }
            Ok(ImageRvba { largeur, hauteur, octets })
        })();
        let _ = self.vers.send(resultat);
        controle.stop();
        Ok(())
    }
}

pub fn capturer_tout() -> Result<Vec<Prise>, String> {
    let ecrans = Monitor::enumerate().map_err(|e| format!("énumération des écrans : {e}"))?;
    let mut prises = Vec::new();
    for (rang, moniteur) in ecrans.into_iter().enumerate() {
        let nom = moniteur
            .device_string()
            .or_else(|_| moniteur.name())
            .unwrap_or_else(|e| format!("écran {rang} ({e})"));
        let mut details = Vec::new();
        match (moniteur.width(), moniteur.height()) {
            (Ok(l), Ok(h)) => details.push(format!("mode d'affichage annoncé : {l}×{h}")),
            _ => details.push("mode d'affichage illisible".into()),
        }
        let debut = Instant::now();
        let (vers, depuis) = mpsc::channel();
        let reglages = Settings::new(
            moniteur,
            CursorCaptureSettings::WithoutCursor,
            DrawBorderSettings::WithoutBorder,
            SecondaryWindowSettings::Default,
            MinimumUpdateIntervalSettings::Default,
            DirtyRegionSettings::Default,
            ColorFormat::Rgba8,
            vers,
        );
        // `start` prend le fil courant jusqu'à l'arrêt de la session : un fil par écran.
        let fil = std::thread::spawn(move || UneImage::start(reglages).map_err(|e| e.to_string()));
        let image = match depuis.recv_timeout(Duration::from_secs(10)) {
            Ok(r) => r,
            Err(_) => match fil.is_finished().then(|| fil.join()) {
                Some(Ok(Err(e))) => Err(format!("la session de capture a échoué : {e}")),
                _ => Err("aucune image reçue en 10 secondes".into()),
            },
        };
        prises.push(Prise {
            ecran: Ecran { rang, nom, origine_points: None, taille_points: None, densite: None },
            image,
            duree_ms: debut.elapsed().as_secs_f64() * 1000.0,
            details,
        });
    }
    Ok(prises)
}
