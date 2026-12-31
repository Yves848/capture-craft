//! Les images de l'écran sous Hyprland, par `wlr-screencopy`.
//!
//! Hyprland rend une région donnée en points ; une région en pixels n'y tombe pas toujours juste.
//! On demande alors un peu plus large, aux points qui tombent sur des pixels entiers, et on
//! découpe. Un écran tourné, lui, se prend en entier : son image arrive dans le sens du panneau.

use super::super::depot::Depot;
use super::super::images::{Ordre, Trame};
use super::{Cible, Fil};
use crate::langue::tr;
use crate::linux::hyprland::Moniteur;
use ccraft_coeur::RectPx;
use std::fs::File;
use std::os::fd::{AsFd, AsRawFd, FromRawFd};
use std::os::unix::fs::FileExt;
use std::time::{Duration, Instant};
use wayland_client::protocol::{wl_buffer, wl_output, wl_registry, wl_shm, wl_shm_pool};
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle, WEnum, delegate_noop};
use wayland_protocols_wlr::screencopy::v1::client::{
    zwlr_screencopy_frame_v1::{self, ZwlrScreencopyFrameV1},
    zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1,
};

/// Le temps laissé à Hyprland pour se présenter, puis pour dire la forme d'une image.
const DELAI: Duration = Duration::from_secs(3);

#[derive(Default)]
struct Etat {
    memoire: Option<wl_shm::WlShm>,
    copieur: Option<ZwlrScreencopyManagerV1>,
    sorties: Vec<(wl_output::WlOutput, Option<String>)>,
    forme: Option<Forme>,
    formes_dites: bool,
    a_l_envers: bool,
    /// Hyprland redresse lui-même l'image d'un écran tourné.
    image_droite: bool,
    issue: Option<Result<(), ()>>,
}

/// Ce que Hyprland dit de l'image à venir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Forme {
    format: wl_shm::Format,
    taille: [u32; 2],
    ligne: u32,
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
            "wl_shm" => etat.memoire = Some(registre.bind(name, 1, file, ())),
            "zwlr_screencopy_manager_v1" => {
                etat.copieur = Some(registre.bind(name, version.min(3), file, ()));
            }
            "ext_image_copy_capture_manager_v1" => etat.image_droite = true,
            // Le nom d'une sortie vient avec la version 4.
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

impl Dispatch<ZwlrScreencopyFrameV1, ()> for Etat {
    fn event(
        etat: &mut Self,
        _: &ZwlrScreencopyFrameV1,
        evenement: zwlr_screencopy_frame_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwlr_screencopy_frame_v1::{Event, Flags};
        match evenement {
            Event::Buffer {
                format: WEnum::Value(format),
                width,
                height,
                stride,
            } => {
                etat.forme = Some(Forme {
                    format,
                    taille: [width, height],
                    ligne: stride,
                });
            }
            Event::BufferDone => etat.formes_dites = true,
            Event::Flags {
                flags: WEnum::Value(drapeaux),
            } => etat.a_l_envers = drapeaux.contains(Flags::YInvert),
            Event::Ready { .. } => etat.issue = Some(Ok(())),
            Event::Failed => etat.issue = Some(Err(())),
            _ => {}
        }
    }
}

delegate_noop!(Etat: ignore wl_shm::WlShm);
delegate_noop!(Etat: ignore wl_shm_pool::WlShmPool);
delegate_noop!(Etat: ignore wl_buffer::WlBuffer);
delegate_noop!(Etat: ignore ZwlrScreencopyManagerV1);

/// Une mémoire partagée avec Hyprland, à la forme de l'image.
struct Tampon {
    forme: Forme,
    fichier: File,
    tampon: wl_buffer::WlBuffer,
}

impl Drop for Tampon {
    fn drop(&mut self) {
        self.tampon.destroy();
    }
}

