//! Le texte d'une image, par Tesseract — issue #82, ADR 0057.
//!
//! Linux n'a pas de moteur à lui, mais Omarchy installe Tesseract, dont se sert sa propre
//! capture de texte. On l'appelle par sa commande : liée, sa bibliothèque demanderait le système
//! entier à la compilation, et l'application ne démarrerait plus sans elle.
//!
//! Tesseract ne devine pas la langue : sans langue choisie, il lit dans celles de l'utilisateur
//! dont il a les données, et en anglais. Une langue choisie qu'il n'a pas se dit, avec celles
//! qu'il lit (spécification, § 5.5) : lire du français avec les données de l'anglais rend un
//! texte plausible, sans ses accents.

use std::io::Write;
use std::process::{Command, Output, Stdio};

use ccraft_coeur::{ImageRvba, LigneLue, MotLu, encoder_png};

use super::langue_de;
use crate::langue::tr;

/// Le code ISO 639-3 des données de Tesseract, pour une langue de la configuration.
fn donnees_de(langue: &str) -> &str {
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

fn echec(e: &std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::NotFound => tr().lecture.tesseract_introuvable.to_owned(),
        _ => (tr().lecture.moteur_en_echec)(&e.to_string()),
    }
}

fn executer(arguments: &[&str], entree: &[u8]) -> Result<Vec<u8>, String> {
    let mut fils = Command::new("tesseract")
        .args(arguments)
        // Ses fils s'attendent en tournant à vide : sur une machine occupée, la même image
        // prend de 5 à 13 s avec tous, de 2 à 3 s avec un seul.
        .env("OMP_THREAD_LIMIT", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| echec(&e))?;
    if let Some(mut vers) = fils.stdin.take() {
        // S'il s'arrête avant d'avoir tout lu, c'est son code de sortie qui dit pourquoi.
        let _ = vers.write_all(entree);
    }
    let Output {
        status,
        stdout,
        stderr,
    } = fils.wait_with_output().map_err(|e| echec(&e))?;
    if status.success() {
        return Ok(stdout);
    }
    let erreur = String::from_utf8_lossy(&stderr);
    Err((tr().lecture.moteur_en_echec)(erreur.trim()))
}

/// Les langues dont Tesseract a les données. `osd` n'en est pas une : c'est l'orientation.
fn langues_lues(liste: &str) -> Vec<String> {
    liste
        .lines()
        // « List of available languages in … » ; un nom de langue n'a pas d'espace.
        .filter(|l| !l.is_empty() && !l.contains(' ') && *l != "osd")
        .map(str::to_owned)
        .collect()
}

/// Ce qu'on demande à Tesseract de lire : `fra+eng`.
fn a_lire(choisie: Option<&str>, du_systeme: &[String], lues: &[String]) -> Result<String, String> {
    let l = &tr().lecture;
    let a = |donnees: &str| lues.iter().any(|lue| lue == donnees);
    if lues.is_empty() {
        return Err(l.aucune_langue_de_tesseract.into());
    }
    if let Some(langue) = choisie {
        let donnees = donnees_de(langue);
        return if a(donnees) {
            Ok(donnees.to_owned())
        } else {
            Err((l.langue_absente_linux)(langue, &lues.join(", "), donnees))
        };
    }
    let mut prises: Vec<String> = Vec::new();
    for etiquette in du_systeme.iter().map(String::as_str).chain(["en"]) {
        let donnees = donnees_de(&langue_de(etiquette)).to_owned();
        if a(&donnees) && !prises.contains(&donnees) {
            prises.push(donnees);
        }
    }
    if prises.is_empty() {
        prises.push(lues[0].clone());
    }
    Ok(prises.join("+"))
}

/// Les lignes d'un TSV de Tesseract. Ses colonnes : le niveau — 5 pour un mot —, la page, le
/// bloc, le paragraphe, la ligne, le mot, sa place, la confiance et le texte.
fn lignes_du_tsv(tsv: &str, echelle: f32) -> Vec<LigneLue> {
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
            _,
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

pub fn reconnaitre(image: &ImageRvba, langue: Option<&str>) -> Result<Vec<LigneLue>, String> {
    let liste = executer(&["--list-langs"], &[])?;
    let lues = langues_lues(&String::from_utf8_lossy(&liste));
    let langues = a_lire(langue, crate::langue::du_systeme_au_lancement(), &lues)?;
    let png = encoder_png(image).map_err(|e| e.to_string())?;
    let tsv = executer(&["stdin", "stdout", "-l", &langues, "tsv"], &png)?;
    Ok(lignes_du_tsv(&String::from_utf8_lossy(&tsv), 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn textes(t: &[&str]) -> Vec<String> {
        t.iter().map(|t| (*t).to_owned()).collect()
    }

    #[test]
    fn les_langues_de_tesseract_se_lisent() {
        let liste = "List of available languages in \"/usr/share/tessdata/\" (3):\neng\nfra\nosd\n";
        assert_eq!(langues_lues(liste), ["eng", "fra"]);
    }

    #[test]
    fn sans_langue_choisie_on_lit_celles_de_l_utilisateur_et_l_anglais() {
        let lues = textes(&["deu", "eng", "fra"]);
        let systeme = textes(&["fr-BE", "fr"]);
        assert_eq!(a_lire(None, &systeme, &lues).as_deref(), Ok("fra+eng"));
        assert_eq!(
            a_lire(None, &systeme, &textes(&["eng"])).as_deref(),
            Ok("eng")
        );
        assert_eq!(a_lire(None, &[], &textes(&["jpn"])).as_deref(), Ok("jpn"));
    }

    /// Une langue choisie que Tesseract n'a pas ne se lit pas dans une autre : le texte
    /// rendu serait plausible, et faux.
    #[test]
    fn une_langue_choisie_absente_se_dit() {
        assert_eq!(
            a_lire(Some("fr"), &[], &textes(&["eng", "fra"])).as_deref(),
            Ok("fra")
        );
        let erreur = a_lire(Some("fr"), &[], &textes(&["eng"])).unwrap_err();
        assert!(
            erreur.contains("français")
                && erreur.contains("tesseract-data-fra")
                && erreur.contains("eng"),
            "{erreur}"
        );
        assert_eq!(
            a_lire(None, &[], &[]),
            Err(tr().lecture.aucune_langue_de_tesseract.to_owned())
        );
    }

    const TSV: &str = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
        4\t1\t1\t1\t1\t0\t10\t20\t120\t22\t-1\t\n\
        5\t1\t1\t1\t1\t1\t10\t20\t50\t20\t96.1\tBonjour\n\
        5\t1\t1\t1\t1\t2\t70\t22\t60\t20\t95.0\tYves\n\
        5\t1\t1\t1\t2\t1\t10\t50\t40\t20\t91.0\tfin\n\
        5\t1\t2\t1\t1\t1\t300\t20\t40\t20\t91.0\t \n";

    #[test]
    fn les_mots_se_rangent_en_lignes_a_leur_place() {
        let lignes = lignes_du_tsv(TSV, 2.0);
        let dits: Vec<_> = lignes.iter().map(|l| l.texte.as_str()).collect();
        assert_eq!(dits, ["Bonjour Yves", "fin"]);
        assert_eq!(lignes[0].cadre, [5.0, 10.0, 60.0, 11.0]);
        assert_eq!(lignes[0].mots[1].cadre, [35.0, 11.0, 30.0, 10.0]);
    }
}
