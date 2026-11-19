//! `ccraft` — la ligne de commande de Capture-Craft.
//!
//! Elle rend ce que promet la spécification (§ 4.1, « Piloter ») : le chemin du fichier
//! produit, une description en JSON sur la sortie standard, et un code de retour. Elle ne
//! capture pas encore : capturer demandera l'application, qui n'existe pas.
//!
//! Codes de retour : 0 réussi ; 1 refusé — document, image ou fichier ; 2 mal appelée.

use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

use ccraft_coeur::{Configuration, Document, aplatir_avec, empreinte_sha256, encoder_png};
use serde_json::{Value, json};

const AIDE: &str = "\
ccraft — Capture-Craft en ligne de commande

USAGE
    ccraft nouveau IMAGE.png [--sortie DOCUMENT.json] [--ecraser]
        Écrit un document sans annotation pour cette image. Par défaut, le document
        est rangé à côté d'elle, sous le même nom, en .json.

    ccraft rendre DOCUMENT.json --sortie IMAGE.png [--filigrane CONFIGURATION.json]
                  [--ecraser]
        Aplatit le document sur son image d'origine et écrit l'image obtenue. Refuse
        si l'image d'origine n'est plus celle que le document a annotée.
        --filigrane pose sur l'image le filigrane d'un fichier de configuration de
        Capture-Craft, qu'il y soit demandé à l'enregistrement ou non : le demander
        ici suffit.

    ccraft --version | --aide

Sur la sortie standard, une description en JSON de ce qui a été produit ; sur
l'erreur standard, les refus et les avertissements.

CODES DE RETOUR
    0  réussi    1  refusé : document, image ou fichier    2  mal appelée
";

/// Un échec, et le code de retour qui lui correspond.
enum Echec {
    Usage(String),
    Refus(String),
}

impl<E: std::fmt::Display> From<E> for Echec {
    fn from(e: E) -> Self {
        Echec::Refus(e.to_string())
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match executer(&arguments) {
        Ok(Some(description)) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&description).expect("du JSON s'écrit")
            );
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(Echec::Refus(message)) => {
            eprintln!("ccraft : {message}");
            ExitCode::from(1)
        }
        Err(Echec::Usage(message)) => {
            eprintln!("ccraft : {message}\n\n{AIDE}");
            ExitCode::from(2)
        }
    }
}

/// Les arguments d'une sous-commande : un chemin, et des options.
struct Arguments {
    chemin: PathBuf,
    sortie: Option<PathBuf>,
    filigrane: Option<PathBuf>,
    ecraser: bool,
}

fn lire_arguments(commande: &str, suite: &[String]) -> Result<Arguments, Echec> {
    let mut chemin = None;
    let mut sortie = None;
    let mut filigrane = None;
    let mut ecraser = false;
    let mut suite = suite.iter();
    while let Some(argument) = suite.next() {
        match argument.as_str() {
            option @ ("--sortie" | "--filigrane") => {
                if option == "--filigrane" && commande != "rendre" {
                    return Err(Echec::Usage(format!(
                        "option inconnue pour « {commande} » : {option}"
                    )));
                }
                let valeur = suite
                    .next()
                    .ok_or_else(|| Echec::Usage(format!("{option} attend un chemin")))?;
                let place = if option == "--sortie" {
                    &mut sortie
                } else {
                    &mut filigrane
                };
                if place.replace(PathBuf::from(valeur)).is_some() {
                    return Err(Echec::Usage(format!("{option} donné deux fois")));
                }
            }
            "--ecraser" => ecraser = true,
            option if option.starts_with('-') => {
                return Err(Echec::Usage(format!(
                    "option inconnue pour « {commande} » : {option}"
                )));
            }
            valeur => {
                if chemin.replace(PathBuf::from(valeur)).is_some() {
                    return Err(Echec::Usage(format!(
                        "« {commande} » prend un seul fichier"
                    )));
                }
            }
        }
    }
    let chemin = chemin.ok_or_else(|| Echec::Usage(format!("« {commande} » attend un fichier")))?;
    Ok(Arguments {
        chemin,
        sortie,
        filigrane,
        ecraser,
    })
}

fn executer(arguments: &[String]) -> Result<Option<Value>, Echec> {
    let Some((commande, suite)) = arguments.split_first() else {
        return Err(Echec::Usage("aucune commande".into()));
    };
    match commande.as_str() {
        "-h" | "--aide" | "--help" | "aide" => {
            print!("{AIDE}");
            Ok(None)
        }
        "-V" | "--version" => {
            println!("ccraft {}", env!("CARGO_PKG_VERSION"));
            Ok(None)
        }
        "nouveau" => nouveau(lire_arguments(commande, suite)?).map(Some),
        "rendre" => rendre(lire_arguments(commande, suite)?).map(Some),
        autre => Err(Echec::Usage(format!("commande inconnue : {autre}"))),
    }
}

