//! Le son du bureau, aligné sur les images.
//!
//! Une source rend des blocs datés. Ce qui compte ici : **un son qui se décale sans qu'on le
//! voie**. Le système peut se taire quand rien ne joue, perdre un bloc, ou compter le temps un
//! peu plus vite que l'horloge de l'écran. La piste place donc chaque bloc à sa date : un trou se
//! comble de silence, un retard se rattrape.

use std::time::{Duration, Instant};

/// Échantillons par seconde et par voie, sur les trois systèmes.
pub const CADENCE: u32 = 48_000;
/// Gauche et droite, entrelacées.
pub const VOIES: usize = 2;

/// Un morceau de son : ce qu'on entendait à partir de `quand`.
#[derive(Clone, Debug, PartialEq)]
pub struct Bloc {
    pub quand: Instant,
    pub echantillons: Vec<f32>,
}

/// L'écart au-delà duquel un bloc se place à sa date, tout de suite. En deçà, il suit le
/// précédent : la date d'un bloc tremble de quelques millisecondes, et corriger chaque
/// tremblement s'entendrait.
const TROU: Duration = Duration::from_millis(60);
/// L'écart qui se corrige aussi, s'il dure : la moyenne d'une seconde de son.
const DERIVE: Duration = Duration::from_millis(12);

pub struct Piste {
    origine: Instant,
    /// Échantillons par voie déjà placés.
    places: u64,
    /// De combien d'échantillons les blocs tombent après leur place, en moyenne.
    ecart: f64,
}

fn duree_en_echantillons(duree: Duration) -> u64 {
    (duree.as_nanos() * u128::from(CADENCE) / 1_000_000_000) as u64
}

impl Piste {
    /// Une piste qui commence à `origine`, l'instant de la première image.
    pub fn nouvelle(origine: Instant) -> Piste {
        Piste {
            origine,
            places: 0,
            ecart: 0.0,
        }
    }

    /// Ajoute `bloc` à `sortie`, à sa place : précédé de silence s'il vient après un trou,
    /// privé de son début s'il recouvre ce qui est déjà placé.
    pub fn placer(&mut self, bloc: &Bloc, sortie: &mut Vec<f32>) {
        let longueur = (bloc.echantillons.len() / VOIES) as u64;
        // Avant l'origine, la position est négative : ce qui la précède se coupe.
        let avance = self.origine.saturating_duration_since(bloc.quand);
        let position = duree_en_echantillons(bloc.quand.saturating_duration_since(self.origine));
        let mut coupe = duree_en_echantillons(avance);
        if avance.is_zero() {
            let ici = position as f64 - self.places as f64;
            let poids = longueur as f64 / f64::from(CADENCE);
            self.ecart += (ici - self.ecart) * poids.min(1.0);
            let max = |duree| duree_en_echantillons(duree) as f64;
            if ici.abs() > max(TROU) || self.ecart.abs() > max(DERIVE) {
                self.ecart = 0.0;
                self.silence(position, sortie);
                coupe = self.places - position;
            }
        }
        if coupe >= longueur {
            return;
        }
        sortie.extend_from_slice(
            &bloc.echantillons[coupe as usize * VOIES..][..(longueur - coupe) as usize * VOIES],
        );
        self.places += longueur - coupe;
    }

    /// Comble de silence jusqu'à `quand` : une source qui se tait ne retient pas les images.
    pub fn combler(&mut self, quand: Instant, sortie: &mut Vec<f32>) {
        let jusqu_a = duree_en_echantillons(quand.saturating_duration_since(self.origine));
        self.silence(jusqu_a, sortie);
    }

    /// Combien d'échantillons par voie sont placés.
    pub fn places(&self) -> u64 {
        self.places
    }

    fn silence(&mut self, jusqu_a: u64, sortie: &mut Vec<f32>) {
        let manque = jusqu_a.saturating_sub(self.places);
        sortie.resize(sortie.len() + manque as usize * VOIES, 0.0);
        self.places += manque;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }
    /// Un bloc de `duree` millisecondes, tout à `valeur`.
    fn bloc(quand: Instant, duree: u64, valeur: f32) -> Bloc {
        Bloc {
            quand,
            echantillons: vec![valeur; (duree * 48) as usize * VOIES],
        }
    }
    /// Les suites de même valeur, en millisecondes.
    fn suites(sortie: &[f32]) -> Vec<(f32, usize)> {
        let mut s: Vec<(f32, usize)> = Vec::new();
        for &v in sortie {
            match s.last_mut() {
                Some((d, n)) if *d == v => *n += 1,
                _ => s.push((v, 1)),
            }
        }
        s.into_iter().map(|(v, n)| (v, n / 96)).collect()
    }

    #[test]
    fn un_trou_se_comble_et_le_son_qui_suit_reste_a_sa_date() {
        let t = Instant::now();
        let mut piste = Piste::nouvelle(t);
        let mut s = Vec::new();
        piste.placer(&bloc(t, 100, 0.5), &mut s);
        piste.placer(&bloc(t + ms(1100), 100, 0.25), &mut s);
        assert_eq!(suites(&s), [(0.5, 100), (0.0, 1000), (0.25, 100)]);
    }

    #[test]
    fn le_son_d_avant_la_premiere_image_se_coupe() {
        let t = Instant::now() + ms(1000);
        let mut piste = Piste::nouvelle(t);
        let mut s = Vec::new();
        piste.placer(&bloc(t - ms(500), 100, 0.9), &mut s);
        assert!(s.is_empty());
        piste.placer(&bloc(t - ms(40), 100, 0.5), &mut s);
        piste.placer(&bloc(t + ms(60), 40, 0.5), &mut s);
        assert_eq!(suites(&s), [(0.5, 100)]);
    }

    #[test]
    fn un_tremblement_ne_se_corrige_pas_une_derive_si() {
        let t = Instant::now();
        let mut piste = Piste::nouvelle(t);
        let mut s = Vec::new();
        for (n, ecart) in [0, 20, 0, 15].into_iter().enumerate() {
            piste.placer(&bloc(t + ms(n as u64 * 100 + ecart), 100, 0.5), &mut s);
        }
        assert_eq!(suites(&s), [(0.5, 400)]);
        // Placé jusqu'à 400 ms ; ce bloc dit commencer à 300 : son début est déjà là.
        piste.placer(&bloc(t + ms(300), 200, 0.25), &mut s);
        assert_eq!(suites(&s), [(0.5, 400), (0.25, 100)]);
    }

    #[test]
    fn une_source_muette_donne_du_silence_et_reprend_a_l_heure() {
        let t = Instant::now();
        let mut piste = Piste::nouvelle(t);
        let mut s = Vec::new();
        piste.combler(t + ms(2000), &mut s);
        piste.combler(t + ms(1000), &mut s);
        piste.placer(&bloc(t + ms(3000), 100, 0.5), &mut s);
        assert_eq!(suites(&s), [(0.0, 3000), (0.5, 100)]);
    }

    /// Trente millisecondes d'écart qui durent s'entendent : elles se rattrapent, d'un coup.
    #[test]
    fn un_petit_ecart_qui_dure_se_corrige() {
        let t = Instant::now();
        let mut piste = Piste::nouvelle(t);
        let mut s = Vec::new();
        for n in 0..400 {
            let ecart = if n < 100 { 0 } else { 30 };
            piste.placer(&bloc(t + ms(n * 10 + ecart), 10, 0.5), &mut s);
        }
        let ecart = 4030 * 48 - piste.places() as i64;
        assert!(ecart.abs() < 12 * 48, "{ecart}");
        assert_eq!(suites(&s).len(), 3);
    }
}
