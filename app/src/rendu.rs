//! Le rendu de l'aperçu, hors du fil de l'interface.
//!
//! Le cœur rend l'image entière à chaque changement (A-9 d'`AMELIORATIONS.md`) : une
//! capture de 5120 × 2880 pixels y passe 165 ms sur le P720. Rendu dans le fil de
//! l'interface, chaque mouvement de souris l'attendrait. Ici, un fil à part rend la demande
//! la plus récente et laisse tomber celles qu'elle rend caduques.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use ccraft_coeur::{Document, Emprise, OrigineChargee, RectPx};
use eframe::egui;

struct Demande {
    generation: u64,
    document: Document,
    origine: Arc<OrigineChargee>,
}

/// Une image rendue, prête pour une texture, et la demande à laquelle elle répond.
pub struct Rendue {
    pub generation: u64,
    pub image: Result<egui::ColorImage, String>,
    /// Où ce qu'on garde de l'origine se pose dans l'image rendue : un cadre l'agrandit (issue
    /// #18).
    /// Il vient du document rendu, pas du dernier demandé — la toile qui montre ce rendu
    /// doit placer le pointeur d'après lui.
    pub emprise: Emprise,
    pub encadree: bool,
    /// La taille de l'image d'origine du document rendu : un assemblage la change (ADR 0036).
    pub origine: (u32, u32),
    /// Ce que le document rendu garde de l'origine (ADR 0059).
    pub gardee: RectPx,
}

pub struct Rendeur {
    demandes: Sender<Demande>,
    rendues: Receiver<Rendue>,
    generation: u64,
}

impl Rendeur {
    /// `fenetre` est celle qui montre le rendu : c'est elle que le fil réveille. Sans la
    /// nommer, `request_repaint` réveille la fenêtre principale, et une fenêtre différée
    /// comme l'éditeur attendrait le prochain mouvement de souris pour montrer son rendu.
    pub fn lancer(ctx: egui::Context, fenetre: egui::ViewportId) -> Self {
        let (demandes, recues) = mpsc::channel::<Demande>();
        let (envoi, rendues) = mpsc::channel();
        thread::Builder::new()
            .name("rendu".into())
            .spawn(move || {
                while let Ok(mut demande) = recues.recv() {
                    // Seule la plus récente compte : les autres sont déjà dépassées.
                    while let Ok(suivante) = recues.try_recv() {
                        demande = suivante;
                    }
                    let image = demande
                        .origine
                        .aplatir(&demande.document)
                        .map(|image| {
                            egui::ColorImage::from_rgba_unmultiplied(
                                [image.largeur() as usize, image.hauteur() as usize],
                                image.octets(),
                            )
                        })
                        .map_err(|e| e.to_string());
                    let fini = envoi.send(Rendue {
                        generation: demande.generation,
                        image,
                        emprise: demande.document.emprise(),
                        encadree: demande.document.cadre.is_some(),
                        origine: (
                            demande.document.origine.largeur,
                            demande.document.origine.hauteur,
                        ),
                        gardee: demande.document.zone_gardee(),
                    });
                    if fini.is_err() {
                        break;
                    }
                    ctx.request_repaint_of(fenetre);
                }
            })
            .expect("le fil de rendu démarre");
        Rendeur {
            demandes,
            rendues,
            generation: 0,
        }
    }

    /// Demande le rendu de `document`. Rend le numéro de la demande.
    pub fn demander(&mut self, document: Document, origine: Arc<OrigineChargee>) -> u64 {
        self.generation += 1;
        let _ = self.demandes.send(Demande {
            generation: self.generation,
            document,
            origine,
        });
        self.generation
    }

    /// Le numéro que portera la prochaine demande.
    pub fn prochaine_generation(&self) -> u64 {
        self.generation + 1
    }

    /// La plus récente des images rendues depuis le dernier appel.
    pub fn recevoir(&self) -> Option<Rendue> {
        self.rendues.try_iter().last()
    }
}
