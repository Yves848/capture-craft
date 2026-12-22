//! Lecteur TSV commun au bureau Linux et à la commande autonome.
use ccraft_coeur::{LigneLue, MotLu};
use std::io::Write;
use std::process::{Command, Output, Stdio};
/// Le code ISO 639-3 des données de Tesseract, pour une langue de la configuration.
pub fn donnees_de(langue: &str) -> &str {
    match langue {
        "fr" => "fra",
        "en" => "eng",
        "de" => "deu",
        "es" => "spa",
        "it" => "ita",
        "pt" => "por",
        "nl" => "nld",
        autre => autre,
    }
}

pub fn executer(arguments: &[&str], entree: &[u8]) -> std::io::Result<Vec<u8>> {
    let mut fils = Command::new("tesseract")
        .args(arguments)
        // Ses fils s'attendent en tournant à vide : sur une machine occupée, la même image
        // prend de 5 à 13 s avec tous, de 2 à 3 s avec un seul.
        .env("OMP_THREAD_LIMIT", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut vers) = fils.stdin.take() {
        // S'il s'arrête avant d'avoir tout lu, c'est son code de sortie qui dit pourquoi.
        let _ = vers.write_all(entree);
    }
    let Output {
        status,
        stdout,
        stderr,
    } = fils.wait_with_output()?;
    if status.success() {
        return Ok(stdout);
    }
    let erreur = String::from_utf8_lossy(&stderr);
    Err(std::io::Error::other(erreur.trim().to_owned()))
}

/// Les lignes d'un TSV de Tesseract. Ses colonnes : le niveau — 5 pour un mot —, la page, le
/// bloc, le paragraphe, la ligne, le mot, sa place, la confiance et le texte.
pub fn lignes_du_tsv(tsv: &str, echelle: f32) -> Vec<LigneLue> {
    let mut lignes: Vec<([u32; 4], LigneLue)> = Vec::new();
    for rangee in tsv.lines() {
        let colonnes: Vec<&str> = rangee.split('\t').collect();
        let [
            niveau,
            page,
            bloc,
            paragraphe,
            ligne,
            _,
            x,
            y,
            l,
            h,
            confiance,
            texte,
        ] = colonnes[..]
        else {
            continue;
        };
        if niveau != "5" || texte.trim().is_empty() {
            continue;
        }
        let entier = |t: &str| t.parse::<u32>().ok();
        let (Some(page), Some(bloc), Some(paragraphe), Some(ligne)) = (
            entier(page),
            entier(bloc),
            entier(paragraphe),
            entier(ligne),
        ) else {
            continue;
        };
        let (Some(x), Some(y), Some(l), Some(h)) = (entier(x), entier(y), entier(l), entier(h))
        else {
            continue;
        };
        let mot = MotLu {
            confiance: confiance
                .parse::<f32>()
                .ok()
                .filter(|v| (0.0..=100.0).contains(v))
                .map(|v| v as u8),
            texte: texte.trim().to_owned(),
            cadre: [x, y, l, h].map(|v| v as f32 / echelle),
        };
        let cle = [page, bloc, paragraphe, ligne];
        match lignes.last_mut().filter(|(c, _)| *c == cle) {
            Some((_, en_cours)) => {
                en_cours.texte.push(' ');
                en_cours.texte.push_str(&mot.texte);
                en_cours.cadre = union(en_cours.cadre, mot.cadre);
                en_cours.mots.push(mot);
            }
            None => lignes.push((
                cle,
                LigneLue {
                    texte: mot.texte.clone(),
                    cadre: mot.cadre,
                    mots: vec![mot],
                },
            )),
        }
    }
    lignes.into_iter().map(|(_, ligne)| ligne).collect()
}

fn union(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    let (x, y) = (a[0].min(b[0]), a[1].min(b[1]));
    let (x1, y1) = (
        (a[0] + a[2]).max(b[0] + b[2]),
        (a[1] + a[3]).max(b[1] + b[3]),
    );
    [x, y, x1 - x, y1 - y]
}
