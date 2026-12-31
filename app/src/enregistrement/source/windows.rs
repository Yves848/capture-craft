//! Les images de l'écran par Windows Graphics Capture : la session des captures, qu'on laisse
//! ouverte au lieu de l'arrêter à la première image.
//!
//! Windows n'exclut pas une application, mais une fenêtre : le contour et le panneau de
//! l'enregistrement portent `WDA_EXCLUDEFROMCAPTURE`, posé avant que la source s'ouvre.

use super::super::depot::Depot;
use super::super::images::{Ordre, Trame};
use super::Cible;
use crate::capture::hdr;
use crate::capture::windows::{blanc_sdr, geometrie_du_moniteur};
use crate::langue::tr;
use ccraft_coeur::RectPx;
use std::time::{Duration, Instant};
use windows::Win32::Graphics::Gdi::HMONITOR;
use windows::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};
use windows_capture::capture::{CaptureControl, Context, GraphicsCaptureApiHandler};
use windows_capture::frame::Frame;
use windows_capture::graphics_capture_api::{GraphicsCaptureApi, InternalCaptureControl};
use windows_capture::monitor::Monitor;
use windows_capture::settings::{
    ColorFormat, CursorCaptureSettings, DirtyRegionSettings, DrawBorderSettings,
    MinimumUpdateIntervalSettings, SecondaryWindowSettings, Settings,
};

type Erreur = Box<dyn std::error::Error + Send + Sync>;

/// L'instant d'une date du compteur de Windows, en centaines de nanosecondes : celle des images
/// et celle du son.
pub fn instant(date: i64) -> Instant {
    let maintenant = Instant::now();
    let (mut compte, mut frequence) = (0, 0);
    // SAFETY: deux lectures dans des entiers qui nous appartiennent.
    let lu = unsafe {
        QueryPerformanceCounter(&mut compte).is_ok()
            && QueryPerformanceFrequency(&mut frequence).is_ok()
    };
    if !lu || frequence <= 0 {
        return maintenant;
    }
    let ici = i128::from(compte) * 10_000_000 / i128::from(frequence);
    match u64::try_from(ici - i128::from(date)) {
        Ok(retard) if retard < 50_000_000 => maintenant
            .checked_sub(Duration::from_nanos(retard * 100))
            .unwrap_or(maintenant),
        _ => maintenant,
    }
}

#[derive(Clone)]
struct Voulu {
    depot: Depot,
    zone: RectPx,
    image: [u32; 2],
    /// Pour un écran HDR : l'octet sRGB de chaque demi-flottant.
    table: Option<Vec<u8>>,
}

struct Suite(Voulu);

impl GraphicsCaptureApiHandler for Suite {
    type Flags = Voulu;
    type Error = Erreur;

    fn new(contexte: Context<Voulu>) -> Result<Self, Erreur> {
        Ok(Suite(contexte.flags))
    }

    fn on_frame_arrived(
        &mut self,
        image: &mut Frame,
        controle: InternalCaptureControl,
    ) -> Result<(), Erreur> {
        match self.0.lire(image) {
            Ok((trame, quand)) => self.0.depot.image(trame, quand),
            Err(e) => {
                self.0.depot.panne(e);
                controle.stop();
            }
        }
        Ok(())
    }

    fn on_closed(&mut self) -> Result<(), Erreur> {
        self.0.depot.panne(tr().enregistrement.ecran_change.into());
        Ok(())
    }
}

impl Voulu {
    fn lire(&self, image: &mut Frame) -> Result<(Trame, Instant), String> {
        let t = &tr().enregistrement;
        if [image.width(), image.height()] != self.image {
            return Err(t.ecran_change.into());
        }
        let quand = image
            .timestamp()
            .map_or_else(|_| Instant::now(), |d| instant(d.Duration));
        let z = self.zone;
        let mut tampon = image
            .buffer_crop(z.x, z.y, z.x + z.largeur, z.y + z.hauteur)
            .map_err(|e| (tr().capture.lecture_de_l_image)(&e.to_string()))?;
        let ligne = tampon.row_pitch() as usize;
        let octets = tampon.as_raw_buffer();
        let taille = [z.largeur, z.hauteur];
        let trame = match &self.table {
            None => Trame::decoupee(octets, ligne, Ordre::Bvr, [0, 0, taille[0], taille[1]]),
            Some(table) => {
                let mut rvba = Vec::with_capacity(taille[0] as usize * taille[1] as usize * 4);
                for rang in octets.chunks(ligne).take(taille[1] as usize) {
                    for p in &rang.as_chunks::<8>().0[..taille[0] as usize] {
                        let c = |i: usize| table[usize::from(u16::from_le_bytes([p[i], p[i + 1]]))];
                        rvba.extend([c(0), c(2), c(4), 255]);
                    }
                }
                Trame::nouvelle(taille, Ordre::Rvb, rvba)
            }
        };
        Ok((trame.ok_or(t.format_inconnu)?, quand))
    }
}

/// La session, arrêtée quand on la lâche.
pub struct EnCours(Option<CaptureControl<Suite, Erreur>>);

impl Drop for EnCours {
    fn drop(&mut self) {
        if let Some(session) = self.0.take() {
            let _ = session.stop();
        }
    }
}

pub fn ouvrir(cible: &Cible, cadence: u32, depot: &Depot) -> Result<EnCours, String> {
    let t = &tr().enregistrement;
    let moniteurs = Monitor::enumerate().map_err(|e| (tr().capture.enumeration)(&e.to_string()))?;
    let (moniteur, peripherique) = moniteurs
        .into_iter()
        .find_map(|m| {
            let (cadre, _, nom) = geometrie_du_moniteur(HMONITOR(m.as_raw_hmonitor()));
            (cadre.is_some() && cadre == cible.ecran.cadre).then_some((m, nom))
        })
        .ok_or(t.ecran_change)?;
    // Un état HDR illisible se traite comme un écran ordinaire, comme pour une capture.
    let blanc = peripherique.and_then(|p| blanc_sdr(&p).ok().flatten());
    let voulu = Voulu {
        depot: depot.clone(),
        zone: cible.zone,
        image: cible.image,
        table: blanc.map(hdr::table_vers_srgb),
    };
    let format = if blanc.is_some() {
        ColorFormat::Rgba16F
    } else {
        ColorFormat::Bgra8
    };
    let intervalle = match GraphicsCaptureApi::is_minimum_update_interval_supported() {
        Ok(true) => MinimumUpdateIntervalSettings::Custom(
            // Un peu moins que l'intervalle : une image tombée juste avant ne se perd pas.
            Duration::from_secs(1) / cadence.max(1) * 9 / 10,
        ),
        _ => MinimumUpdateIntervalSettings::Default,
    };
    let lancer = |bordure| {
        Suite::start_free_threaded(Settings::new(
            moniteur,
            // Le pointeur fait partie de ce qu'on montre : Windows le dessine de lui-même.
            CursorCaptureSettings::Default,
            bordure,
            SecondaryWindowSettings::Default,
            intervalle,
            DirtyRegionSettings::Default,
            format,
            voulu.clone(),
        ))
        .map_err(|e| e.to_string())
    };
    let session = lancer(DrawBorderSettings::WithoutBorder).or_else(|e| {
        // Un Windows qui refuse d'enlever sa bordure jaune la montre à l'écran, pas dans l'image.
        if e.contains("Border") {
            lancer(DrawBorderSettings::Default)
        } else {
            Err(e)
        }
    })?;
    Ok(EnCours(Some(session)))
}
