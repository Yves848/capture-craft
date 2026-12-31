//! Le presse-papiers sous Wayland — issue #82, ADR 0057.
//!
//! Une copie pose l'image **et** son fichier, comme sous macOS et Windows (ADR 0029) : à la
//! destination de prendre ce qu'elle sait lire. Sous Wayland, le presse-papiers appartient à
//! la dernière application qui a eu le clavier ; `wlr-data-control` s'en passe, ce qu'il faut à
//! une copie faite sans fenêtre au premier plan — la capture pour le presse-papiers seulement.
//!
//! Le contenu est servi par un fil de l'application tant qu'elle vit, ou qu'une autre copie ne
//! l'a pas remplacé.

use std::path::Path;

use wl_clipboard_rs::copy::{MimeSource, MimeType, Options, Source, copy, copy_multi};

/// Une adresse `file://` : tout ce qui n'est pas sans ambiguïté s'écrit en `%XX`. Un nom de
/// capture porte des espaces et des accents.
pub fn adresse(fichier: &Path) -> String {
    use std::os::unix::ffi::OsStrExt;
    let mut ecrite = String::from("file://");
    for &octet in fichier.as_os_str().as_bytes() {
        if octet.is_ascii_alphanumeric() || b"/-_.~".contains(&octet) {
            ecrite.push(char::from(octet));
        } else {
            ecrite.push_str(&format!("%{octet:02X}"));
        }
    }
    ecrite
}

/// Les fichiers d'une liste `text/uri-list` : une adresse par ligne, les commentaires passés.
/// L'inverse d'[`adresse`].
pub fn fichiers(liste: &[u8]) -> Vec<std::path::PathBuf> {
    use std::os::unix::ffi::OsStringExt;
    liste
        .split(|&o| o == b'\n' || o == b'\r')
        .filter_map(|ligne| ligne.strip_prefix(b"file://"))
        // `file://machine/chemin` : seul le chemin compte.
        .filter_map(|reste| reste.iter().position(|&o| o == b'/').map(|i| &reste[i..]))
        .map(|chemin| {
            let mut lu = Vec::with_capacity(chemin.len());
            let mut i = 0;
            while i < chemin.len() {
                let code = (chemin[i] == b'%')
                    .then(|| chemin.get(i + 1..i + 3))
                    .flatten()
                    .and_then(|h| std::str::from_utf8(h).ok())
                    .and_then(|h| u8::from_str_radix(h, 16).ok());
                match code {
                    Some(octet) => {
                        lu.push(octet);
                        i += 3;
                    }
                    None => {
                        lu.push(chemin[i]);
                        i += 1;
                    }
                }
            }
            std::ffi::OsString::from_vec(lu).into()
        })
        .collect()
}

/// Ce que pose une copie : l'image d'abord, puis le fichier, sous les deux formes que lisent
/// les gestionnaires de fichiers.
fn formats(png: &[u8], fichier: Option<&Path>) -> Vec<(&'static str, Vec<u8>)> {
    let mut formats = vec![("image/png", png.to_vec())];
    formats.extend(fichier.into_iter().flat_map(formats_du_fichier));
    formats
}

fn formats_du_fichier(fichier: &Path) -> Vec<(&'static str, Vec<u8>)> {
    let adresse = adresse(fichier);
    vec![
        ("text/uri-list", format!("{adresse}\r\n").into_bytes()),
        (
            "x-special/gnome-copied-files",
            format!("copy\n{adresse}").into_bytes(),
        ),
    ]
}

fn refus(e: impl std::fmt::Display) -> String {
    format!(
        "{} — {e}",
        crate::langue::tr().systeme.presse_papiers_refuse
    )
}

/// Pose `png` et `fichier`, qui porte les mêmes octets.
// Sous test, une copie d'image passe par egui.
#[cfg_attr(test, allow(dead_code))]
pub fn copier_l_image(png: &[u8], fichier: Option<&Path>) -> Result<(), String> {
    poser(formats(png, fichier))
}

/// Pose un fichier seul : un enregistrement (issue #317).
#[cfg_attr(test, allow(dead_code))]
pub fn copier_le_fichier(fichier: &Path) -> Result<(), String> {
    poser(formats_du_fichier(fichier))
}

fn poser(formats: Vec<(&'static str, Vec<u8>)>) -> Result<(), String> {
    let mut options = Options::new();
    // Sans quoi l'adresse du fichier s'offrirait aussi en texte, et se collerait à la place de
    // l'image dans une messagerie.
    options.omit_additional_text_mime_types(true);
    let sources = formats
        .into_iter()
        .map(|(format, octets)| MimeSource {
            source: Source::Bytes(octets.into()),
            mime_type: MimeType::Specific(format.into()),
        })
        .collect();
    copy_multi(options, sources).map_err(refus)
}

pub fn copier_le_texte(texte: &str) -> Result<(), String> {
    copy(
        Options::new(),
        Source::Bytes(texte.as_bytes().into()),
        MimeType::Text,
    )
    .map_err(refus)
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOM: &str = "/images/2026-12-19 14.30.12 é 100 %.png";

    #[test]
    fn une_adresse_se_relit() {
        let ecrite = adresse(Path::new(NOM));
        assert_eq!(
            ecrite,
            "file:///images/2026-12-19%2014.30.12%20%C3%A9%20100%20%25.png"
        );
        let liste = format!("# commentaire\r\n{ecrite}\r\nfile://poste/b.png\r\nhttps://x/y\r\n");
        assert_eq!(
            fichiers(liste.as_bytes()),
            [Path::new(NOM), Path::new("/b.png")]
        );
    }

    #[test]
    fn une_copie_porte_l_image_puis_son_fichier() {
        assert_eq!(formats(b"PNG", None), vec![("image/png", b"PNG".to_vec())]);
        let formats = formats(b"PNG", Some(Path::new("/a b.png")));
        let noms: Vec<_> = formats.iter().map(|(n, _)| *n).collect();
        assert_eq!(
            noms,
            ["image/png", "text/uri-list", "x-special/gnome-copied-files"]
        );
        assert_eq!(formats[0].1, b"PNG");
        assert_eq!(formats[1].1, b"file:///a%20b.png\r\n");
        assert_eq!(formats[2].1, b"copy\nfile:///a%20b.png");
    }
}
