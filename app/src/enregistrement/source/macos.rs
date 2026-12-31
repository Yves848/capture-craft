//! Les images et le son de l'écran par ScreenCaptureKit : un seul flux porte les deux, datés par
//! la même horloge.
//!
//! Le filtre est celui des captures (ADR 0056) : notre application est exclue, et ses fenêtres de
//! travail exceptées. Le contour et le panneau de l'enregistrement n'y entrent donc jamais.

use super::super::depot::{Commande, Depot};
use super::super::images::{Ordre, Trame};
use super::super::son::{Bloc, CADENCE, VOIES};
use super::{Cible, Demande, Flux, Refus};
use crate::capture::macos::{contenu_partageable, nos_fenetres_de_travail, texte_de};
use crate::langue::tr;
use block2::RcBlock;
use dispatch2::DispatchQueue;
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AllocAnyThread, DefinedClass, define_class, msg_send};
use objc2_core_audio_types::{AudioBuffer, AudioBufferList};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_core_graphics::kCGColorSpaceSRGB;
use objc2_core_media::{CMBlockBuffer, CMClock, CMSampleBuffer, CMTime, CMTimeFlags};
use objc2_core_video::{
    CVPixelBufferGetBaseAddress, CVPixelBufferGetBytesPerRow, CVPixelBufferGetHeight,
    CVPixelBufferGetWidth, CVPixelBufferLockBaseAddress, CVPixelBufferLockFlags,
    CVPixelBufferUnlockBaseAddress,
};
use objc2_foundation::{NSArray, NSError};
use objc2_screen_capture_kit::{
    SCContentFilter, SCShareableContent, SCStream, SCStreamConfiguration, SCStreamDelegate,
    SCStreamOutput, SCStreamOutputType,
};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// Des pixels de quatre octets, bleu, vert, rouge : `BGRA`.
const BGRA: u32 = u32::from_be_bytes(*b"BGRA");
const DELAI: Duration = Duration::from_secs(10);
/// L'arrêt demandé depuis la barre des menus de macOS.
const ARRETE_PAR_L_UTILISATEUR: isize = -3817;

define_class!(
    // SAFETY: `NSObject` n'impose rien à ses sous-classes, et celle-ci n'a pas de `Drop`.
    #[unsafe(super(NSObject))]
    #[name = "CaptureCraftEnregistrement"]
    #[ivars = Depot]
    struct Reception;

    unsafe impl NSObjectProtocol for Reception {}

    unsafe impl SCStreamOutput for Reception {
        #[unsafe(method(stream:didOutputSampleBuffer:ofType:))]
        fn recevoir(&self, _: &SCStream, donnees: &CMSampleBuffer, genre: SCStreamOutputType) {
            let depot = self.ivars();
            if genre == SCStreamOutputType::Screen {
                // Une image sans pixels dit que rien n'a bougé.
                if let Some(image) = image(donnees) {
                    depot.image(image, instant(donnees));
                }
            } else if genre == SCStreamOutputType::Audio
                && let Some(echantillons) = son(donnees)
            {
                depot.son(Bloc {
                    quand: instant(donnees),
                    echantillons,
                });
            }
        }
    }

    unsafe impl SCStreamDelegate for Reception {
        #[unsafe(method(stream:didStopWithError:))]
        fn arrete(&self, _: &SCStream, erreur: &NSError) {
            if erreur.code() == ARRETE_PAR_L_UTILISATEUR {
                self.ivars().commander(Commande::Arreter(Instant::now()));
            } else {
                self.ivars()
                    .panne(erreur.localizedDescription().to_string());
            }
        }
    }
);

impl Reception {
    fn nouvelle(depot: Depot) -> Retained<Reception> {
        let ceci = Reception::alloc().set_ivars(depot);
        // SAFETY: `init` de `NSObject`, sans argument.
        unsafe { msg_send![super(ceci), init] }
    }
}

fn secondes(t: CMTime) -> f64 {
    if t.timescale == 0 {
        return 0.0;
    }
    t.value as f64 / f64::from(t.timescale)
}

/// Quand ces données ont paru, sur l'horloge de l'application. Celle du système et la nôtre
/// comptent le même temps ; seul leur zéro diffère.
fn instant(donnees: &CMSampleBuffer) -> Instant {
    // SAFETY: lectures seules, sur un tampon que le système vient de nous donner.
    let retard = unsafe {
        secondes(CMClock::host_time_clock().time()) - secondes(donnees.presentation_time_stamp())
    };
    let maintenant = Instant::now();
    if (0.0..5.0).contains(&retard) {
        maintenant
            .checked_sub(Duration::from_secs_f64(retard))
            .unwrap_or(maintenant)
    } else {
        maintenant
    }
}