impl Tampon {
    fn nouveau(
        forme: Forme,
        memoire: &wl_shm::WlShm,
        file: &QueueHandle<Etat>,
    ) -> Result<Tampon, String> {
        let taille = u64::from(forme.ligne) * u64::from(forme.taille[1]);
        // SAFETY: le nom finit par un zéro, et le descripteur rendu n'a pas d'autre maître.
        let fichier = unsafe {
            let fd = libc::memfd_create(c"enregistrement".as_ptr(), libc::MFD_CLOEXEC);
            if fd < 0 {
                return Err(std::io::Error::last_os_error().to_string());
            }
            File::from_raw_fd(fd)
        };
        fichier.set_len(taille).map_err(|e| e.to_string())?;
        let octets = i32::try_from(taille).map_err(|e| e.to_string())?;
        let reserve = memoire.create_pool(fichier.as_fd(), octets, file, ());
        let [l, h] = forme.taille.map(|c| c as i32);
        let tampon = reserve.create_buffer(0, l, h, forme.ligne as i32, forme.format, file, ());
        reserve.destroy();
        Ok(Tampon {
            forme,
            fichier,
            tampon,
        })
    }
}

struct Prise {
    file: EventQueue<Etat>,
    etat: Etat,
    sortie: wl_output::WlOutput,
    tampon: Option<Tampon>,
    region: Region,
}

/// Ce qu'on demande à Hyprland pour avoir une zone.
#[derive(Debug, PartialEq)]
struct Region {
    /// En points de l'écran ; `None` : tout l'écran.
    points: Option<[i32; 4]>,
    /// Ce que mesurera l'image rendue, en pixels, et ce qu'on y découpe.
    rendue: [u32; 2],
    decoupe: RectPx,
}

/// La plus petite région en points qui couvre `zone` au pixel près, s'il y en a une. Hyprland
/// tient ses échelles en cent-vingtièmes.
fn region_en_points(zone: RectPx, image: [u32; 2], echelle: f64) -> Option<Region> {
    let par_120 = (echelle * 120.0).round() as u64;
    // Tous les `pas` points tombe un pixel entier : `pas × par_120` est un multiple de 120.
    let pas = (1..=120u64).find(|p| (p * par_120).is_multiple_of(120))?;
    let bloc = pas * par_120 / 120;
    let bornes = |debut: u32, taille: u32, max: u32| {
        let (debut, fin) = (u64::from(debut), u64::from(debut + taille));
        let (a, b) = (debut / bloc, fin.div_ceil(bloc));
        (b * bloc <= u64::from(max)).then_some((a, b))
    };
    let (x0, x1) = bornes(zone.x, zone.largeur, image[0])?;
    let (y0, y1) = bornes(zone.y, zone.hauteur, image[1])?;
    Some(Region {
        points: Some([x0, y0, x1 - x0, y1 - y0].map(|v| (v * pas) as i32)),
        rendue: [x1 - x0, y1 - y0].map(|v| (v * bloc) as u32),
        decoupe: RectPx {
            x: zone.x - (x0 * bloc) as u32,
            y: zone.y - (y0 * bloc) as u32,
            ..zone
        },
    })
}

/// L'écran de `cible`, tel que Hyprland le tient maintenant.
pub fn moniteur(cible: &Cible) -> Result<Moniteur, String> {
    crate::linux::hyprland::moniteurs()?
        .into_iter()
        .find(|m| m.nom == cible.ecran.nom)
        .ok_or_else(|| tr().enregistrement.ecran_change.into())
}

pub fn ouvrir(
    moniteur: &Moniteur,
    cible: &Cible,
    cadence: u32,
    depot: &Depot,
) -> Result<Fil, String> {
    let t = &tr().enregistrement;
    let lien = Connection::connect_to_env().map_err(|e| e.to_string())?;
    let mut file = lien.new_event_queue();
    let mut etat = Etat::default();
    lien.display().get_registry(&file.handle(), ());
    for _ in 0..2 {
        file.roundtrip(&mut etat).map_err(|e| e.to_string())?;
    }
    if etat.copieur.is_none() || etat.memoire.is_none() {
        return Err(t.sans_copie_d_ecran.into());
    }
    let sortie = etat
        .sorties
        .iter()
        .find(|(_, nom)| nom.as_deref() == Some(&moniteur.nom))
        .map(|(s, _)| s.clone())
        .ok_or(t.ecran_change)?;
    // Avant la 0.54, Hyprland rend l'image d'un écran tourné telle que le panneau la montre, et
    // rien ne le dit. Sa refonte a apporté ce protocole-là, et une image déjà droite.
    if moniteur.transformation != 0 && !etat.image_droite {
        return Err(t.ecran_tourne.into());
    }
    let region = region_en_points(cible.zone, cible.image, moniteur.echelle).unwrap_or(Region {
        points: None,
        rendue: cible.image,
        decoupe: cible.zone,
    });
    let mut prise = Prise {
        file,
        etat,
        sortie,
        tampon: None,
        region,
    };
    // La première image dit tout de suite si l'écran se laisse prendre.
    let premiere = prise.prendre(&|| false, DELAI)?.ok_or(t.aucune_image)?;
    depot.image(premiere.clone(), Instant::now());
    let depot = depot.clone();
    let pas = Duration::from_secs(1) / cadence.max(1);
    Fil::lancer("ecran", move |arret| {
        let mut derniere = premiere;
        let mut prochaine = Instant::now() + pas;
        while !arret() {
            std::thread::sleep(prochaine.saturating_duration_since(Instant::now()));
            prochaine = (prochaine + pas).max(Instant::now());
            // Un écran éteint ne rend rien : on attend qu'il se rallume.
            match prise.prendre(arret, Duration::MAX) {
                Ok(Some(image)) if image != derniere => {
                    depot.image(image.clone(), Instant::now());
                    derniere = image;
                }
                Ok(_) => {}
                Err(e) => return depot.panne(e),
            }
        }
    })
}

