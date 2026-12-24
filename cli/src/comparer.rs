//! Comparaison hors écran. Aucun mode d'écriture sur les entrées, y
//! compris sur les références approuvées par l'interface.

use super::*;
use ccraft_coeur::comparaison::{self, Calage, Reference, Regle, Regles, Verdict, Zone};

#[derive(Default)]
struct Options {
    chemins: Vec<PathBuf>,
    regles: Regles,
    reference: Option<PathBuf>,
    rapport: Option<PathBuf>,
    filigrane: Option<PathBuf>,
}

pub(super) fn regles(args: &[String]) -> Result<Regles, Echec> {
    let mut parametres = vec!["a".to_owned(), "b".to_owned()];
    parametres.extend_from_slice(args);
    let o = options(&parametres)?;
    if o.filigrane.is_some() || o.reference.is_some() || o.rapport.is_some() {
        return Err(Echec::Usage("option de comparaison invalide".into()));
    }
    Ok(o.regles)
}

fn options(args: &[String]) -> Result<Options, Echec> {
    let mut o = Options::default();
    let mut args = args.iter();
    let mut seuil = false;
    let mut calage = false;
    while let Some(a) = args.next() {
        let mut valeur = || {
            args.next()
                .filter(|v| !v.starts_with("--"))
                .ok_or_else(|| Echec::Usage(format!("{a} attend une valeur")))
        };
        match a.as_str() {
            "--reference" if o.reference.is_none() => o.reference = Some(valeur()?.into()),
            "--rapport" if o.rapport.is_none() => o.rapport = Some(valeur()?.into()),
            "--filigrane" if o.filigrane.is_none() => o.filigrane = Some(valeur()?.into()),
            "--seuil" if !seuil => {
                seuil = true;
                o.regles.seuil_pourcent = valeur()?
                    .replace(',', ".")
                    .parse::<f64>()
                    .ok()
                    .filter(|s| (0.0..=100.0).contains(s))
                    .ok_or_else(|| {
                        Echec::Usage("--seuil attend un pourcentage entre 0 et 100".into())
                    })?;
            }
            "--strict" | "--ignorer" | "--standard" => {
                let z = lire_zone(valeur()?)?;
                let regle = match a.as_str() {
                    "--strict" => Regle::Stricte,
                    "--ignorer" => Regle::Ignoree,
                    _ => Regle::Standard,
                };
                o.regles.zones.push(Zone {
                    regle,
                    cadre: RectPx {
                        x: z.x,
                        y: z.y,
                        largeur: z.largeur,
                        hauteur: z.hauteur,
                    },
                });
            }
            "--aligner" if !calage => {
                calage = true;
                let v = valeur()?;
                o.regles.calage = match v.as_str() {
                    "auto" => Calage::Automatique,
                    "aucun" => Calage::Aucun,
                    _ => {
                        let decalage = v
                            .split_once(',')
                            .and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?)));
                        let (dx, dy) = decalage.ok_or_else(|| {
                            Echec::Usage("--aligner attend auto, aucun ou DX,DY".into())
                        })?;
                        Calage::Manuel { dx, dy }
                    }
                };
            }
            _ if a.starts_with('-') => {
                return Err(Echec::Usage(format!(
                    "option inconnue ou répétée pour comparer : {a}"
                )));
            }
            _ => o.chemins.push(a.into()),
        }
    }
    if o.chemins.len() != 2 {
        return Err(Echec::Usage(
            "comparer attend deux images ou documents".into(),
        ));
    }
    if o.reference.is_some() && (calage || seuil || !o.regles.zones.is_empty()) {
        return Err(Echec::Usage(
            "les règles d’une référence ne peuvent pas être remplacées".into(),
        ));
    }
    Ok(o)
}

pub(super) fn image(chemin: &Path, filigrane: Option<&FiligranePret>) -> Result<ImageRvba, Echec> {
    let fichier = absolu(chemin)?;
    if !fichier
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
        && fichier
            .components()
            .any(|c| c.as_os_str().eq_ignore_ascii_case(".originaux"))
    {
        return Err(Echec::Refus(
            "original de la bibliothèque refusé, donne le document".into(),
        ));
    }
    // Une entrée invalide peut contenir des données sensibles. Ne pas
    // recopier un diagnostic du décodeur dans le journal d'une CI.
    let rendue = image_d_etape(&fichier, filigrane).map_err(|_| {
        Echec::Refus(
            "entrée illisible ou original non protégé, donne le document ou un PNG autonome".into(),
        )
    })?;
    Ok(decoder_png(&rendue.png)?.image)
}

fn executer(options: Options) -> Result<(Value, u8), Echec> {
    let marque = lire_filigrane(options.filigrane.as_deref())
        .map_err(|_| Echec::Refus("configuration du filigrane illisible".into()))?;
    let filigrane = marque.as_ref().map(|(_, f)| f);
    let a = image(&options.chemins[0], filigrane)?;
    let b = image(&options.chemins[1], filigrane)?;
    let regles = match options.reference {
        None => options.regles,
        Some(p) => Reference::lire(&fs::read_to_string(p)?, &a)?.regles,
    };
    let bilan = match comparaison::comparer(&a, &b, &regles) {
        Ok(bilan) => bilan,
        Err(e) => {
            eprintln!("ccraft : {e}");
            return Ok((
                json!({"commande":"comparer","verdict":"impossible","motif":e,
                "avant":comparaison::dimensions(&a),"apres":comparaison::dimensions(&b),
                "seuil_pourcent":regles.seuil_pourcent}),
                1,
            ));
        }
    };
    let code = if bilan.verdict == Verdict::Regression {
        3
    } else {
        0
    };
    let mut json = serde_json::to_value(&bilan)?;
    json["commande"] = json!("comparer");
    json["nombre_regions"] = json!(bilan.regions.len());
    json["zones"] = json!(regles.zones);
    if let Some(p) = options.rapport {
        let fichier = absolu_a_venir(&p)?;
        let nom = en_texte(&fichier)?;
        if !fichier
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("png"))
        {
            return Err(Echec::Usage("--rapport attend un fichier PNG".into()));
        }
        let pixels = comparaison::rapport(&a, &b, &regles, &bilan, false)?;
        let png = encoder_png(&pixels)?;
        // Création exclusive, y compris si un lien ou une autre commande
        // occupe le nom après l'analyse. Aucune option de remplacement.
        let mut f = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&fichier)?;
        if let Err(e) = f.write_all(&png).and_then(|_| crate::disque::forcer(&f)) {
            drop(f);
            let _ = fs::remove_file(&fichier);
            return Err(e.into());
        }
        json["rapport"] = json!(nom);
    }
    Ok((json, code))
}

pub(super) fn lancer(args: &[String]) -> ExitCode {
    let (resultat, code) = match options(args).and_then(executer) {
        Ok(r) => r,
        Err(Echec::Usage(e)) => {
            eprintln!("ccraft : {e}\n\n{AIDE}");
            (
                json!({"commande":"comparer","verdict":"impossible","motif":"appel_invalide"}),
                2,
            )
        }
        Err(Echec::Refus(e)) => {
            eprintln!("ccraft : {e}");
            (
                json!({"commande":"comparer","verdict":"impossible","motif":"entree_ou_sortie"}),
                1,
            )
        }
    };
    println!("{resultat}");
    ExitCode::from(code)
}
