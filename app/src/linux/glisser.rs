//! Le glisser-déposer sous Wayland, dans les deux sens — issue #82, ADR 0057.
//!
//! winit ne le connaît pas sous Wayland : ni un fichier qu'on glisse hors d'une vignette, ni
//! un fichier lâché sur l'éditeur. Wayland n'accepte un glisser que de l'application dont une
//! fenêtre tient le bouton enfoncé, preuve à l'appui : le numéro de série de l'appui. Il faut
//! donc la connexion même de winit, pas une autre. On y ouvre notre propre file d'événements,
//! avec notre siège et notre pointeur : le compositeur y répète ce qu'il dit à winit, dont ce
//! numéro de série.
//!
//! La panne silencieuse : **l'ordre d'arrivée**. Hyprland ne parle de ce qui glisse qu'au
//! premier `wl_data_device` d'une application, et egui en ouvre un pour son presse-papiers.
//! [`installer`] passe donc avant la première fenêtre ; après, rien n'arriverait, sans erreur.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::os::fd::AsFd;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use ccraft_coeur::ImageRvba;
use eframe::egui;
use wayland_client::globals::{GlobalListContents, registry_queue_init};
use wayland_client::protocol::wl_data_device_manager::{DndAction, WlDataDeviceManager};
use wayland_client::protocol::{
    wl_buffer, wl_compositor, wl_data_device, wl_data_offer, wl_data_source, wl_pointer,
    wl_registry, wl_seat, wl_shm, wl_shm_pool, wl_surface,
};
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, WEnum, delegate_noop, event_created_child,
};

use super::hyprland;
use super::presse_papiers::{adresse, fichiers};
use crate::capture::geometrie::reduire;
use crate::langue::tr;
use crate::selection::verrou;

const FICHIERS: &str = "text/uri-list";
/// Le plus grand côté de l'image qui suit le pointeur, en points.
const COTE_DE_L_APERCU: u32 = 160;
/// `BTN_LEFT`, de `linux/input-event-codes.h`.
const GAUCHE: u32 = 0x110;

/// Ce qu'il faut pour lancer un glisser depuis le fil de l'interface.
struct Outils {
    connexion: Connection,
    file: QueueHandle<Fil>,
    gestionnaire: WlDataDeviceManager,
    appareil: wl_data_device::WlDataDevice,
    compositeur: wl_compositor::WlCompositor,
    memoire: wl_shm::WlShm,
}

/// Un glisser parti d'ici.
struct Depart {
    source: wl_data_source::WlDataSource,
    icone: wl_surface::WlSurface,
    liste: Vec<u8>,
    deposee: Option<Arc<AtomicBool>>,
}

/// Un glisser au-dessus d'une de nos fenêtres.
#[derive(Default)]
struct Arrivee {
    /// La fenêtre, par son titre ; `None` quand rien ne glisse au-dessus d'aucune.
    survolee: Option<String>,
    /// Le dernier endroit du pointeur dans elle, en points de sa surface : il reste lisible
    /// après le dépôt, que l'éditeur lit à la passe suivante.
    place: Option<(String, [f64; 2])>,
    deposes: Vec<(String, PathBuf)>,
}

#[derive(Default)]
struct Partage {
    /// La surface sous le pointeur, et le numéro de série du bouton gauche qui y est tenu.
    surface: Option<wl_surface::WlSurface>,
    appui: Option<(wl_surface::WlSurface, u32)>,
    depart: Option<Depart>,
    arrivee: Arrivee,
    /// Ce qui réveille l'interface, et l'identifiant de chaque fenêtre par son titre.
    reveil: Option<egui::Context>,
    fenetres: HashMap<String, egui::ViewportId>,
}

static OUTILS: OnceLock<Outils> = OnceLock::new();

fn partage() -> &'static Mutex<Partage> {
    static PARTAGE: OnceLock<Mutex<Partage>> = OnceLock::new();
    PARTAGE.get_or_init(Mutex::default)
}