impl Prise {
    /// Une image de la région ; `None` si on renonce avant qu'elle vienne.
    fn prendre(
        &mut self,
        arret: &dyn Fn() -> bool,
        delai: Duration,
    ) -> Result<Option<Trame>, String> {
        let t = &tr().enregistrement;
        let poignee = self.file.handle();
        let (Some(copieur), Some(memoire)) = (&self.etat.copieur, self.etat.memoire.clone()) else {
            return Err(t.sans_copie_d_ecran.into());
        };
        // Le pointeur fait partie de ce qu'on montre.
        let image = match self.region.points {
            Some([x, y, l, h]) => {
                copieur.capture_output_region(1, &self.sortie, x, y, l, h, &poignee, ())
            }
            None => copieur.capture_output(1, &self.sortie, &poignee, ()),
        };
        self.etat.forme = None;
        self.etat.formes_dites = false;
        self.etat.issue = None;
        let version_3 = wayland_client::Proxy::version(&image) >= 3;
        let limite = Instant::now().checked_add(delai);
        let mut resultat = Ok(None);
        if attendre(&mut self.file, &mut self.etat, arret, limite, |e| {
            e.issue.is_some() || e.formes_dites || (!version_3 && e.forme.is_some())
        })? && self.etat.issue.is_none()
        {
            let forme = self.etat.forme.ok_or(t.format_inconnu)?;
            if self.tampon.as_ref().is_none_or(|t| t.forme != forme) {
                self.tampon = Some(Tampon::nouveau(forme, &memoire, &poignee)?);
            }
            if let Some(tampon) = &self.tampon {
                image.copy(&tampon.tampon);
                if attendre(&mut self.file, &mut self.etat, arret, limite, |e| {
                    e.issue.is_some()
                })? {
                    resultat = match self.etat.issue {
                        Some(Ok(())) => self.lire(tampon).map(Some),
                        _ => Err(t.ecran_change.into()),
                    };
                }
            }
        } else if self.etat.issue.is_some() {
            resultat = Err(t.ecran_change.into());
        }
        image.destroy();
        resultat
    }

    fn lire(&self, tampon: &Tampon) -> Result<Trame, String> {
        let t = &tr().enregistrement;
        let Forme {
            format,
            taille: [l, h],
            ligne,
        } = tampon.forme;
        let pixel = Pixel::de(format).ok_or(t.format_inconnu)?;
        let zone = self.region.decoupe;
        let echec = |e: std::io::Error| e.to_string();
        if self.region.rendue != [l, h] {
            return Err(t.ecran_change.into());
        }
        let large = zone.largeur as usize * 4;
        let mut octets = vec![0; large * zone.hauteur as usize];
        for (y, rang) in (zone.y..).zip(octets.chunks_mut(large)) {
            let y = if self.etat.a_l_envers { h - 1 - y } else { y };
            let debut = u64::from(ligne) * u64::from(y) + u64::from(zone.x) * 4;
            tampon.fichier.read_exact_at(rang, debut).map_err(echec)?;
        }
        pixel.trame([zone.largeur, zone.hauteur], octets)
    }
}

