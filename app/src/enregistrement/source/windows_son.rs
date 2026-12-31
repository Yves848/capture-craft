//! Le son du bureau sous Windows : ce que joue la sortie par défaut, par WASAPI, en écoute.
//!
//! La panne gardée ici : **brancher un casque en cours de route**. L'ancienne sortie se tait, ou
//! disparaît. La sortie par défaut se relit chaque seconde, et on suit celle où le son est.

use super::super::depot::Depot;
use super::super::son::{Bloc, CADENCE, VOIES};
use super::Fil;
use super::windows::instant;
use crate::langue::tr;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
    AUDCLNT_STREAMFLAGS_LOOPBACK, AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, IAudioCaptureClient,
    IAudioClient, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, WAVEFORMATEX, eConsole,
    eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize,
};

/// `WAVE_FORMAT_IEEE_FLOAT`.
const FLOTTANTS: u16 = 3;
/// Une demi-seconde de tampon, en centaines de nanosecondes.
const TAMPON: i64 = 5_000_000;

/// COM, ouvert pour ce fil et refermé avec lui.
struct Com;

impl Com {
    fn ouvrir() -> windows::core::Result<Com> {
        // SAFETY: refermé par le même fil, dans `Drop`.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
        Ok(Com)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: suit un `CoInitializeEx` réussi, sur le même fil.
        unsafe { CoUninitialize() };
    }
}

struct Ecoute {
    client: IAudioClient,
    lecture: IAudioCaptureClient,
    sortie: String,
}

impl Drop for Ecoute {
    fn drop(&mut self) {
        // SAFETY: arrêter un client déjà arrêté est sans effet.
        let _ = unsafe { self.client.Stop() };
    }
}

fn identifiant(sortie: &IMMDevice) -> windows::core::Result<String> {
    // SAFETY: le texte rendu nous revient, et se libère une fois copié.
    unsafe {
        let id = sortie.GetId()?;
        let texte = id.to_string().unwrap_or_default();
        CoTaskMemFree(Some(id.0.cast_const().cast()));
        Ok(texte)
    }
}

fn par_defaut(sorties: &IMMDeviceEnumerator) -> windows::core::Result<IMMDevice> {
    // SAFETY: un appel sans pointeur.
    unsafe { sorties.GetDefaultAudioEndpoint(eRender, eConsole) }
}

impl Ecoute {
    fn ouvrir(sorties: &IMMDeviceEnumerator) -> Result<Ecoute, String> {
        let t = &tr().enregistrement;
        let sortie = par_defaut(sorties).map_err(|_| t.sans_sortie_de_son)?;
        let bloc = (VOIES * 4) as u16;
        let format = WAVEFORMATEX {
            wFormatTag: FLOTTANTS,
            nChannels: VOIES as u16,
            nSamplesPerSec: CADENCE,
            nAvgBytesPerSec: CADENCE * u32::from(bloc),
            nBlockAlign: bloc,
            wBitsPerSample: 32,
            cbSize: 0,
        };
        // SAFETY: `format` vit le temps de l'appel ; Windows convertit vers lui.
        let ouvrir = || unsafe {
            let client: IAudioClient = sortie.Activate(CLSCTX_ALL, None)?;
            client.Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK
                    | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                    | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
                TAMPON,
                0,
                &format,
                None,
            )?;
            let lecture: IAudioCaptureClient = client.GetService()?;
            client.Start()?;
            Ok(Ecoute {
                client,
                lecture,
                sortie: identifiant(&sortie)?,
            })
        };
        ouvrir().map_err(|e: windows::core::Error| (t.son_refuse)(&e.message()))
    }

    /// Donne tout ce qui est venu. Quand rien ne joue, rien ne vient : la piste comble.
    fn vider(&self, depot: &Depot) -> windows::core::Result<()> {
        // SAFETY: le tampon rendu a `nombre` échantillons par voie, et se lit avant d'être rendu.
        unsafe {
            while self.lecture.GetNextPacketSize()? > 0 {
                let (mut donnees, mut nombre, mut drapeaux) = (std::ptr::null_mut(), 0, 0);
                let mut date = 0;
                self.lecture.GetBuffer(
                    &mut donnees,
                    &mut nombre,
                    &mut drapeaux,
                    None,
                    Some(&mut date),
                )?;
                let taille = nombre as usize * VOIES;
                let muet = drapeaux & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
                let echantillons = if muet || donnees.is_null() {
                    vec![0.0; taille]
                } else {
                    std::slice::from_raw_parts(donnees.cast::<f32>(), taille).to_vec()
                };
                self.lecture.ReleaseBuffer(nombre)?;
                depot.son(Bloc {
                    quand: instant(date as i64),
                    echantillons,
                });
            }
        }
        Ok(())
    }
}

pub fn ouvrir(depot: &Depot) -> Result<Fil, String> {
    let depot = depot.clone();
    let (vers, depuis) = mpsc::channel();
    let fil = Fil::lancer("son", move |arret| {
        let refus = |e: windows::core::Error| (tr().enregistrement.son_refuse)(&e.message());
        let preparer = || {
            let com = Com::ouvrir().map_err(refus)?;
            // SAFETY: COM est ouvert sur ce fil.
            let sorties: IMMDeviceEnumerator =
                unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
                    .map_err(refus)?;
            let ecoute = Ecoute::ouvrir(&sorties)?;
            Ok((com, sorties, ecoute))
        };
        let (_com, sorties, mut ecoute) = match preparer() {
            Ok(tout) => {
                let _ = vers.send(Ok(()));
                tout
            }
            Err(e) => {
                let _: Result<_, _> = vers.send(Err(e));
                return;
            }
        };
        let mut relue = Instant::now();
        while !arret() {
            let mut perdue = ecoute.vider(&depot).is_err();
            if relue.elapsed() >= Duration::from_secs(1) {
                relue = Instant::now();
                perdue |= par_defaut(&sorties)
                    .and_then(|s| identifiant(&s))
                    .is_ok_and(|id| id != ecoute.sortie);
            }
            if perdue {
                // La sortie qui la remplace peut mettre un instant à paraître.
                let limite = Instant::now() + Duration::from_secs(3);
                ecoute = loop {
                    match Ecoute::ouvrir(&sorties) {
                        Ok(suivante) => break suivante,
                        Err(e) if arret() || Instant::now() > limite => {
                            return depot.panne_du_son(e);
                        }
                        Err(_) => std::thread::sleep(Duration::from_millis(100)),
                    }
                };
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    })?;
    match depuis.recv_timeout(Duration::from_secs(5)) {
        Ok(Ok(())) => Ok(fil),
        Ok(Err(e)) => Err(e),
        Err(_) => Err(tr().enregistrement.sans_sortie_de_son.into()),
    }
}
