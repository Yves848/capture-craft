//! Prototype jetable de Capture-Craft — issue #2.
//!
//! Il répond à quatre questions, sur macOS et sur Windows 11 :
//!
//! 1. la sélection sur des écrans figés tient-elle sur deux écrans de densités différentes ?
//! 2. la capture par ScreenCaptureKit et par Windows Graphics Capture fonctionne-t-elle
//!    depuis Rust, et en combien de temps ?
//! 3. le glisser-déposer depuis une vignette fonctionne-t-il sous egui ?
//! 4. la saisie des accents par touches mortes fonctionne-t-elle dans un champ egui ?
//!
//! Rien ici n'est destiné à durer : voir `prototype/README.md`.

mod appli;
mod capture;
mod geometrie;
mod journal;
mod plateforme;
mod rapport;

use appli::{Appli, EcranFige, Mode};
use rapport::{Rapport, RapportEcran};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

const AIDE: &str = "\
ccraft-proto — prototype jetable de Capture-Craft

USAGE
    ccraft-proto [OPTIONS]            capture, sélection, vignette
    ccraft-proto diag [OPTIONS]       capture seule, sans fenêtre ; rapport sur la sortie

OPTIONS
    --mode fenetre|moniteur   comment poser les fenêtres de sélection
                              (défaut : fenetre sous macOS et Linux, moniteur sous Windows)
    --factice                 deux écrans inventés au lieu d'une vraie capture
                              (toujours le cas sous Linux)
    --sortie DOSSIER          où écrire les images et rapport.json
                              (défaut : ./ccraft-proto-sortie)
    -h, --help                cette aide
";

struct Options {
    diag: bool,
    factice: bool,
    mode: Mode,
    sortie: PathBuf,
}

fn lire_options() -> Result<Option<Options>, String> {
    let mut options = Options {
        diag: false,
        factice: !cfg!(any(target_os = "macos", target_os = "windows")),
        mode: if cfg!(target_os = "windows") { Mode::Moniteur } else { Mode::Fenetre },
        sortie: PathBuf::from("ccraft-proto-sortie"),
    };
    let mut arguments = std::env::args().skip(1);
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "-h" | "--help" => return Ok(None),
            "diag" => options.diag = true,
            "--factice" => options.factice = true,
            "--mode" => {
                options.mode = match arguments.next().as_deref() {
                    Some("fenetre") => Mode::Fenetre,
                    Some("moniteur") => Mode::Moniteur,
                    autre => return Err(format!("--mode attend fenetre ou moniteur, reçu {autre:?}")),
                }
            }
            "--sortie" => {
                options.sortie = PathBuf::from(arguments.next().ok_or("--sortie attend un dossier")?);
            }
            autre => return Err(format!("argument inconnu : {autre}")),
        }
    }
    Ok(Some(options))
}

fn enregistrer(chemin: &Path, image: &geometrie::ImageRvba) -> Result<(), String> {
    image::save_buffer(chemin, &image.octets, image.largeur, image.hauteur, image::ExtendedColorType::Rgba8)
        .map_err(|e| format!("écriture de {} : {e}", chemin.display()))
}