/// Réveille la fenêtre titrée `titre`.
fn reveiller(p: &Partage, titre: &str) {
    if let (Some(reveil), Some(id)) = (&p.reveil, p.fenetres.get(titre)) {
        reveil.request_repaint_of(*id);
    }
}

// --- Le fil des événements --------------------------------------------------------------------------

#[derive(Default)]
struct Fil {
    pointeur: Option<wl_pointer::WlPointer>,
    /// L'offre au-dessus de nos fenêtres, prise ou non. Le protocole la rend quand elle les
    /// quitte : la rendre plus tôt annule le glisser entier sous Sway (wlroots), y compris celui
    /// d'une vignette qui part vers une autre application en passant sur sa propre fenêtre.
    offre: Option<wl_data_offer::WlDataOffer>,
}

/// Les formats d'une offre, dits un à un après elle.
type Formats = Mutex<Vec<String>>;

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Fil {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(Fil: WlDataDeviceManager);
delegate_noop!(Fil: wl_compositor::WlCompositor);
delegate_noop!(Fil: ignore wl_shm::WlShm);
delegate_noop!(Fil: wl_shm_pool::WlShmPool);
delegate_noop!(Fil: ignore wl_surface::WlSurface);

impl Dispatch<wl_buffer::WlBuffer, ()> for Fil {
    fn event(
        _: &mut Self,
        tampon: &wl_buffer::WlBuffer,
        evenement: wl_buffer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if matches!(evenement, wl_buffer::Event::Release) {
            tampon.destroy();
        }
    }
}

impl Dispatch<wl_seat::WlSeat, ()> for Fil {
    fn event(
        fil: &mut Self,
        siege: &wl_seat::WlSeat,
        evenement: wl_seat::Event,
        _: &(),
        _: &Connection,
        file: &QueueHandle<Self>,
    ) {
        // Une souris se branche et se débranche.
        if let wl_seat::Event::Capabilities {
            capabilities: WEnum::Value(capacites),
        } = evenement
        {
            let present = capacites.contains(wl_seat::Capability::Pointer);
            match (&fil.pointeur, present) {
                (None, true) => fil.pointeur = Some(siege.get_pointer(file, ())),
                (Some(_), false) => {
                    if let Some(pointeur) = fil.pointeur.take()
                        && pointeur.version() >= 3
                    {
                        pointeur.release();
                    }
                }
                _ => {}
            }
        }
    }
}

impl Dispatch<wl_pointer::WlPointer, ()> for Fil {
    fn event(
        _: &mut Self,
        _: &wl_pointer::WlPointer,
        evenement: wl_pointer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let mut p = verrou(partage());
        match evenement {
            wl_pointer::Event::Enter { surface, .. } => p.surface = Some(surface),
            wl_pointer::Event::Leave { .. } => p.surface = None,
            wl_pointer::Event::Button {
                serial,
                button: GAUCHE,
                state,
                ..
            } => {
                p.appui = match state {
                    WEnum::Value(wl_pointer::ButtonState::Pressed) => {
                        p.surface.clone().map(|s| (s, serial))
                    }
                    _ => None,
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<wl_data_source::WlDataSource, ()> for Fil {
    fn event(
        _: &mut Self,
        source: &wl_data_source::WlDataSource,
        evenement: wl_data_source::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let depose = match evenement {
            wl_data_source::Event::Send { fd, .. } => {
                let liste = verrou(partage())
                    .depart
                    .as_ref()
                    .filter(|d| d.source == *source)
                    .map(|d| d.liste.clone());
                if let Some(liste) = liste {
                    // Une destination qui ferme sans lire n'est pas une erreur d'ici.
                    let _ = std::fs::File::from(fd).write_all(&liste);
                }
                return;
            }
            wl_data_source::Event::DndFinished => true,
            wl_data_source::Event::Cancelled => false,
            _ => return,
        };
        let mut p = verrou(partage());
        if let Some(depart) = p.depart.take_if(|d| d.source == *source) {
            if depose && let Some(deposee) = &depart.deposee {
                deposee.store(true, Ordering::Release);
            }
            depart.icone.destroy();
            if let Some(reveil) = &p.reveil {
                reveil.request_repaint_of(egui::ViewportId::ROOT);
            }
        }
        source.destroy();
    }
}

impl Dispatch<wl_data_offer::WlDataOffer, Formats> for Fil {
    fn event(
        _: &mut Self,
        _: &wl_data_offer::WlDataOffer,
        evenement: wl_data_offer::Event,
        formats: &Formats,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_data_offer::Event::Offer { mime_type } = evenement {
            verrou(formats).push(mime_type);
        }
    }
}

impl Dispatch<wl_data_device::WlDataDevice, ()> for Fil {
    fn event(
        fil: &mut Self,
        _: &wl_data_device::WlDataDevice,
        evenement: wl_data_device::Event,
        _: &(),
        connexion: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match evenement {
            wl_data_device::Event::Enter {
                serial, x, y, id, ..
            } => {
                let Some(offre) = id else { return };
                let porte_des_fichiers = offre
                    .data::<Formats>()
                    .is_some_and(|f| verrou(f).iter().any(|f| f == FICHIERS));
                let titre = porte_des_fichiers
                    .then(hyprland::la_notre_sous_le_pointeur)
                    .flatten()
                    .filter(|titre| verrou(partage()).fenetres.contains_key(titre));
                let Some(titre) = titre else {
                    offre.accept(serial, None);
                    fil.offre = Some(offre);
                    return;
                };
                offre.accept(serial, Some(FICHIERS.into()));
                if offre.version() >= 3 {
                    offre.set_actions(DndAction::Copy, DndAction::Copy);
                }
                fil.offre = Some(offre);
                let mut p = verrou(partage());
                p.arrivee.survolee = Some(titre.clone());
                p.arrivee.place = Some((titre.clone(), [x, y]));
                reveiller(&p, &titre);
            }
            wl_data_device::Event::Motion { x, y, .. } => {
                let mut p = verrou(partage());
                if let Some(titre) = p.arrivee.survolee.clone() {
                    p.arrivee.place = Some((titre.clone(), [x, y]));
                    reveiller(&p, &titre);
                }
            }
            wl_data_device::Event::Leave => {
                if let Some(offre) = fil.offre.take() {
                    offre.destroy();
                }
                let mut p = verrou(partage());
                if let Some(titre) = p.arrivee.survolee.take() {
                    reveiller(&p, &titre);
                }
            }
            wl_data_device::Event::Drop => {
                let titre = verrou(partage()).arrivee.survolee.take();
                match (fil.offre.take(), titre) {
                    (Some(offre), Some(titre)) => recevoir(connexion, offre, titre),
                    // Lâché là où rien ne le prend.
                    (Some(offre), None) => offre.destroy(),
                    (None, _) => {}
                }
            }
            // Le presse-papiers passe par `wlr-data-control` : celui-ci ne nous sert pas.
            wl_data_device::Event::Selection { id: Some(offre) } => offre.destroy(),
            _ => {}
        }
    }

    event_created_child!(Fil, wl_data_device::WlDataDevice, [
        wl_data_device::EVT_DATA_OFFER_OPCODE => (wl_data_offer::WlDataOffer, Formats::default()),
    ]);
}

/// Lit ce qui vient d'être lâché, dans un fil à part : une vignette glissée sur notre propre
/// éditeur nous fait à la fois écrire et lire, et le fil des événements s'attendrait lui-même.
fn recevoir(connexion: &Connection, offre: wl_data_offer::WlDataOffer, titre: String) {
    let Ok((mut lecture, ecriture)) = std::io::pipe() else {
        offre.destroy();
        return;
    };
    offre.receive(FICHIERS.into(), ecriture.as_fd());
    let _ = connexion.flush();
    drop(ecriture);
    let connexion = connexion.clone();
    let _ = std::thread::Builder::new()
        .name("depot".into())
        .spawn(move || {
            let mut liste = Vec::new();
            let lue = lecture.read_to_end(&mut liste).is_ok();
            if lue && offre.version() >= 3 {
                offre.finish();
            }
            offre.destroy();
            let _ = connexion.flush();
            let mut p = verrou(partage());
            p.arrivee.deposes.extend(
                fichiers(&liste)
                    .into_iter()
                    .map(|fichier| (titre.clone(), fichier)),
            );
            reveiller(&p, &titre);
        });
}

// --- L'interface ------------------------------------------------------------------------------------

/// Ouvre notre file d'événements sur la connexion de winit. À faire avant la première fenêtre.
/// Hors de Wayland, ne fait rien : le glisser dira qu'il lui en faut une.
pub fn installer(ecran: &impl raw_window_handle::HasDisplayHandle) {
    use raw_window_handle::RawDisplayHandle;
    let Ok(RawDisplayHandle::Wayland(wayland)) = ecran.display_handle().map(|h| h.as_raw()) else {
        return;
    };
    // SAFETY : la connexion est celle de la boucle d'événements, que `main` garde jusqu'à la
    // fin du processus.
    let dorsale = unsafe {
        wayland_backend::client::Backend::from_foreign_display(wayland.display.as_ptr().cast())
    };
    let connexion = Connection::from_backend(dorsale);
    let Ok((globaux, mut evenements)) = registry_queue_init::<Fil>(&connexion) else {
        return;
    };
    let file = evenements.handle();
    let (Ok(siege), Ok(gestionnaire), Ok(compositeur), Ok(memoire)) = (
        globaux.bind::<wl_seat::WlSeat, _, _>(&file, 1..=5, ()),
        globaux.bind::<WlDataDeviceManager, _, _>(&file, 1..=3, ()),
        globaux.bind::<wl_compositor::WlCompositor, _, _>(&file, 1..=4, ()),
        globaux.bind::<wl_shm::WlShm, _, _>(&file, 1..=1, ()),
    ) else {
        return;
    };
    let appareil = gestionnaire.get_data_device(&siege, &file, ());
    let mut fil = Fil::default();
    // Le compositeur a reçu notre demande avant celle d'egui.
    if evenements.roundtrip(&mut fil).is_err() {
        return;
    }
    let pose = OUTILS.set(Outils {
        connexion,
        file,
        gestionnaire,
        appareil,
        compositeur,
        memoire,
    });
    if pose.is_ok() {
        let _ = std::thread::Builder::new()
            .name("glisser".into())
            .spawn(move || while evenements.blocking_dispatch(&mut fil).is_ok() {});
    }
}

/// Lance le glisser de `fichier` depuis la fenêtre où le bouton est tenu. `apercu`, un PNG, suit
/// le pointeur. `deposee` passe à vrai quand une destination a pris le fichier.
pub fn lancer(
    fichier: PathBuf,
    apercu: &[u8],
    deposee: Option<Arc<AtomicBool>>,
) -> Result<(), String> {
    let outils = OUTILS.get().ok_or(tr().systeme.glisser_sans_wayland)?;
    let mut p = verrou(partage());
    let (surface, serie) = p
        .appui
        .clone()
        .ok_or_else(|| tr().systeme.glisser_sans_bouton.to_owned())?;
    let file = &outils.file;
    let source = outils.gestionnaire.create_data_source(file, ());
    source.offer(FICHIERS.into());
    if source.version() >= 3 {
        source.set_actions(DndAction::Copy);
    }
    let icone = outils.compositeur.create_surface(file, ());
    outils
        .appareil
        .start_drag(Some(&source), &surface, Some(&icone), serie);
    if let Some((tampon, largeur, hauteur)) = ccraft_coeur::decoder_png(apercu)
        .ok()
        .and_then(|image| tampon_de(outils, &reduire(&image.image, COTE_DE_L_APERCU)))
    {
        icone.attach(Some(&tampon), 0, 0);
        icone.damage(0, 0, largeur, hauteur);
    }
    icone.commit();
    p.depart = Some(Depart {
        source,
        icone,
        liste: format!("{}\r\n", adresse(&fichier)).into_bytes(),
        deposee,
    });
    // Le compositeur garde le bouton jusqu'au dépôt : le relâché ne nous parviendra pas.
    p.appui = None;
    outils.connexion.flush().map_err(|e| e.to_string())
}

/// Les pixels de `image` comme Wayland les lit : BGRA, la couleur multipliée par l'alpha.
fn pixels(image: &ImageRvba) -> Vec<u8> {
    image
        .octets()
        .chunks_exact(4)
        .flat_map(|p| {
            let a = u16::from(p[3]);
            let x = |c: u8| ((u16::from(c) * a + 127) / 255) as u8;
            [x(p[2]), x(p[1]), x(p[0]), p[3]]
        })
        .collect()
}

fn tampon_de(outils: &Outils, image: &ImageRvba) -> Option<(wl_buffer::WlBuffer, i32, i32)> {
    use std::os::fd::FromRawFd;
    let octets = pixels(image);
    let (largeur, hauteur) = (image.largeur() as i32, image.hauteur() as i32);
    // SAFETY : un fichier en mémoire neuf, dont le descripteur n'appartient qu'à ce `File`.
    let mut memoire = unsafe {
        let fd = libc::memfd_create(c"capture-craft".as_ptr(), libc::MFD_CLOEXEC);
        if fd < 0 {
            return None;
        }
        std::fs::File::from_raw_fd(fd)
    };
    memoire.write_all(&octets).ok()?;
    let reserve =
        outils
            .memoire
            .create_pool(memoire.as_fd(), octets.len() as i32, &outils.file, ());
    let tampon = reserve.create_buffer(
        0,
        largeur,
        hauteur,
        largeur * 4,
        wl_shm::Format::Argb8888,
        &outils.file,
        (),
    );
    reserve.destroy();
    Some((tampon, largeur, hauteur))
}

/// Un fichier lâché, comme egui les lit.
#[derive(Debug)]
struct Depose(PathBuf);

impl egui::DroppedFile for Depose {
    fn path(&self) -> &std::path::Path {
        &self.0
    }

    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

/// Donne à egui ce que winit lui tait : le fichier qui glisse au-dessus de cette fenêtre, et
/// ceux qu'on vient d'y lâcher. À appeler au début de chaque passe de chaque fenêtre.
pub fn completer_l_entree(ctx: &egui::Context, entree: &mut egui::RawInput) {
    if OUTILS.get().is_none() {
        return;
    }
    let Some(titre) = entree.viewport().title.clone() else {
        return;
    };
    let mut p = verrou(partage());
    if p.reveil.is_none() {
        p.reveil = Some(ctx.clone());
    }
    p.fenetres.insert(titre.clone(), entree.viewport_id);
    if p.arrivee.survolee.as_ref() == Some(&titre) {
        entree.hovered_files = vec![egui::HoveredFile::default()];
    }
    for (_, fichier) in p.arrivee.deposes.extract_if(.., |(t, _)| *t == titre) {
        entree.dropped_files.push(Arc::new(Depose(fichier)));
    }
}

/// Où ce qui glisse est, ou vient d'être lâché, dans la fenêtre de `ctx`, en points d'egui.
pub fn place(ctx: &egui::Context) -> Option<egui::Pos2> {
    let p = verrou(partage());
    let (titre, [x, y]) = p.arrivee.place.as_ref()?;
    (p.fenetres.get(titre) == Some(&ctx.viewport_id())).then(|| {
        let zoom = ctx.zoom_factor();
        egui::pos2(*x as f32 / zoom, *y as f32 / zoom)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Wayland lit du BGRA prémultiplié : sans la multiplication, une ombre transparente
    /// suivrait le pointeur en halo clair.
    #[test]
    fn l_apercu_est_premultiplie() {
        let image = ImageRvba::new(2, 1, vec![200, 100, 50, 255, 200, 100, 50, 0]).unwrap();
        assert_eq!(pixels(&image), [50, 100, 200, 255, 0, 0, 0, 0]);
    }

    #[test]
    fn sans_session_wayland_le_glisser_le_dit() {
        assert_eq!(
            lancer("/a.png".into(), &[], None),
            Err(tr().systeme.glisser_sans_wayland.to_owned())
        );
    }
}
