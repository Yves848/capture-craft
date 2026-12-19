//! Une souris et un clavier virtuels pour le banc Linux (`scripts/banc-linux/`) : des gestes
//! lus sur l'entrée, joués dans le compositeur que désigne `WAYLAND_DISPLAY`.
//!
//! Une ligne par geste, et une ligne `ok` rendue quand le compositeur l'a reçu :
//! - `va DX DY` : déplace le pointeur, en points ;
//! - `gauche 1`, `gauche 0`, `droit 1`, `droit 0` : enfonce ou relâche un bouton ;
//! - `molette N` : défile de N crans, vers le bas si N est positif ;
//! - `touche CODE 1`, `touche CODE 0` : enfonce ou relâche une touche, par son code evdev, celui
//!   de sa place ; `modificateurs N`, le masque xkb tenu.
//!
//! Le clavier prend la disposition du fichier donné en argument, que rend
//! `xkbcli compile-keymap --layout be`.
//!
//! `cargo run -p ccraft-app --example gestes_de_banc -- CLAVIER.xkb`

#[cfg(target_os = "linux")]
fn main() {
    linux::main();
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("Le banc n'existe que sous Wayland.");
}

#[cfg(target_os = "linux")]
mod linux {
    use std::io::{BufRead, Seek, Write};
    use std::os::fd::AsFd;
    use std::time::Instant;

    use wayland_client::globals::{GlobalListContents, registry_queue_init};
    use wayland_client::protocol::{wl_keyboard, wl_pointer, wl_registry, wl_seat};
    use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop};
    use wayland_protocols_misc::zwp_virtual_keyboard_v1::client::{
        zwp_virtual_keyboard_manager_v1::ZwpVirtualKeyboardManagerV1,
        zwp_virtual_keyboard_v1::ZwpVirtualKeyboardV1,
    };
    use wayland_protocols_wlr::virtual_pointer::v1::client::{
        zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1,
        zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1,
    };

    /// Les codes des boutons de `linux/input-event-codes.h`.
    const GAUCHE: u32 = 0x110;
    const DROIT: u32 = 0x111;

    struct Banc;

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Banc {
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
    delegate_noop!(Banc: ignore wl_seat::WlSeat);
    delegate_noop!(Banc: ZwlrVirtualPointerManagerV1);
    delegate_noop!(Banc: ZwlrVirtualPointerV1);
    delegate_noop!(Banc: ZwpVirtualKeyboardManagerV1);
    delegate_noop!(Banc: ZwpVirtualKeyboardV1);

    pub fn main() {
        let connexion = Connection::connect_to_env().expect("pas de compositeur Wayland");
        let (globaux, mut file) = registry_queue_init::<Banc>(&connexion).expect("registre");
        let poignee = file.handle();
        let siege: wl_seat::WlSeat = globaux.bind(&poignee, 1..=1, ()).expect("pas de siège");
        let fabrique: ZwlrVirtualPointerManagerV1 = globaux
            .bind(&poignee, 1..=2, ())
            .expect("le compositeur n'a pas zwlr_virtual_pointer_manager_v1");
        let souris = fabrique.create_virtual_pointer(Some(&siege), &poignee, ());
        let claviers: ZwpVirtualKeyboardManagerV1 = globaux
            .bind(&poignee, 1..=1, ())
            .expect("le compositeur n'a pas zwp_virtual_keyboard_manager_v1");
        let clavier = claviers.create_virtual_keyboard(&siege, &poignee, ());
        let disposition = std::env::args()
            .nth(1)
            .expect("le fichier de la disposition");
        let mut texte = std::fs::read(&disposition).expect("disposition illisible");
        texte.push(0);
        let chemin =
            std::env::temp_dir().join(format!("capture-craft-clavier-{}", std::process::id()));
        let mut partage = std::fs::File::options()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&chemin)
            .expect("fichier de la disposition");
        std::fs::remove_file(&chemin).expect("fichier de la disposition");
        partage
            .write_all(&texte)
            .expect("fichier de la disposition");
        partage.rewind().expect("fichier de la disposition");
        clavier.keymap(
            wl_keyboard::KeymapFormat::XkbV1 as u32,
            partage.as_fd(),
            texte.len() as u32,
        );
        file.roundtrip(&mut Banc).expect("aller-retour");
        let debut = Instant::now();
        for ligne in std::io::stdin().lock().lines() {
            let ligne = ligne.expect("entrée");
            let mots: Vec<&str> = ligne.split_whitespace().collect();
            let nombre = |i: usize| -> f64 { mots[i].parse().expect("un nombre") };
            let quand = debut.elapsed().as_millis() as u32;
            match mots.first() {
                Some(&"va") => souris.motion(quand, nombre(1), nombre(2)),
                Some(&bouton @ ("gauche" | "droit")) => souris.button(
                    quand,
                    if bouton == "gauche" { GAUCHE } else { DROIT },
                    if nombre(1) > 0.0 {
                        wl_pointer::ButtonState::Pressed
                    } else {
                        wl_pointer::ButtonState::Released
                    },
                ),
                Some(&"molette") => {
                    souris.axis_source(wl_pointer::AxisSource::Wheel);
                    souris.axis_discrete(
                        quand,
                        wl_pointer::Axis::VerticalScroll,
                        15.0 * nombre(1),
                        nombre(1) as i32,
                    );
                }
                Some(&"touche") => clavier.key(quand, nombre(1) as u32, nombre(2) as u32),
                Some(&"modificateurs") => clavier.modifiers(nombre(1) as u32, 0, 0, 0),
                _ => panic!("geste inconnu : {ligne}"),
            }
            souris.frame();
            file.roundtrip(&mut Banc).expect("aller-retour");
            println!("ok");
        }
    }
}
