//! Le rendu de l'aperçu, hors du fil de l'interface.
//!
//! Le cœur rend l'image entière à chaque changement (A-9 d'`AMELIORATIONS.md`) : une
//! capture de 5120 × 2880 pixels y passe 165 ms sur le P720. Rendu dans le fil de
//! l'interface, chaque mouvement de souris l'attendrait. Ici, un fil à part rend la demande
//! la plus récente et laisse tomber celles qu'elle rend caduques.

use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use crate::dalles::Decoupee;
use ccraft_coeur::{Document, Emprise, Erreur, OrigineChargee, RectPx};
use eframe::egui;

struct Demande {
    generation: u64,
    document: Document,
    origine: Arc<OrigineChargee>,
    detachee: bool,
    /// Le plus grand côté d'une texture sur l'écran qui montrera le rendu.
    cote_max: usize,
}

impl Demande {
    /// L'image rendue, où s'y pose ce qu'on garde de l'origine, et si les annotations ont dû
    /// entrer dans ses pixels.
    fn rendre(&self) -> Result<(Decoupee, Emprise, bool), Erreur> {
        let (image, emprise, aplaties) = if self.detachee {
            let d = self.origine.detacher(&self.document)?;
            let image = d.origine.aplatir(&d.document)?;
            (image, d.document.emprise(), d.aplaties)
        } else {
            let image = self.origine.aplatir(&self.document)?;
            (image, self.document.emprise(), false)
        };
        Ok((Decoupee::de(&image, self.cote_max), emprise, aplaties))
    }
}

/// Une image rendue, prête pour ses textures, et la demande à laquelle elle répond.
pub struct Rendue {
    pub generation: u64,
    pub image: Result<Decoupee, String>,
    /// Les annotations sont entrées dans les pixels : ce qu'on garde ne les rendra plus
    /// modifiables (ADR 0060).
    pub aplaties: bool,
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
    /// Voir [`Rendeur::pour`].
    cote_max: usize,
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
                    // Sans image, l'emprise ne sert à rien : celle de ce qu'on garde convient.
                    let (image, emprise, aplaties) = match demande.rendre() {
                        Ok((image, emprise, aplaties)) => (Ok(image), emprise, aplaties),
                        Err(e) => (Err(e.to_string()), demande.document.emprise(), false),
                    };
                    let fini = envoi.send(Rendue {
                        generation: demande.generation,
                        image,
                        aplaties,
                        emprise,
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
            cote_max: 2048,
        }
    }

    /// Le plus grand côté d'une texture, que seule la fenêtre ouverte connaît : au-delà,
    /// l'image se découpe en dalles.
    pub fn pour(&mut self, cote_max: usize) -> &mut Self {
        self.cote_max = cote_max;
        self
    }

    /// Demande le rendu de `document`. Rend le numéro de la demande.
    pub fn demander(&mut self, document: Document, origine: Arc<OrigineChargee>) -> u64 {
        self.envoyer(document, origine, false)
    }

    /// Demande le rendu de ce qu'on garderait de `document` en le détachant maintenant (ADR
    /// 0060) : ce qu'on voit est ce qui s'écrira, et son coût est celui de la zone, pas de
    /// l'écran.
    pub fn demander_detachee(&mut self, document: Document, origine: Arc<OrigineChargee>) -> u64 {
        self.envoyer(document, origine, true)
    }

    fn envoyer(&mut self, document: Document, origine: Arc<OrigineChargee>, detachee: bool) -> u64 {
        self.generation += 1;
        let _ = self.demandes.send(Demande {
            generation: self.generation,
            document,
            origine,
            detachee,
            cote_max: self.cote_max,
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

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ccraft_coeur::{Annotation, Couleur, GenreMasque, ImageRvba, ZoneMasque};

    use super::*;

    /// L'aperçu d'une zone qu'on annote sur l'écran figé est ce qui s'en écrira : la zone et
    /// rien d'autre, et il dit quand ses annotations entrent dans l'image.
    #[test]
    fn l_apercu_detache_ne_montre_que_la_zone() {
        let (l, h) = (200, 100);
        let zone = RectPx {
            x: 20,
            y: 10,
            largeur: 80,
            hauteur: 40,
        };
        let octets = (0..h).flat_map(|y| {
            (0..l).flat_map(move |x| {
                let dedans = (20..100).contains(&x) && (10..50).contains(&y);
                if dedans { [255; 4] } else { [255, 0, 255, 255] }
            })
        });
        let image = ImageRvba::new(l, h, octets.collect()).unwrap();
        let (origine, chargee) = OrigineChargee::en_memoire("ecran.png", image.into());
        let chargee = Arc::new(chargee);
        let mut document = Document::de_l_origine(origine);
        document.rognage = Some(zone);
        let mut rendeur = Rendeur::lancer(egui::Context::default(), egui::ViewportId::ROOT);
        let mut rendre = |document: &Document| {
            rendeur.demander_detachee(document.clone(), chargee.clone());
            for _ in 0..1000 {
                if let Some(rendue) = rendeur.recevoir() {
                    return rendue;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            panic!("le rendu n'est jamais arrivé");
        };
        let rendue = rendre(&document);
        let image = rendue.image.unwrap().entiere();
        assert_eq!(image.size, [80, 40]);
        assert!(image.pixels.iter().all(|p| *p == egui::Color32::WHITE));
        assert_eq!((rendue.gardee, rendue.origine), (zone, (l, h)));
        assert!(!rendue.aplaties);
        // Une ellipse masquée à cheval sur le bord gauche n'a plus d'écriture une fois coupée.
        document.annotations.push(Annotation::Masque {
            zone: ZoneMasque::Ellipse(RectPx { x: 10, ..zone }),
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        });
        let rendue = rendre(&document);
        assert_eq!(rendue.image.unwrap().entiere().size, [80, 40]);
        assert!(rendue.aplaties);
    }
}