/// La place des couleurs dans un pixel de quatre octets.
#[derive(Clone, Copy)]
enum Pixel {
    Octets(Ordre),
    /// Dix bits par couleur : celle des écrans à gamme étendue.
    Dix(Ordre),
}

impl Pixel {
    fn de(format: wl_shm::Format) -> Option<Pixel> {
        use wl_shm::Format as F;
        Some(match format {
            F::Argb8888 | F::Xrgb8888 => Pixel::Octets(Ordre::Bvr),
            F::Abgr8888 | F::Xbgr8888 => Pixel::Octets(Ordre::Rvb),
            F::Argb2101010 | F::Xrgb2101010 => Pixel::Dix(Ordre::Bvr),
            F::Abgr2101010 | F::Xbgr2101010 => Pixel::Dix(Ordre::Rvb),
            _ => return None,
        })
    }

    fn trame(self, taille: [u32; 2], mut octets: Vec<u8>) -> Result<Trame, String> {
        let ordre = match self {
            Pixel::Octets(ordre) => ordre,
            Pixel::Dix(ordre) => {
                for p in octets.as_chunks_mut::<4>().0 {
                    let mot = u32::from_le_bytes(*p);
                    *p = [(mot >> 2) as u8, (mot >> 12) as u8, (mot >> 22) as u8, 255];
                }
                ordre
            }
        };
        Trame::nouvelle(taille, ordre, octets).ok_or(tr().enregistrement.format_inconnu.into())
    }
}

/// Lit ce que dit Hyprland jusqu'à ce que `fini` soit vrai. Rend faux si on renonce, ou si la
/// limite passe.
fn attendre(
    file: &mut EventQueue<Etat>,
    etat: &mut Etat,
    arret: &dyn Fn() -> bool,
    limite: Option<Instant>,
    fini: impl Fn(&Etat) -> bool,
) -> Result<bool, String> {
    let texte = |e: &dyn std::fmt::Display| e.to_string();
    loop {
        file.dispatch_pending(etat).map_err(|e| texte(&e))?;
        if fini(etat) {
            return Ok(true);
        }
        if arret() || limite.is_some_and(|l| Instant::now() >= l) {
            return Ok(false);
        }
        file.flush().map_err(|e| texte(&e))?;
        let Some(lecture) = file.prepare_read() else {
            continue;
        };
        let mut attente = libc::pollfd {
            fd: lecture.connection_fd().as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: un seul descripteur, qui vit aussi longtemps que `lecture`.
        let prets = unsafe { libc::poll(&mut attente, 1, 50) };
        if prets > 0 {
            lecture.read().map_err(|e| texte(&e))?;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zone(x: u32, y: u32, largeur: u32, hauteur: u32) -> RectPx {
        RectPx {
            x,
            y,
            largeur,
            hauteur,
        }
    }

    #[test]
    fn une_region_tombe_sur_des_pixels_entiers_ou_se_prend_plus_large() {
        let voulue = |image, echelle| region_en_points(zone(11, 7, 101, 33), image, echelle);
        let region = |points, rendue, decoupe| {
            Some(Region {
                points: Some(points),
                rendue,
                decoupe,
            })
        };
        assert_eq!(
            voulue([1920, 1080], 1.0),
            region([11, 7, 101, 33], [101, 33], zone(0, 0, 101, 33))
        );
        assert_eq!(
            voulue([3840, 2400], 2.0),
            region([5, 3, 51, 17], [102, 34], zone(1, 1, 101, 33))
        );
        // À 1,6, huit pixels font cinq points.
        assert_eq!(
            voulue([3840, 2400], 1.6),
            region([5, 0, 65, 25], [104, 40], zone(3, 7, 101, 33))
        );
        // Trop près du bord pour s'élargir : tout l'écran.
        assert_eq!(
            region_en_points(zone(1, 0, 1918, 5), [1919, 1080], 1.6),
            None
        );
    }

    #[test]
    fn dix_bits_par_couleur_se_ramenent_a_huit() {
        // Rouge plein, vert à moitié, bleu nul, en XRGB2101010.
        let mot: u32 = 1023 << 20 | 512 << 10;
        let t = Pixel::de(wl_shm::Format::Xrgb2101010)
            .unwrap()
            .trame([1, 1], mot.to_le_bytes().to_vec())
            .unwrap();
        assert_eq!(t.en_rvba().octets, [255, 128, 0, 255]);
    }
}
