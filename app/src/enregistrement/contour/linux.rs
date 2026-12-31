//! Sous Wayland, quatre surfaces d'ancrage (`wlr-layer-shell`) : elles se posent au point près,
//! passent devant une fenêtre en plein écran, et laissent traverser la souris.

use super::{ROUGE, bandes};
use crate::capture::Ecran;
use std::fs::File;
use std::io::Write;
use std::os::fd::{AsFd, FromRawFd};
use wayland_client::protocol::{
    wl_buffer, wl_compositor, wl_output, wl_region, wl_registry, wl_shm, wl_shm_pool, wl_surface,
};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, delegate_noop};
use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::{Layer, ZwlrLayerShellV1},
    zwlr_layer_surface_v1::{self, Anchor, KeyboardInteractivity, ZwlrLayerSurfaceV1},
};

#[derive(Default)]
struct Etat {
    compositeur: Option<wl_compositor::WlCompositor>,
    memoire: Option<wl_shm::WlShm>,
    ancrage: Option<ZwlrLayerShellV1>,
    sorties: Vec<(wl_output::WlOutput, Option<String>)>,
}

impl Dispatch<wl_registry::WlRegistry, ()> for Etat {
    fn event(
        etat: &mut Self,
        registre: &wl_registry::WlRegistry,
        evenement: wl_registry::Event,
        (): &(),
        _: &Connection,
        file: &QueueHandle<Self>,
    ) {
        let wl_registry::Event::Global {
            name,
            interface,
            version,
        } = evenement
        else {
            return;
        };
        match interface.as_str() {
            "wl_compositor" => etat.compositeur = Some(registre.bind(name, 1, file, ())),
            "wl_shm" => etat.memoire = Some(registre.bind(name, 1, file, ())),
            "zwlr_layer_shell_v1" => etat.ancrage = Some(registre.bind(name, 1, file, ())),
            "wl_output" if version >= 4 => {
                let sortie = registre.bind(name, 4, file, etat.sorties.len());
                etat.sorties.push((sortie, None));
            }
            _ => {}
        }
    }
}

impl Dispatch<wl_output::WlOutput, usize> for Etat {
    fn event(
        etat: &mut Self,
        _: &wl_output::WlOutput,
        evenement: wl_output::Event,
        rang: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_output::Event::Name { name } = evenement {
            etat.sorties[*rang].1 = Some(name);
        }
    }
}

/// Une surface ne montre son image qu'une fois sa place reçue, et acceptée.
impl Dispatch<ZwlrLayerSurfaceV1, (wl_surface::WlSurface, wl_buffer::WlBuffer)> for Etat {
    fn event(
        _: &mut Self,
        ancree: &ZwlrLayerSurfaceV1,
        evenement: zwlr_layer_surface_v1::Event,
        (surface, image): &(wl_surface::WlSurface, wl_buffer::WlBuffer),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zwlr_layer_surface_v1::Event::Configure { serial, .. } = evenement {
            ancree.ack_configure(serial);
            surface.attach(Some(image), 0, 0);
            surface.damage(0, 0, i32::MAX, i32::MAX);
            surface.commit();
        }
    }
}

delegate_noop!(Etat: wl_compositor::WlCompositor);
delegate_noop!(Etat: wl_region::WlRegion);
delegate_noop!(Etat: ZwlrLayerShellV1);
delegate_noop!(Etat: ignore wl_shm::WlShm);
delegate_noop!(Etat: ignore wl_shm_pool::WlShmPool);
delegate_noop!(Etat: ignore wl_buffer::WlBuffer);
delegate_noop!(Etat: ignore wl_surface::WlSurface);

/// Posé tant qu'il vit : sa connexion emporte ses surfaces.
pub struct Contour {
    file: EventQueue<Etat>,
    etat: Etat,
}

impl Contour {
    pub fn poser(ecran: &Ecran, zone: [f64; 4]) -> Result<Contour, String> {
        let texte = |e: &dyn std::fmt::Display| e.to_string();
        let cadre = ecran.cadre.ok_or("contour:cadre")?;
        let lien = Connection::connect_to_env().map_err(|e| texte(&e))?;
        let file = lien.new_event_queue();
        lien.display().get_registry(&file.handle(), ());
        let mut contour = Contour {
            file,
            etat: Etat::default(),
        };
        contour.suivre(2)?;
        let poignee = contour.file.handle();
        let etat = &contour.etat;
        let (Some(compositeur), Some(memoire), Some(ancrage)) =
            (&etat.compositeur, &etat.memoire, &etat.ancrage)
        else {
            return Err("contour:wlr-layer-shell".into());
        };
        let sortie = etat
            .sorties
            .iter()
            .find(|(_, nom)| nom.as_deref() == Some(&ecran.nom))
            .map(|(s, _)| s)
            .ok_or("contour:wl_output")?;
        for bande in bandes(zone, cadre, 1.0) {
            let [x, y] = [bande[0] - cadre[0], bande[1] - cadre[1]].map(|v| v as i32);
            let [l, h] = [bande[2], bande[3]].map(|v| v as i32);
            let image = unie(memoire, [l, h], &poignee).map_err(|e| texte(&e))?;
            let surface = compositeur.create_surface(&poignee, ());
            // Sans zone d'entrée, la souris passe au travers.
            let entree = compositeur.create_region(&poignee, ());
            surface.set_input_region(Some(&entree));
            entree.destroy();
            let ancree = ancrage.get_layer_surface(
                &surface,
                Some(sortie),
                Layer::Overlay,
                "capture-craft-contour".into(),
                &poignee,
                (surface.clone(), image),
            );
            ancree.set_size(l as u32, h as u32);
            ancree.set_anchor(Anchor::Top | Anchor::Left);
            ancree.set_margin(y, 0, 0, x);
            // Par-dessus ce que la barre réserve, sans rien réserver.
            ancree.set_exclusive_zone(-1);
            ancree.set_keyboard_interactivity(KeyboardInteractivity::None);
            surface.commit();
        }
        contour.suivre(2)?;
        Ok(contour)
    }

    fn suivre(&mut self, tours: u32) -> Result<(), String> {
        for _ in 0..tours {
            self.file
                .roundtrip(&mut self.etat)
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

/// Une image rouge de cette taille.
fn unie(
    memoire: &wl_shm::WlShm,
    [l, h]: [i32; 2],
    file: &QueueHandle<Etat>,
) -> std::io::Result<wl_buffer::WlBuffer> {
    // SAFETY: le nom finit par un zéro, et le descripteur rendu n'a pas d'autre maître.
    let mut fichier = unsafe {
        let fd = libc::memfd_create(c"contour".as_ptr(), libc::MFD_CLOEXEC);
        if fd < 0 {
            return Err(std::io::Error::last_os_error());
        }
        File::from_raw_fd(fd)
    };
    let [r, v, b] = ROUGE;
    fichier.write_all(&[b, v, r, 255].repeat((l * h) as usize))?;
    let reserve = memoire.create_pool(fichier.as_fd(), l * h * 4, file, ());
    let image = reserve.create_buffer(0, l, h, l * 4, wl_shm::Format::Argb8888, file, ());
    reserve.destroy();
    Ok(image)
}
