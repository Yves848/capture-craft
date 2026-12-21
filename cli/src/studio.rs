use super::*;
use ccraft_coeur::studio::{self, Cle};
#[path = "../../commun/studio.rs"]
pub(crate) mod fichiers;
pub(crate) use fichiers as disque;
fn lancer_lot(args: &[String]) -> Result<(Value, u8), u8> {
    let [mode, nom, suite @ ..] = args else {
        return Err(2);
    };
    let mut reste = suite;
    let export = match mode.as_str() {
        "verifier" => false,
        "exporter" => true,
        _ => return Err(2),
    };
    if nom.starts_with("--") {
        return Err(2);
    }
    let (mut dossier, mut partiel) = (None, false);
    let (mut pages, mut formats, mut langues) = (vec![], vec![], vec![]);
    while !reste.is_empty() {
        match reste {
            [cle, suite @ ..] if cle == "--partiel" && export && !partiel => {
                partiel = true;
                reste = suite
            }
            [cle, v, suite @ ..] if !v.starts_with("--") => {
                match cle.as_str() {
                    "--page" => pages.push(v.parse::<u32>().map_err(|_| 2)?),
                    "--format" => formats.push(v.as_str()),
                    "--langue" => langues.push(v.as_str()),
                    "--sortie" if export && dossier.is_none() => dossier = Some(Path::new(v)),
                    _ => return Err(2),
                }
                reste = suite
            }
            _ => return Err(2),
        }
    }
    if export && dossier.is_none() {
        return Err(2);
    }
    let (p, racine) = fichiers::ouvrir(Path::new(nom)).map_err(|_| 1)?;
    let s = &p.actuel;
    let cles: Vec<Cle> = s
        .cles()
        .into_iter()
        .filter(|c| {
            (pages.is_empty() || pages.contains(&c.page))
                && (formats.is_empty() || formats.contains(&c.format.as_str()))
                && (langues.is_empty() || langues.contains(&c.langue.as_str()))
        })
        .collect();
    if cles.is_empty()
        || pages.iter().any(|&v| !cles.iter().any(|k| k.page == v))
        || formats.iter().any(|v| !cles.iter().any(|k| k.format == *v))
        || langues.iter().any(|v| !cles.iter().any(|k| k.langue == *v))
    {
        return Err(2);
    }
    let images = fichiers::charger_tout(s, &racine);
    let lot = fichiers::executer(s, &images, &cles, dossier, partiel, |_| Ok(()));
    let code = studio::code(&lot);
    Ok((
        json!({"format":"capture-craft/lot-studio","version":1,"commande":"studio","action":mode,
        "partiel":partiel,"visuels":lot,"code":code}),
        code,
    ))
}
pub(super) fn lancer(args: &[String]) -> ExitCode {
    let (j,code)=lancer_lot(args).unwrap_or_else(|code|{
        eprintln!("ccraft — {}",if code==2{"syntaxe ou sélection incorrecte"}else{"composition indisponible"});
        (json!({"format":"capture-craft/lot-studio","version":1,"commande":"studio","visuels":[],"code":code}),code)
    });
    println!("{j}");
    ExitCode::from(code)
}