fn main() -> ExitCode {
    let depart = Instant::now();
    journal::installer();
    let options = match lire_options() {
        Ok(Some(o)) => o,
        Ok(None) => {
            print!("{AIDE}");
            return ExitCode::SUCCESS;
        }
        Err(e) => {
            eprintln!("erreur : {e}\n\n{AIDE}");
            return ExitCode::from(2);
        }
    };

    let mut rapport = Rapport {
        prototype: format!("ccraft-proto {}", env!("CARGO_PKG_VERSION")),
        systeme: std::env::consts::OS.into(),
        architecture: std::env::consts::ARCH.into(),
        realisation_de_capture: capture::nom_de_la_realisation(options.factice).into(),
        mode_des_fenetres: options.mode.nom().into(),
        // Avant toute capture : voir `plateforme::densite_par_ecran`.
        densite_du_processus: plateforme::densite_par_ecran(),
        ..Rapport::default()
    };
    if let Err(e) = std::fs::create_dir_all(&options.sortie) {
        eprintln!("erreur : création de {} : {e}", options.sortie.display());
        return ExitCode::FAILURE;
    }

    // Pas de capture sans autorisation : sans elle, le système rend une image plausible
    // et fausse plutôt qu'une erreur.
    let autorisation = capture::autorisation(options.factice);
    let accordee = autorisation.accordee;
    if !accordee {
        eprintln!("Capture impossible : {}", autorisation.detail);
    }
    rapport.autorisation = Some(autorisation);
    if !accordee {
        rapport.erreurs.push("capture non tentée : autorisation absente".into());
        return finir(&mut rapport, &options.sortie, ExitCode::from(3));
    }

    let debut_capture = Instant::now();
    let prises = match capture::capturer_tout(options.factice) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Capture impossible : {e}");
            rapport.erreurs.push(format!("capture : {e}"));
            return finir(&mut rapport, &options.sortie, ExitCode::FAILURE);
        }
    };
    rapport.capture_totale_ms = debut_capture.elapsed().as_secs_f64() * 1000.0;

    let mut figes = Vec::new();
    for prise in prises {
        let mut entree = RapportEcran {
            ecran: prise.ecran.clone(),
            capture_reussie: prise.image.is_ok(),
            erreur: prise.image.as_ref().err().cloned(),
            taille_pixels: None,
            duree_ms: prise.duree_ms,
            image_unie: None,
            fichier: None,
            details: prise.details,
        };
        if let Ok(image) = prise.image {
            entree.taille_pixels = Some([image.largeur, image.hauteur]);
            let unie = geometrie::est_unie(&image);
            entree.image_unie = Some(unie);
            if unie {
                rapport.erreurs.push(format!(
                    "écran {} : l'image capturée n'a qu'une couleur — capture probablement refusée en silence",
                    prise.ecran.rang
                ));
            }
            // L'enregistrement des écrans entiers est lent : on ne le fait qu'en
            // diagnostic, pour ne pas fausser le temps d'apparition de la sélection.
            if options.diag {
                let chemin = options.sortie.join(format!("ecran-{}.png", prise.ecran.rang));
                match enregistrer(&chemin, &image) {
                    Ok(()) => entree.fichier = Some(chemin.display().to_string()),
                    Err(e) => rapport.erreurs.push(e),
                }
            }
            figes.push(EcranFige::new(prise.ecran, image));
        }
        rapport.ecrans.push(entree);
    }

    if options.diag {
        let code = if figes.is_empty() { ExitCode::FAILURE } else { ExitCode::SUCCESS };
        return finir(&mut rapport, &options.sortie, code);
    }
    if figes.is_empty() {
        eprintln!("Aucun écran n'a pu être capturé : voir le rapport.");
        return finir(&mut rapport, &options.sortie, ExitCode::FAILURE);
    }

    // La vignette, fenêtre racine, se pose dans le coin bas-droit du premier écran quand
    // sa géométrie est connue ; sinon le système la place.
    let taille = [400.0_f32, 430.0];
    let mut racine = eframe::egui::ViewportBuilder::default()
        .with_title("ccraft-vignette")
        .with_inner_size(taille)
        .with_resizable(false)
        .with_always_on_top();
    if let (Some(o), Some(t)) = (figes[0].ecran.origine_points, figes[0].ecran.taille_points) {
        racine = racine.with_position([o[0] + t[0] - taille[0] - 32.0, o[1] + t[1] - taille[1] - 96.0]);
    }
    let reglages = eframe::NativeOptions { viewport: racine, ..Default::default() };
    let sortie = options.sortie.clone();
    let mode = options.mode;
    let resultat = eframe::run_native(
        "ccraft-proto",
        reglages,
        Box::new(move |_cc| Ok(Box::new(Appli::new(depart, sortie, mode, figes, rapport)))),
    );
    match resultat {
        Ok(()) => {
            // L'application a écrit son rapport au fil de l'eau : on le montre.
            match std::fs::read_to_string(options.sortie.join("rapport.json")) {
                Ok(json) => println!("{json}"),
                Err(e) => eprintln!("rapport illisible : {e}"),
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("L'interface n'a pas pu démarrer : {e}");
            ExitCode::FAILURE
        }
    }
}

fn finir(rapport: &mut Rapport, sortie: &Path, code: ExitCode) -> ExitCode {
    if let Err(e) = rapport.ecrire(sortie) {
        eprintln!("rapport non écrit : {e}");
    }
    println!("{}", rapport.en_json());
    code
}
