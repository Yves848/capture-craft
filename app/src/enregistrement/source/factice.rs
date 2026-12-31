//! Un écran inventé qui bouge, et un son qui bat la seconde : pour les essais, et pour voir
//! l'interface là où aucun écran ne se capture (Xvfb).
//!
//! Un carré blanc traverse un fond gris. À chaque seconde pleine, l'image s'éclaire pendant un
//! dixième de seconde et un son l'accompagne : un décalage se voit et se mesure.

use super::super::depot::Depot;
use super::super::images::{Ordre, Trame};
use super::super::son::{Bloc, CADENCE, VOIES};
use super::{Cible, Demande, Fil, Flux, Refus};
use std::time::{Duration, Instant};

pub fn ouvrir(cible: &Cible, demande: Demande, depot: &Depot) -> Result<Flux, Refus> {
    let taille = [cible.zone.largeur, cible.zone.hauteur];
    let depot = depot.clone();
    let debut = Instant::now();
    let fil = Fil::lancer("ecran-factice", move |arret| {
        let pas = Duration::from_secs(1) / demande.cadence.max(1);
        let mut echantillon = 0u64;
        while !arret() {
            let quand = Instant::now();
            let ecoule = quand.duration_since(debut);
            depot.image(image(taille, ecoule), quand);
            if demande.son {
                let jusqu_a = (ecoule.as_millis() * u128::from(CADENCE) / 1000) as u64;
                let depuis = Duration::from_millis(echantillon * 1000 / u64::from(CADENCE));
                depot.son(Bloc {
                    quand: debut + depuis,
                    echantillons: (echantillon..jusqu_a).flat_map(son).collect(),
                });
                echantillon = jusqu_a;
            }
            std::thread::sleep(pas);
        }
    })
    .map_err(Refus::Image)?;
    Ok(Flux::de([Box::new(fil) as Box<dyn std::any::Any + Send>]))
}

fn image([l, h]: [u32; 2], ecoule: Duration) -> Trame {
    let ms = ecoule.as_millis() as u64;
    let fond = if ms % 1000 < 100 { 230 } else { 60 };
    let cote = (l.min(h) / 4).max(1);
    let x0 = (ms / 4 % u64::from(l)) as u32;
    let octets = (0..h)
        .flat_map(|y| (0..l).map(move |x| (x, y)))
        .flat_map(|(x, y)| {
            let dedans = (x0..x0 + cote).contains(&x) && (cote..2 * cote).contains(&y);
            let n = if dedans { 255 } else { fond };
            [n, n, n, 255]
        })
        .collect();
    Trame::nouvelle([l, h], Ordre::Bvr, octets).expect("la trame inventée a sa taille")
}

fn son(n: u64) -> [f32; VOIES] {
    let audible = n % u64::from(CADENCE) < u64::from(CADENCE) / 10;
    let v = if audible {
        (n as f32 * 0.13).sin() * 0.5
    } else {
        0.0
    };
    [v; VOIES]
}
