//! Le rapport ne reproduit ni les valeurs reconnues ni les chemins privés.
use super::*;
use ccraft_coeur::extraction::*;
#[path = "../../commun/extraction.rs"]
mod disque;
#[path = "../../commun/tesseract.rs"]
mod tesseract;
use disque::Sortie;

fn preparer(args: &[String]) -> Result<(Value, u8), u8> {
    let [action, reste @ ..] = args else {
        return Err(2);
    };
    let export = match action.as_str() {
        "verifier" => false,
        "exporter" => true,
        _ => return Err(2),
    };
    let mut args = reste.iter();
    let mut sources = vec![];
    let (mut modele, mut mode, mut sortie, mut langue, mut format) = (None, None, None, None, None);
    while let Some(c) = args.next() {
        if !c.starts_with("--") {
            let p = PathBuf::from(c);
            if p.is_dir() {
                sources.extend(disque::dossier(&p).map_err(|_| 1)?)
            } else {
                sources.push(p)
            }
            continue;
        }
        let v = args
            .next()
            .filter(|v| !v.starts_with("--") && !v.is_empty())
            .ok_or(2)?;
        match c.as_str() {
            "--sortie" if export && sortie.is_none() => sortie = Some(Path::new(v)),
            "--modele" if modele.is_none() && mode.is_none() => {
                modele = Some(Modele::lire(&fs::read_to_string(v).map_err(|_| 1)?).ok_or(1)?);
                mode = Some(Mode::Modele);
            }
            "--mode" if mode.is_none() => {
                mode = Some(match v.as_str() {
                    "texte" => Mode::Texte,
                    "tableau" => Mode::Tableau,
                    "code" => Mode::Code,
                    "journaux" => Mode::Journaux,
                    "donnees" => Mode::Donnees,
                    _ => return Err(2),
                })
            }
            "--langue"
                if langue.is_none()
                    && v.len() <= 8
                    && v.bytes().all(|c| c.is_ascii_alphabetic()) =>
            {
                langue = Some(v.as_str())
            }
            "--format" if format.is_none() => {
                format = Some(
                    Sortie::TOUTES
                        .into_iter()
                        .find(|f| f.extension() == v)
                        .ok_or(2)?,
                )
            }
            _ => return Err(2),
        }
    }
    if sources.is_empty() || sources.len() > 1000 || export != sortie.is_some() {
        return Err(2);
    }
    let mode = mode.unwrap_or_default();
    let format = format.unwrap_or(Sortie::Json);
    let lang = tesseract::donnees_de(langue.unwrap_or("en"));
    let modele = modele.unwrap_or_default();
    let mut bilan = vec![];
    let mut tout = Grille::default();
    let mut vus = std::collections::BTreeSet::new();
    let mut signatures = vec![];
    let mut valeurs = std::collections::BTreeSet::new();
    let mut pret = true;
    for (i, p) in sources.iter().enumerate() {
        let mut alertes = vec![];
        let essai = (|| {
            let s = disque::charger(p).map_err(|_| "source")?;
            if !vus.insert(s.empreinte.clone()) {
                return Err("doublon");
            }
            let png = encoder_png(&s.image).map_err(|_| "source")?;
            let tsv = tesseract::executer(&["stdin", "stdout", "-l", lang, "tsv"], &png).map_err(
                |e| {
                    if e.kind() == std::io::ErrorKind::NotFound {
                        "tesseract_absent"
                    } else {
                        "echec_ocr"
                    }
                },
            )?;
            let lignes = tesseract::lignes_du_tsv(&String::from_utf8_lossy(&tsv), 1.);
            let page = Page::lire(&s, lignes);
            let g = page.extraire(mode, &modele);
            if g.lignes.is_empty()
                || g.lignes
                    .iter()
                    .flatten()
                    .all(|c| c.valeur.is_empty() && c.alerte.is_none())
            {
                return Err("vide");
            }
            for (l, c, a) in g.alertes() {
                alertes.push(json!({"ligne":l+1,"colonne":c+1,"motif":a}));
            }
            if mode == Mode::Modele && !valeurs.insert(g.texte()) {
                return Err("doublon");
            }
            if !alertes.is_empty() {
                return Err("relecture");
            }
            if !tout.ajouter(&g) {
                return Err("colonnes");
            }
            signatures.push((p, s.empreinte));
            Ok(g.lignes.len())
        })();
        pret &= essai.is_ok();
        bilan.push(json!({"source":i+1,"etat":essai.err().unwrap_or("pret"),"lignes":essai.unwrap_or(0),"alertes":alertes}));
    }
    let mut etat = if pret { "pret" } else { "relecture" };
    if pret {
        let code = if mode == Mode::Code {
            langage(&tout.texte())
        } else {
            ""
        };
        match disque::encoder(&tout, format, mode, code) {
            Err(_) => etat = "encodage",
            Ok(octets) => {
                if signatures
                    .iter()
                    .any(|(p, s)| !disque::charger(p).is_ok_and(|v| v.empreinte == *s))
                {
                    etat = "source_modifiee";
                } else if let Some(f) = sortie {
                    etat = if studio::disque::ecrire(f, &octets).is_ok() {
                        "ecrit"
                    } else {
                        "destination"
                    };
                }
            }
        }
    }
    let code = u8::from(!matches!(etat, "pret" | "ecrit"));
    Ok((
        json!({"format":"capture-craft/lot-extraction","version":1,"commande":"extraire","action":action,"sortie":format.nom(),"sources":bilan,"etat":etat,"code":code}),
        code,
    ))
}
pub(super) fn lancer(args: &[String]) -> ExitCode {
    let (rapport, code) = preparer(args).unwrap_or_else(|code| {
        (
            json!({"commande":"extraire","code":code,"etat":if code==2{"syntaxe"}else{"entree"}}),
            code,
        )
    });
    println!("{rapport}");
    ExitCode::from(code)
}
