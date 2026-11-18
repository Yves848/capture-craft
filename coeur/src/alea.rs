//! Le hasard des mosaïques : une fonction, écrite ici, qui ne changera pas.
//!
//! Le motif d'une mosaïque fait partie du document — la même graine doit donner les mêmes
//! pavés sur toutes les machines et dans toutes les versions de l'outil. Une bibliothèque
//! de nombres aléatoires ne promet pas cette stabilité d'une version à l'autre ; ces quatre
//! lignes, si. C'est le mélange final de SplitMix64, dont les valeurs publiées servent de
//! témoin dans les tests.

/// L'incrément de SplitMix64 : la suite de graine `g` vaut `melanger(g + n × PAS)`.
pub(crate) const PAS: u64 = 0x9E37_79B9_7F4A_7C15;

pub(crate) fn melanger(mut z: u64) -> u64 {
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rend_les_valeurs_publiees_de_splitmix64() {
        // Les trois premières sorties pour la graine 0.
        let suite: Vec<u64> = (1..=3u64).map(|n| melanger(n.wrapping_mul(PAS))).collect();
        assert_eq!(
            suite,
            [
                0xE220_A839_7B1D_CDAF,
                0x6E78_9E6A_A1B9_65F4,
                0x06C4_5D18_8009_454F
            ]
        );
    }
}
