//! Une couleur, écrite `#rrvvbb` ou `#rrvvbbaa` dans le document.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Rouge, vert, bleu, opacité : 8 bits chacun, non prémultipliés.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Couleur {
    pub r: u8,
    pub v: u8,
    pub b: u8,
    pub a: u8,
}

impl Couleur {
    pub const fn opaque(r: u8, v: u8, b: u8) -> Self {
        Couleur { r, v, b, a: 255 }
    }

    pub fn est_opaque(self) -> bool {
        self.a == 255
    }
}

impl FromStr for Couleur {
    type Err = String;

    fn from_str(texte: &str) -> Result<Self, String> {
        let refus =
            || format!("couleur « {texte} » : attendu #rrvvbb ou #rrvvbbaa, en hexadécimal");
        let hexa = texte.strip_prefix('#').ok_or_else(refus)?;
        if !(hexa.len() == 6 || hexa.len() == 8) || !hexa.bytes().all(|o| o.is_ascii_hexdigit()) {
            return Err(refus());
        }
        let octet = |i: usize| u8::from_str_radix(&hexa[i..i + 2], 16).map_err(|_| refus());
        Ok(Couleur {
            r: octet(0)?,
            v: octet(2)?,
            b: octet(4)?,
            a: if hexa.len() == 8 { octet(6)? } else { 255 },
        })
    }
}

impl TryFrom<String> for Couleur {
    type Error = String;

    fn try_from(texte: String) -> Result<Self, String> {
        texte.parse()
    }
}

impl fmt::Display for Couleur {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.v, self.b)?;
        if self.a != 255 {
            write!(f, "{:02x}", self.a)?;
        }
        Ok(())
    }
}

impl From<Couleur> for String {
    fn from(couleur: Couleur) -> String {
        couleur.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_les_deux_ecritures_et_les_composantes_dans_l_ordre() {
        assert_eq!(
            "#102030".parse(),
            Ok(Couleur {
                r: 0x10,
                v: 0x20,
                b: 0x30,
                a: 255
            })
        );
        assert_eq!(
            "#10203040".parse(),
            Ok(Couleur {
                r: 0x10,
                v: 0x20,
                b: 0x30,
                a: 0x40
            })
        );
        assert_eq!("#AbCdEf".parse(), Ok(Couleur::opaque(0xab, 0xcd, 0xef)));
    }

    #[test]
    fn refuse_ce_qui_n_est_pas_une_couleur() {
        for faux in [
            "102030", "#1020", "#10203", "#1020304", "#gg2030", "#+12030", "rouge", "",
        ] {
            assert!(
                faux.parse::<Couleur>().is_err(),
                "« {faux} » aurait dû être refusé"
            );
        }
    }

    #[test]
    fn s_ecrit_comme_elle_se_lit() {
        for texte in ["#102030", "#10203040", "#000000", "#ffffff00"] {
            assert_eq!(texte.parse::<Couleur>().unwrap().to_string(), texte);
        }
        // Une opacité entière ne s'écrit pas : une seule écriture par couleur.
        assert_eq!(
            "#102030ff".parse::<Couleur>().unwrap().to_string(),
            "#102030"
        );
    }
}
