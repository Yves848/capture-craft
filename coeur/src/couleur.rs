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

    /// L'encre qui se lit sur ce fond : blanche sur un fond sombre, presque noire sur un fond
    /// clair. La clarté est celle de la télévision, 0,299 R + 0,587 V + 0,114 B, et le seuil
    /// 160 sur 255 : le jaune et le blanc de la palette prennent l'encre sombre, le rouge,
    /// l'orange, le vert et le bleu la blanche. L'opacité du fond n'y entre pas.
    ///
    /// Elle fait partie du rendu : les chiffres d'une étape numérotée prennent cette encre.
    /// Changer la règle change l'image des documents existants.
    pub fn encre_lisible(self) -> Couleur {
        let clarte =
            0.299 * f32::from(self.r) + 0.587 * f32::from(self.v) + 0.114 * f32::from(self.b);
        if clarte > 160.0 {
            Couleur::opaque(0x11, 0x11, 0x11)
        } else {
            Couleur::opaque(0xff, 0xff, 0xff)
        }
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

    /// L'encre des chiffres d'une étape, sur chacune des couleurs de l'éditeur : blanche sur
    /// le rouge, l'orange, le vert, le bleu et le noir ; sombre sur le jaune et le blanc.
    #[test]
    fn l_encre_lisible_tranche_entre_le_blanc_et_le_presque_noir() {
        let blanc = Couleur::opaque(255, 255, 255);
        let sombre = Couleur::opaque(0x11, 0x11, 0x11);
        for (fond, encre) in [
            ("#e5484d", blanc),
            ("#f76b15", blanc),
            ("#30a46c", blanc),
            ("#0090ff", blanc),
            ("#111111", blanc),
            ("#ffd60a", sombre),
            ("#ffffff", sombre),
            ("#ffd60a40", sombre),
        ] {
            assert_eq!(
                fond.parse::<Couleur>().unwrap().encre_lisible(),
                encre,
                "{fond}"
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
