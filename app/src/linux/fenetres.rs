//! L'identifiant attendu par grim -T appartient au protocole Wayland
//! ext-foreign-toplevel-list. L'adresse IPC de Hyprland n'est pas ce jeton.
use std::collections::HashMap;
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle,
    backend::ObjectId,
    event_created_child,
    globals::{GlobalListContents, registry_queue_init},
    protocol::wl_registry,
};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{
    ext_foreign_toplevel_handle_v1::{self as handle, ExtForeignToplevelHandleV1 as Fenetre},
    ext_foreign_toplevel_list_v1::{self as liste, ExtForeignToplevelListV1 as Catalogue},
};

#[derive(Default)]
struct Propriete {
    application: String,
    titre: String,
    id: String,
    complete: bool,
}

#[derive(Default)]
pub struct Liste(HashMap<ObjectId, Propriete>);
impl Liste {
    pub fn identifiant(&self, application: &str, titre: &str) -> Option<String> {
        if application.is_empty() || titre.is_empty() {
            return None;
        }
        let mut correspondances = self
            .0
            .values()
            .filter(|f| f.application == application && f.titre == titre);
        let f = correspondances.next()?;
        (f.complete && !f.id.is_empty() && correspondances.next().is_none()).then(|| f.id.clone())
    }
}
impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Liste {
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
impl Dispatch<Catalogue, ()> for Liste {
    fn event(
        s: &mut Self,
        _: &Catalogue,
        e: liste::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let liste::Event::Finished = e {
            s.0.clear();
        }
    }
    event_created_child!(Liste,Catalogue,[liste::EVT_TOPLEVEL_OPCODE =>(Fenetre,())]);
}
impl Dispatch<Fenetre, ()> for Liste {
    fn event(
        s: &mut Self,
        f: &Fenetre,
        e: handle::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let p = s.0.entry(f.id()).or_default();
        p.complete = false;
        match e {
            handle::Event::Identifier { identifier } => p.id = identifier,
            handle::Event::AppId { app_id } => p.application = app_id,
            handle::Event::Title { title } => p.titre = title,
            handle::Event::Done => p.complete = true,
            handle::Event::Closed => {
                s.0.remove(&f.id());
                f.destroy();
            }
            _ => {}
        }
    }
}

pub fn liste() -> Liste {
    let lire = || {
        let connexion = Connection::connect_to_env().ok()?;
        let (globaux, mut file) = registry_queue_init::<Liste>(&connexion).ok()?;
        let _catalogue = globaux
            .bind::<Catalogue, _, _>(&file.handle(), 1..=1, ())
            .ok()?;
        let mut l = Liste::default();
        file.roundtrip(&mut l).ok()?;
        Some(l)
    };
    lire().unwrap_or_default()
}