fn image(donnees: &CMSampleBuffer) -> Option<Trame> {
    // SAFETY: les pixels ne se lisent que verrouillés, dans les bornes que le tampon annonce.
    unsafe {
        let pixels = donnees.image_buffer()?;
        let lecture = CVPixelBufferLockFlags::ReadOnly;
        if CVPixelBufferLockBaseAddress(&pixels, lecture) != 0 {
            return None;
        }
        let base = CVPixelBufferGetBaseAddress(&pixels).cast::<u8>();
        let (l, h) = (
            CVPixelBufferGetWidth(&pixels),
            CVPixelBufferGetHeight(&pixels),
        );
        let ligne = CVPixelBufferGetBytesPerRow(&pixels);
        let trame = (!base.is_null()).then(|| {
            let octets = std::slice::from_raw_parts(base, ligne * h);
            Trame::decoupee(octets, ligne, Ordre::Bvr, [0, 0, l as u32, h as u32])
        });
        CVPixelBufferUnlockBaseAddress(&pixels, lecture);
        trame?
    }
}

/// Deux tampons, un par voie : ce que donne ScreenCaptureKit. La liste du système en déclare un,
/// et laisse la suite à qui l'alloue.
#[repr(C)]
struct Liste {
    premier: AudioBufferList,
    second: AudioBuffer,
}

/// Le son, entrelacé. ScreenCaptureKit le rend en flottants, une voie après l'autre.
fn son(donnees: &CMSampleBuffer) -> Option<Vec<f32>> {
    // SAFETY: la liste a la place de deux tampons, sa taille est dite ; ses pointeurs vivent
    // autant que `bloc`, relâché après lecture.
    unsafe {
        let mut liste = std::mem::zeroed::<Liste>();
        let mut bloc: *mut CMBlockBuffer = std::ptr::null_mut();
        let etat = donnees.audio_buffer_list_with_retained_block_buffer(
            std::ptr::null_mut(),
            (&raw mut liste).cast(),
            std::mem::size_of::<Liste>(),
            None,
            None,
            0,
            &mut bloc,
        );
        let _bloc =
            std::ptr::NonNull::new(bloc).map(|b| objc2_core_foundation::CFRetained::from_raw(b));
        if etat != 0 {
            return None;
        }
        let nombre = (liste.premier.mNumberBuffers as usize).min(2);
        let tampons = std::slice::from_raw_parts(
            (&raw const liste.premier.mBuffers).cast::<AudioBuffer>(),
            nombre,
        );
        let lire = |t: &AudioBuffer| {
            if t.mData.is_null() {
                return &[][..];
            }
            std::slice::from_raw_parts(t.mData.cast::<f32>(), t.mDataByteSize as usize / 4)
        };
        match tampons {
            [seul] if seul.mNumberChannels as usize == VOIES => Some(lire(seul).to_vec()),
            [seul] => Some(lire(seul).iter().flat_map(|&v| [v; VOIES]).collect()),
            [gauche, droite] => Some(
                lire(gauche)
                    .iter()
                    .zip(lire(droite))
                    .flat_map(|(&g, &d)| [g, d])
                    .collect(),
            ),
            _ => None,
        }
    }
}

/// Le flux du système, arrêté quand on le lâche.
struct EnCours {
    flux: Retained<SCStream>,
    _reception: Retained<Reception>,
}
// SAFETY: `SCStream` se pilote depuis n'importe quel fil ; ses données arrivent sur notre file.
unsafe impl Send for EnCours {}

impl Drop for EnCours {
    fn drop(&mut self) {
        let (vers, depuis) = mpsc::channel();
        let bloc = RcBlock::new(move |_: *mut NSError| {
            let _ = vers.send(());
        });
        // SAFETY: arrêter un flux déjà arrêté rend une erreur, qu'on ignore.
        unsafe { self.flux.stopCaptureWithCompletionHandler(Some(&bloc)) };
        let _ = depuis.recv_timeout(Duration::from_secs(2));
    }
}

