//! Entre la source, qui suit l'écran, et l'encodeur, qui va à son pas.
//!
//! La dernière image remplace celle que l'encodeur n'a pas encore prise : un encodeur en retard
//! saute des images, il n'en accumule pas. C'est ce qui tient la mémoire constante, quelle que
//! soit la durée. Le son, lui, ne se saute pas ; il pèse peu, et se borne quand même.

use super::images::Trame;
use super::son::Bloc;
use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// Au-delà, les plus vieux blocs de son se perdent : l'encodeur est arrêté, ou presque.
const BLOCS_MAX: usize = 1000;

#[derive(Default)]
struct Contenu {
    image: Option<(Trame, Instant)>,
    sons: VecDeque<Bloc>,
    /// Ce qui a arrêté les images : l'écran débranché, l'autorisation retirée.
    panne: Option<String>,
    /// Ce qui a arrêté le son ; les images continuent, et le panneau le dit.
    panne_du_son: Option<String>,
    commande: Commande,
}

/// Ce que demande l'interface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Commande {
    #[default]
    Continuer,
    Arreter(Instant),
    Abandonner,
}

/// Ce que l'encodeur trouve à chaque passage.
pub struct Pris {
    pub image: Option<(Trame, Instant)>,
    pub sons: VecDeque<Bloc>,
    pub panne: Option<String>,
    pub panne_du_son: Option<String>,
    pub commande: Commande,
}

#[derive(Clone, Default)]
pub struct Depot(Arc<(Mutex<Contenu>, Condvar)>);

impl Depot {
    fn contenu(&self) -> MutexGuard<'_, Contenu> {
        self.0.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn changer(&self, f: impl FnOnce(&mut Contenu)) {
        f(&mut self.contenu());
        self.0.1.notify_all();
    }

    pub fn image(&self, image: Trame, quand: Instant) {
        self.changer(|c| c.image = Some((image, quand)));
    }

    pub fn son(&self, bloc: Bloc) {
        self.changer(|c| {
            if c.sons.len() == BLOCS_MAX {
                c.sons.pop_front();
            }
            c.sons.push_back(bloc);
        });
    }

    pub fn panne(&self, raison: String) {
        self.changer(|c| {
            c.panne.get_or_insert(raison);
        });
    }

    // Sous macOS, l'image et le son viennent du même flux : sa panne arrête les deux.
    #[cfg_attr(all(target_os = "macos", not(test)), allow(dead_code))]
    pub fn panne_du_son(&self, raison: String) {
        self.changer(|c| {
            c.panne_du_son.get_or_insert(raison);
        });
    }

    /// Un abandon ne se reprend pas, et un arrêt garde son premier instant.
    pub fn commander(&self, commande: Commande) {
        self.changer(|c| {
            if c.commande == Commande::Continuer || commande == Commande::Abandonner {
                c.commande = commande;
            }
        });
    }

    /// Attend une commande, une panne, ou — si `une_image` — une image, jusqu'à `echeance`, puis
    /// prend tout ce qui est là.
    pub fn prendre(&self, echeance: Instant, une_image: bool) -> Pris {
        let mut c = self.contenu();
        loop {
            let reste = echeance.saturating_duration_since(Instant::now());
            if reste == Duration::ZERO
                || c.commande != Commande::Continuer
                || c.panne.is_some()
                || (une_image && c.image.is_some())
            {
                break;
            }
            c = self
                .0
                .1
                .wait_timeout(c, reste)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        Pris {
            image: c.image.take(),
            sons: std::mem::take(&mut c.sons),
            panne: c.panne.clone(),
            panne_du_son: c.panne_du_son.clone(),
            commande: c.commande,
        }
    }
}
