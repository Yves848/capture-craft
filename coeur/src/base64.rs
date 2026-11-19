//! Le base64 de la RFC 4648, alphabet standard et bourrage `=` : ce que le fichier de
//! configuration emploie pour contenir le PNG d'un logo de filigrane (ADR 0019).
//!
//! La lecture est stricte : un caractère hors de l'alphabet, un bourrage mal placé ou des
//! bits de reste non nuls sont refusés. Une lecture tolérante rendrait d'un texte abîmé une
//! image différente de celle qu'on a choisie, sans le dire.

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub(crate) fn encoder(octets: &[u8]) -> String {
    let mut texte = String::with_capacity(octets.len().div_ceil(3) * 4);
    for bloc in octets.chunks(3) {
        let n = (u32::from(bloc[0]) << 16)
            | (u32::from(*bloc.get(1).unwrap_or(&0)) << 8)
            | u32::from(*bloc.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= bloc.len() {
                texte.push(char::from(ALPHABET[(n >> (18 - 6 * i) & 0x3f) as usize]));
            } else {
                texte.push('=');
            }
        }
    }
    texte
}

fn valeur(c: u8) -> Option<u32> {
    ALPHABET.iter().position(|&a| a == c).map(|v| v as u32)
}

pub(crate) fn decoder(texte: &str) -> Result<Vec<u8>, String> {
    let octets = texte.as_bytes();
    if !octets.len().is_multiple_of(4) {
        return Err(format!(
            "{} caractères : le base64 en compte un multiple de quatre",
            octets.len()
        ));
    }
    let mut sortie = Vec::with_capacity(octets.len() / 4 * 3);
    let blocs = octets.len() / 4;
    for (rang, bloc) in octets.chunks(4).enumerate() {
        let dernier = rang + 1 == blocs;
        let bourrage = bloc.iter().rev().take_while(|&&c| c == b'=').count();
        if bourrage > 2 || (bourrage > 0 && !dernier) {
            return Err("bourrage « = » mal placé".into());
        }
        let mut n = 0u32;
        for &c in &bloc[..4 - bourrage] {
            let v = valeur(c).ok_or_else(|| {
                format!(
                    "caractère « {} » hors de l'alphabet du base64",
                    char::from(c)
                )
            })?;
            n = n << 6 | v;
        }
        n <<= 6 * bourrage as u32;
        let utiles = 3 - bourrage;
        let reste = n & ((1 << (8 * bourrage)) - 1);
        if reste != 0 {
            return Err("bits de reste non nuls avant le bourrage".into());
        }
        sortie.extend_from_slice(&[(n >> 16) as u8, (n >> 8) as u8, n as u8][..utiles]);
    }
    Ok(sortie)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les vecteurs de la RFC 4648, § 10.
    #[test]
    fn suit_les_vecteurs_de_la_rfc_4648() {
        for (clair, code) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(encoder(clair.as_bytes()), code);
            assert_eq!(decoder(code).unwrap(), clair.as_bytes());
        }
    }

    #[test]
    fn tout_octet_fait_l_aller_retour() {
        let octets: Vec<u8> = (0..=255u8).chain((0..=255u8).rev()).collect();
        for longueur in 0..octets.len() {
            assert_eq!(
                decoder(&encoder(&octets[..longueur])).unwrap(),
                &octets[..longueur]
            );
        }
    }

    #[test]
    fn refuse_un_texte_abime() {
        for abime in [
            "Zg=",
            "Zg=a",
            "Z===",
            "Zh==",
            "Zm9v Yg==",
            "Zg==Zg==",
            "Zm9-",
            "é=",
        ] {
            assert!(decoder(abime).is_err(), "{abime} accepté");
        }
    }
}