pub fn ouvrir(cible: &Cible, demande: Demande, depot: &Depot) -> Result<Flux, Refus> {
    match lancer(cible, demande, depot) {
        Ok(flux) => Ok(Flux::de([Box::new(flux) as Box<dyn std::any::Any + Send>])),
        // Le système ne dit pas lequel des deux il refuse : l'image seule le dira.
        Err(e) if demande.son => {
            let sans = Demande {
                son: false,
                ..demande
            };
            match lancer(cible, sans, &Depot::default()) {
                Ok(_) => Err(Refus::Son(e)),
                Err(e) => Err(Refus::Image(e)),
            }
        }
        Err(e) => Err(Refus::Image(e)),
    }
}

fn lancer(cible: &Cible, demande: Demande, depot: &Depot) -> Result<EnCours, String> {
    let t = &tr().enregistrement;
    let contenu = contenu_partageable()?;
    let pid = std::process::id() as i32;
    // SAFETY: lectures seules du contenu partageable, et des réglages qui nous appartiennent.
    let (flux, reception) = unsafe {
        let ecran = contenu
            .displays()
            .iter()
            .find(|e| {
                let c = e.frame();
                cible.ecran.cadre == Some([c.origin.x, c.origin.y, c.size.width, c.size.height])
            })
            .ok_or(t.ecran_change)?;
        let nous: Vec<_> = contenu
            .applications()
            .iter()
            .filter(|a| a.processID() == pid)
            .collect();
        let filtre = SCContentFilter::initWithDisplay_excludingApplications_exceptingWindows(
            SCContentFilter::alloc(),
            &ecran,
            &NSArray::from_retained_slice(&nous),
            &NSArray::from_retained_slice(&nos_fenetres_de_travail(&contenu, pid)),
        );
        let densite = f64::from(SCShareableContent::infoForFilter(&filtre).pointPixelScale());
        let densite = if densite > 0.0 { densite } else { 1.0 };
        let zone = cible.zone;
        let r = SCStreamConfiguration::new();
        r.setSourceRect(CGRect {
            origin: CGPoint {
                x: f64::from(zone.x) / densite,
                y: f64::from(zone.y) / densite,
            },
            size: CGSize {
                width: f64::from(zone.largeur) / densite,
                height: f64::from(zone.hauteur) / densite,
            },
        });
        r.setWidth(zone.largeur as usize);
        r.setHeight(zone.hauteur as usize);
        r.setPixelFormat(BGRA);
        r.setColorSpaceName(kCGColorSpaceSRGB);
        // Le pointeur fait partie de ce qu'on montre.
        r.setShowsCursor(true);
        r.setMinimumFrameInterval(CMTime {
            value: 1,
            timescale: demande.cadence as i32,
            flags: CMTimeFlags::Valid,
            epoch: 0,
        });
        r.setQueueDepth(4);
        if demande.son {
            r.setCapturesAudio(true);
            r.setSampleRate(CADENCE as isize);
            r.setChannelCount(VOIES as isize);
        }
        let reception = Reception::nouvelle(depot.clone());
        let flux = SCStream::initWithFilter_configuration_delegate(
            SCStream::alloc(),
            &filtre,
            &r,
            Some(ProtocolObject::from_ref(&*reception)),
        );
        let sortie = ProtocolObject::from_ref(&*reception);
        let genres = [
            Some(SCStreamOutputType::Screen),
            demande.son.then_some(SCStreamOutputType::Audio),
        ];
        for genre in genres.into_iter().flatten() {
            // Une file chacun : une image longue à copier ne retient pas le son.
            let file = DispatchQueue::new("capture-craft.enregistrement", None);
            flux.addStreamOutput_type_sampleHandlerQueue_error(sortie, genre, Some(&file))
                .map_err(|e| e.localizedDescription().to_string())?;
        }
        (flux, reception)
    };
    let (vers, depuis) = mpsc::channel();
    let bloc = RcBlock::new(move |erreur: *mut NSError| {
        let _ = vers.send(if erreur.is_null() {
            Ok(())
        } else {
            Err(texte_de(erreur))
        });
    });
    let en_cours = EnCours {
        flux,
        _reception: reception,
    };
    // SAFETY: le bloc est copié par le système, et ne sert qu'une fois.
    unsafe { en_cours.flux.startCaptureWithCompletionHandler(Some(&bloc)) };
    match depuis.recv_timeout(DELAI) {
        Ok(Ok(())) => Ok(en_cours),
        Ok(Err(e)) => Err(e),
        Err(_) => Err(t.aucune_image.into()),
    }
}
