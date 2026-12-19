//! L'icône de la zone de notification, par D-Bus — issue #82, ADR 0057.
//!
//! `StatusNotifierItem`, que lit la barre d'Omarchy comme celles de KDE, de waybar et d'autres.
//! Le menu est décrit, pas dessiné : c'est la barre qui le montre, et qui dit le choix fait.

use std::sync::mpsc::Sender;

use eframe::egui;
use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{CheckmarkItem, StandardItem, SubMenu};
use ksni::{MenuItem, ToolTip, Tray};

use crate::langue::tr;
use crate::plateforme::{ElementDeMenu, pictogramme};
use crate::raccourci::{Systeme, etiquette_du};

pub struct Icone {
    elements: Vec<ElementDeMenu>,
    bulle: String,
    choix: Sender<String>,
    reveil: egui::Context,
}

impl Icone {
    fn choisir(&self, id: &str) {
        let _ = self.choix.send(id.to_owned());
        self.reveil.request_repaint_of(egui::ViewportId::ROOT);
    }
}

impl Tray for Icone {
    /// Un clic ouvre le menu, comme sous Windows et macOS.
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        super::hyprland::APPLICATION.into()
    }

    fn title(&self) -> String {
        "Capture-Craft".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        // Deux tailles : la barre prend la plus proche, à 1× comme à 2×.
        [24u32, 48].into_iter().map(image).collect()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: self.bulle.clone(),
            ..Default::default()
        }
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        self.elements.iter().map(element).collect()
    }
}

/// L'icône en ARGB, l'octet de poids fort d'abord : l'ordre que demande le protocole.
fn image(cote: u32) -> ksni::Icon {
    let mut octets = pictogramme(cote, false);
    for pixel in octets.chunks_exact_mut(4) {
        pixel.rotate_right(1);
    }
    ksni::Icon {
        width: cote as i32,
        height: cote as i32,
        data: octets,
    }
}

/// Le texte d'un choix : un `_` seul y marque la lettre mnémonique, et disparaîtrait du nom
/// d'un préréglage. Le raccourci suit le texte : la barre n'a pas de colonne pour lui.
fn texte(texte: &str, raccourci: Option<crate::raccourci::Declencheur>) -> String {
    let texte = texte.replace('_', "__");
    match raccourci {
        Some(declencheur) => format!("{texte}  ({})", etiquette_du(declencheur, Systeme::Linux)),
        None => texte,
    }
}

fn element(element: &ElementDeMenu) -> MenuItem<Icone> {
    match element {
        ElementDeMenu::Separateur => MenuItem::Separator,
        ElementDeMenu::Sous {
            texte: nom,
            elements,
        } => SubMenu {
            label: texte(nom, None),
            submenu: elements.iter().map(self::element).collect(),
            ..Default::default()
        }
        .into(),
        ElementDeMenu::Choix {
            id,
            texte: nom,
            coche,
            actif,
            raccourci,
        } => {
            let label = texte(nom, *raccourci);
            let id = id.clone();
            match *coche {
                Some(checked) => CheckmarkItem {
                    label,
                    checked,
                    enabled: *actif,
                    activate: Box::new(move |icone: &mut Icone| icone.choisir(&id)),
                    ..Default::default()
                }
                .into(),
                None => StandardItem {
                    label,
                    enabled: *actif,
                    activate: Box::new(move |icone: &mut Icone| icone.choisir(&id)),
                    ..Default::default()
                }
                .into(),
            }
        }
    }
}

/// Pose l'icône. Sans zone de notification pour la recevoir, l'erreur le dit : une icône que
/// rien ne montre laisserait l'application tourner sans porte d'entrée.
pub fn poser(
    reveil: &egui::Context,
    bulle: String,
    elements: Vec<ElementDeMenu>,
    choix: Sender<String>,
) -> Result<Handle<Icone>, String> {
    let icone = Icone {
        elements,
        bulle,
        choix,
        reveil: reveil.clone(),
    };
    icone.spawn().map_err(|e| match e {
        ksni::Error::Watcher(_) | ksni::Error::WontShow => {
            tr().menu.sans_zone_de_notification.to_owned()
        }
        autre => autre.to_string(),
    })
}

/// Refait le menu s'il ne montre pas déjà `elements`.
pub fn accorder(icone: &Handle<Icone>, elements: Vec<ElementDeMenu>) {
    icone.update(|i| i.elements = elements);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raccourci::Declencheur;

    fn choix(texte: &str, coche: Option<bool>) -> ElementDeMenu {
        ElementDeMenu::Choix {
            id: format!("id-{texte}"),
            texte: texte.into(),
            coche,
            actif: coche.is_none(),
            raccourci: None,
        }
    }

    #[test]
    fn le_menu_dit_ce_que_decrivent_ses_elements() {
        let sous = ElementDeMenu::Sous {
            texte: "Projet".into(),
            elements: vec![choix("mon_projet", Some(true)), ElementDeMenu::Separateur],
        };
        let MenuItem::SubMenu(sous) = element(&sous) else {
            panic!("un sous-menu n'en est plus un");
        };
        assert_eq!(sous.label, "Projet");
        let MenuItem::Checkmark(coche) = &sous.submenu[0] else {
            panic!("un choix coché n'en est plus un");
        };
        assert_eq!(coche.label, "mon__projet");
        assert!(coche.checked && !coche.enabled);
        assert!(matches!(sous.submenu[1], MenuItem::Separator));
    }

    #[test]
    fn le_raccourci_suit_le_texte() {
        assert_eq!(
            texte("Capturer une zone", Some(Declencheur::Principal)),
            "Capturer une zone  (Impr. écran)"
        );
    }

    /// Le choix fait arrive par son identifiant, celui du menu de l'icône des autres systèmes.
    #[test]
    fn un_choix_rend_son_identifiant() {
        let (vers, depuis) = std::sync::mpsc::channel();
        let mut icone = Icone {
            elements: Vec::new(),
            bulle: String::new(),
            choix: vers,
            reveil: egui::Context::default(),
        };
        let MenuItem::Standard(choisi) = element(&choix("zone", None)) else {
            panic!("un choix n'en est plus un");
        };
        (choisi.activate)(&mut icone);
        assert_eq!(depuis.try_recv().as_deref(), Ok("id-zone"));
    }

    /// Le protocole veut l'alpha d'abord : sans la rotation, l'icône serait d'une autre
    /// couleur, et transparente là où elle est bleue.
    #[test]
    fn l_icone_porte_son_alpha_en_tete() {
        let icone = image(24);
        let rvba = pictogramme(24, false);
        let milieu = (12 * 24 + 12) * 4;
        assert_eq!(icone.data.len(), 24 * 24 * 4);
        assert_eq!(icone.data[milieu], rvba[milieu + 3]);
        assert_eq!(icone.data[milieu + 1..milieu + 4], rvba[milieu..milieu + 3]);
        assert_eq!(icone.data[milieu], 255);
    }
}