fn lire(chemin: &Path) -> Result<Vec<u8>, Echec> {
    fs::read(chemin).map_err(|e| Echec::Refus(format!("{} : {e}", chemin.display())))
}

fn absolu(chemin: &Path) -> Result<PathBuf, Echec> {
    fs::canonicalize(chemin).map_err(|e| Echec::Refus(format!("{} : {e}", chemin.display())))
}

/// Le chemin absolu d'un fichier qui n'existe peut-être pas encore : son dossier, lui,
/// doit exister.
fn absolu_a_venir(chemin: &Path) -> Result<PathBuf, Echec> {
    let nom = chemin
        .file_name()
        .ok_or_else(|| Echec::Usage(format!("{} ne nomme pas un fichier", chemin.display())))?;
    let dossier = match chemin.parent() {
        Some(d) if !d.as_os_str().is_empty() => d,
        _ => Path::new("."),
    };
    Ok(absolu(dossier)?.join(nom))
}

/// Deux chemins désignent-ils le même fichier ? Comparer les chemins ne suffit pas : sous
/// macOS et sous Windows, le système de fichiers ignore la casse par défaut, et
/// `Capture.PNG` y est `capture.png`. On compare donc aussi l'identité des fichiers, quand
/// les deux existent.
fn meme_fichier(a: &Path, b: &Path) -> bool {
    a == b || same_file::is_same_file(a, b).unwrap_or(false)
}

/// Un chemin tel qu'il s'écrit dans le JSON. Refusé s'il n'est pas de l'UTF-8 : écrit
/// approximativement, il désignerait un autre fichier — et ce refus vient avant toute
/// écriture, pas après.
fn en_texte(chemin: &Path) -> Result<String, Echec> {
    chemin.to_str().map(str::to_owned).ok_or_else(|| {
        Echec::Refus(format!(
            "{} : chemin qui n'est pas de l'UTF-8",
            chemin.to_string_lossy()
        ))
    })
}

/// Écrit un fichier en entier ou pas du tout : dans un fichier voisin, renommé une fois
/// complet. Un fichier tronqué par une écriture interrompue serait une image ou un document
/// plausible et faux.
fn ecrire(chemin: &Path, octets: &[u8], ecraser: bool) -> Result<(), Echec> {
    if !ecraser && chemin.exists() {
        return Err(Echec::Refus(format!(
            "{} existe déjà : --ecraser pour le remplacer",
            chemin.display()
        )));
    }
    let nom = chemin
        .file_name()
        .expect("un chemin absolu à venir a un nom")
        .to_string_lossy();
    let provisoire = chemin.with_file_name(format!(".{nom}.ccraft-{}", std::process::id()));
    let resultat = (|| {
        let mut fichier = fs::File::create(&provisoire)?;
        fichier.write_all(octets)?;
        fichier.sync_all()?;
        fs::rename(&provisoire, chemin)
    })();
    if let Err(e) = resultat {
        let _ = fs::remove_file(&provisoire);
        return Err(Echec::Refus(format!("{} : {e}", chemin.display())));
    }
    Ok(())
}

/// Le chemin de `cible` vu depuis le dossier `depuis`, séparé par des `/` — la forme que
/// le document exige, la même sur tous les systèmes.
fn chemin_relatif(cible: &Path, depuis: &Path) -> Result<String, Echec> {
    let cible: Vec<Component> = cible.components().collect();
    let depuis: Vec<Component> = depuis.components().collect();
    if cible.first() != depuis.first() {
        return Err(Echec::Refus(
            "l'image et le document ne sont pas sur le même volume : le document ne peut pas \
             désigner l'image par un chemin relatif"
                .into(),
        ));
    }
    let commun = cible
        .iter()
        .zip(&depuis)
        .take_while(|(a, b)| a == b)
        .count();
    let mut parties: Vec<String> = vec!["..".into(); depuis.len() - commun];
    for partie in &cible[commun..] {
        let texte = partie.as_os_str().to_str().ok_or_else(|| {
            Echec::Refus(format!(
                "le nom « {} » n'est pas de l'UTF-8",
                partie.as_os_str().to_string_lossy()
            ))
        })?;
        parties.push(texte.to_owned());
    }
    Ok(parties.join("/"))
}

fn nouveau(arguments: Arguments) -> Result<Value, Echec> {
    let image = absolu(&arguments.chemin)?;
    let document = match &arguments.sortie {
        Some(sortie) => absolu_a_venir(sortie)?,
        None => image.with_extension("json"),
    };
    if meme_fichier(&document, &image) {
        return Err(Echec::Refus(format!(
            "{} : le document remplacerait l'image",
            image.display()
        )));
    }
    let fichier = en_texte(&document)?;
    let dossier = document.parent().expect("un chemin absolu a un dossier");
    let octets = lire(&image)?;
    let (contenu, avertissements) = Document::nouveau(&chemin_relatif(&image, dossier)?, &octets)?;
    ecrire(&document, contenu.ecrire().as_bytes(), arguments.ecraser)?;
    let avertissements = signaler(&avertissements);
    Ok(json!({
        "commande": "nouveau",
        "fichier": fichier,
        "origine": contenu.origine,
        "avertissements": avertissements,
    }))
}

