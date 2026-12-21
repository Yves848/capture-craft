//! Les vues sont numérotées. Aucun chemin ou diagnostic de décodage
//! n'est reproduit dans le JSON d'une intégration continue.
use super::*;
use ccraft_coeur::mesures::{Contexte, Observation, Projet, Revue, Systeme, identifiant};
struct Vue<'a> {
    chemin: &'a str,
    contexte: Contexte,
    auto: bool,
}
fn observation(nom: &str) -> Option<Observation> {
    let f = fs::canonicalize(nom).ok()?;
    if f.components()
        .any(|c| c.as_os_str().eq_ignore_ascii_case(".originaux"))
        || !f.extension()?.eq_ignore_ascii_case("json")
    {
        return None;
    }
    let d = Document::lire(&fs::read_to_string(&f).ok()?).ok()?;
    let png = fs::read(f.parent()?.join(&d.origine.fichier)).ok()?;
    Observation::nouvelle(&d, &OrigineChargee::charger(&d.origine, &png).ok()?).ok()
}
fn options(args: &[String]) -> Option<(&str, Vec<Vue<'_>>, Option<&str>)> {
    let (regles, mut suite) = args.split_first()?;
    if regles.starts_with('-') {
        return None;
    }
    let mut vues: Vec<Vue> = vec![];
    let mut sortie = None;
    while !suite.is_empty() {
        match suite {
            [cle, systeme, k, chemin, reste @ ..]
                if cle == "--vue" && !chemin.starts_with("--") =>
            {
                let systeme = match systeme.as_str() {
                    "macos" => Some(Systeme::Macos),
                    "linux" => Some(Systeme::Linux),
                    "windows" => Some(Systeme::Windows),
                    "?" => None,
                    _ => return None,
                };
                let echelle = match k.as_str() {
                    "auto" | "?" => None,
                    _ => Some(
                        k.parse::<f64>()
                            .ok()
                            .filter(|v| (0.01..=100.).contains(v))?,
                    ),
                };
                vues.push(Vue {
                    chemin,
                    auto: k == "auto",
                    contexte: Contexte {
                        systeme,
                        echelle,
                        ..Default::default()
                    },
                });
                suite = reste;
            }
            [cle, v, reste @ ..] if !v.starts_with("--") => {
                match cle.as_str() {
                    "--rapport" if sortie.is_none() => sortie = Some(v.as_str()),
                    "--theme" if identifiant(v) && vues.last()?.contexte.theme.is_none() => {
                        vues.last_mut()?.contexte.theme = Some(v.clone())
                    }
                    "--etat" if identifiant(v) && vues.last()?.contexte.etat.is_none() => {
                        vues.last_mut()?.contexte.etat = Some(v.clone())
                    }
                    "--decaler" if vues.last()?.contexte.decalage == [0, 0] => {
                        let (x, y) = v.split_once(',')?;
                        vues.last_mut()?.contexte.decalage = [x.parse().ok()?, y.parse().ok()?];
                    }
                    _ => return None,
                }
                suite = reste
            }
            _ => return None,
        }
    }
    (!vues.is_empty()).then_some((regles, vues, sortie))
}
fn rapport(dossier: &str, revues: &[Revue], json: &Value) -> Option<()> {
    let mut fichiers = vec![(
        "revue.json".to_owned(),
        serde_json::to_vec_pretty(json).ok()?,
    )];
    let mut total = 0usize;
    for r in revues {
        for (i, s) in r.resultats.iter().enumerate() {
            let png = encoder_png(&s.schema(r.contexte.systeme)?).ok()?;
            total = total.checked_add(png.len())?;
            if total > 128 * 1024 * 1024 {
                return None;
            }
            fichiers.push((format!("vue-{:02}-{:03}.png", r.source, i + 1), png))
        }
    }
    let sortie = absolu_a_venir(Path::new(dossier)).ok()?;
    ecrire_le_dossier(
        &sortie,
        &fichiers
            .iter()
            .map(|(n, v)| (n.as_str(), v.as_slice()))
            .collect::<Vec<_>>(),
    )
    .ok()
}
fn executer(args: &[String]) -> Result<(Value, u8), u8> {
    let (f, vues, sortie) = options(args).ok_or(2)?;
    let p = Projet::lire(&fs::read_to_string(f).map_err(|_| 1)?).ok_or(1)?;
    let mut revues = vec![];
    for (i, mut v) in vues.into_iter().enumerate() {
        let o = observation(v.chemin);
        if v.auto
            && let (Some(s), Some(d)) = (
                v.contexte.systeme,
                o.as_ref().and_then(|o| o.image().densite()),
            )
        {
            v.contexte.echelle = s.facteur(d);
        }
        revues.push(p.verifier(i + 1, o.as_ref(), v.contexte).ok_or(1)?);
    }
    let mut code = if revues.iter().any(|r| r.code() == 1) {
        1
    } else if revues.iter().any(|r| r.code() == 3) {
        3
    } else {
        0
    };
    let mut j = json!({"format":"capture-craft/inspection","version":1,"commande":"inspecter","vues":revues,"code":code});
    if let Some(d) = sortie
        && rapport(d, &revues, &j).is_none()
    {
        eprintln!("ccraft — impossible d’écrire le dossier de revue");
        code = 1;
        j["code"] = json!(1);
        j["rapport"] = json!("impossible");
    }
    Ok((j, code))
}
pub(super) fn lancer(args: &[String]) -> ExitCode {
    let (j,code)=executer(args).unwrap_or_else(|code|{
        eprintln!("ccraft — {}",if code==2{"syntaxe d’inspection incorrecte"}else{"règles ou contexte non valides"});
        (json!({"format":"capture-craft/inspection","version":1,"commande":"inspecter","vues":[],"code":code}),code)
    });
    println!("{j}");
    ExitCode::from(code)
}