fn rendre(arguments: Arguments) -> Result<Value, Echec> {
    let sortie = arguments
        .sortie
        .as_deref()
        .ok_or_else(|| Echec::Usage("« rendre » attend --sortie IMAGE.png".into()))?;
    let chemin_document = absolu(&arguments.chemin)?;
    let texte = fs::read_to_string(&chemin_document)
        .map_err(|e| Echec::Refus(format!("{} : {e}", chemin_document.display())))?;
    let document = Document::lire(&texte)
        .map_err(|e| Echec::Refus(format!("{} : {e}", chemin_document.display())))?;

    let dossier = chemin_document
        .parent()
        .expect("un chemin absolu a un dossier");
    let origine = absolu(&dossier.join(&document.origine.fichier))?;
    let sortie = absolu_a_venir(sortie)?;
    // Même avec --ecraser : l'image d'origine est ce que les masques recouvrent, et le
    // document ne se rendrait plus jamais ; le document lui-même serait perdu.
    let sur_l_origine = meme_fichier(&sortie, &origine);
    if sur_l_origine || meme_fichier(&sortie, &chemin_document) {
        return Err(Echec::Refus(format!(
            "{} : l'image aplatie remplacerait {}",
            sortie.display(),
            if sur_l_origine {
                "l'image d'origine du document"
            } else {
                "le document"
            }
        )));
    }

    // Le filigrane se lit et se vérifie avant tout rendu : un filigrane qui ne se dessine
    // pas refuse le rendu, plutôt que de rendre une image sans lui.
    let filigrane = match &arguments.filigrane {
        Some(chemin) => {
            let chemin = absolu(chemin)?;
            let texte = fs::read_to_string(&chemin)
                .map_err(|e| Echec::Refus(format!("{} : {e}", chemin.display())))?;
            let configuration = Configuration::lire(&texte)
                .map_err(|e| Echec::Refus(format!("{} : {e}", chemin.display())))?;
            let dessin = &configuration.filigrane.dessin;
            if dessin.est_vide() {
                return Err(Echec::Refus(format!(
                    "{} : le filigrane n'a ni texte ni logo, il n'y a rien à poser",
                    chemin.display()
                )));
            }
            Some((en_texte(&chemin)?, dessin.preparer()?))
        }
        None => None,
    };

    let (fichier, fichier_document) = (en_texte(&sortie)?, en_texte(&chemin_document)?);
    // Le filigrane se pose sur la capture, sous le cadre (ADR 0020).
    let aplatie = aplatir_avec(
        &document,
        &lire(&origine)?,
        filigrane.as_ref().map(|(_, pret)| pret),
    )?;
    let image = aplatie.image;
    let png = encoder_png(&image)?;
    ecrire(&sortie, &png, arguments.ecraser)?;
    let avertissements = signaler(&aplatie.avertissements);
    Ok(json!({
        "commande": "rendre",
        "fichier": fichier,
        "largeur": image.largeur(),
        "hauteur": image.hauteur(),
        "sha256": empreinte_sha256(&png),
        "document": fichier_document,
        "filigrane": filigrane.as_ref().map(|(chemin, _)| chemin),
        "annotations": document.annotations.len(),
        "masques": document.annotations.iter().filter(|a| a.est_un_masque()).count(),
        "avertissements": avertissements,
    }))
}

/// Un avertissement se dit deux fois : dans le JSON, pour un script, et sur l'erreur
/// standard, pour qui regarde.
fn signaler<A: std::fmt::Display>(avertissements: &[A]) -> Vec<String> {
    avertissements
        .iter()
        .map(|a| {
            eprintln!("ccraft : avertissement : {a}");
            a.to_string()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relatif(cible: &str, depuis: &str) -> String {
        chemin_relatif(Path::new(cible), Path::new(depuis))
            .ok()
            .unwrap()
    }

    #[test]
    fn le_chemin_relatif_descend_et_remonte() {
        assert_eq!(relatif("/a/b/image.png", "/a/b"), "image.png");
        assert_eq!(relatif("/a/b/c/image.png", "/a/b"), "c/image.png");
        assert_eq!(relatif("/a/image.png", "/a/b/c"), "../../image.png");
        assert_eq!(relatif("/a/x/image.png", "/a/b"), "../x/image.png");
        assert_eq!(relatif("/image.png", "/"), "image.png");
    }
}
