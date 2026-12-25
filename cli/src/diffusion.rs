use super::*;
use crate::extraire::disque::charger;
use ccraft_coeur::diffusion::*;
use std::collections::{BTreeMap, BTreeSet};
#[path = "../../commun/diffusion.rs"]
mod disque;
use disque::{Destination, Image};

struct Options<'a> {
    commande: &'a str,
    fichiers: Vec<&'a str>,
    valeurs: BTreeMap<&'a str, &'a str>,
}
fn lire(args: &[String]) -> Option<Options<'_>> {
    let mut a = args.iter().map(String::as_str);
    let commande = a.next()?;
    let (n, admis) = match commande {
        "deposer" => (2, "nom texte style confirmer details"),
        "ticket" => (
            2,
            "nom texte style confirmer details cible complement anglais",
        ),
        "examiner" => (3, "details ocr"),
        "actualiser" => (
            3,
            "choix rattacher nom style ancien nouveau texte confirmer details",
        ),
        "historique" => (1, "details"),
        "annuler" => (2, "confirmer details"),
        _ => return None,
    };
    let mut o = Options {
        commande,
        fichiers: vec![],
        valeurs: BTreeMap::new(),
    };
    while let Some(s) = a.next() {
        if let Some(k) = s.strip_prefix("--") {
            if !admis.split_whitespace().any(|t| t == k) {
                return None;
            }
            let v = if matches!(k, "details" | "anglais" | "complement") {
                ""
            } else {
                a.next().filter(|v| !v.is_empty() && !v.starts_with("--"))?
            };
            if o.valeurs.insert(k, v).is_some() {
                return None;
            }
        } else {
            o.fichiers.push(s)
        }
    }
    let requis = match commande {
        "deposer" => "texte",
        "ticket" => "texte cible",
        "actualiser" => "choix",
        _ => "",
    };
    (o.fichiers.len() == n
        && requis.split_whitespace().all(|k| o.valeurs.contains_key(k))
        && o.valeurs.contains_key("ancien") == o.valeurs.contains_key("nouveau"))
    .then_some(o)
}
fn numeros(s: &str, n: usize) -> Bilan<BTreeSet<usize>> {
    let mut v = BTreeSet::new();
    if !s.is_empty() {
        for t in s.split(',') {
            let i = t.parse::<usize>().map_err(|_| Refus::Choix)?;
            if i == 0 || i > n || !v.insert(i) {
                return Err(Refus::Choix);
            }
        }
    }
    Ok(v)
}
fn ocr(im: &Image, lang: &str) -> Bilan<Vec<ccraft_coeur::LigneLue>> {
    if !lang.chars().all(|c| c.is_ascii_alphabetic() || c == '+') || lang.len() > 64 {
        return Err(Refus::Choix);
    }
    let png = encoder_png(&im.pixels).map_err(|_| Refus::Source)?;
    let tsv = crate::extraire::tesseract::executer(&["stdin", "stdout", "-l", lang, "tsv"], &png)
        .map_err(|_| Refus::Source)?;
    Ok(crate::extraire::tesseract::lignes_du_tsv(
        &String::from_utf8_lossy(&tsv),
        1.,
    ))
}
/// Un refus, et les usages qu'il vise quand le lot en compte plusieurs.
struct Echec {
    refus: Refus,
    usages: Vec<usize>,
}
impl From<Refus> for Echec {
    fn from(refus: Refus) -> Self {
        Self {
            refus,
            usages: vec![],
        }
    }
}
fn traiter(o: Options<'_>) -> Result<Value, Echec> {
    let prive = std::env::var_os("CAPTURE_CRAFT_CONFIGURATION")
        .filter(|p| !p.is_empty())
        .map(|p| PathBuf::from(p).with_file_name("diffusion"))
        .or_else(|| dirs::config_dir().map(|p| p.join("Capture-Craft/diffusion")))
        .ok_or(Refus::Journal)?;
    let f = &o.fichiers;
    let v = |k: &str| o.valeurs.get(k).copied();
    let details = v("details").is_some();
    let accord = v("confirmer");
    let base = Path::new(f[0]);
    if o.commande == "historique" {
        let lots=disque::historique(base,&prive)?.into_iter().map(|(id,j)|{
            let mut r=json!({"id":id,"date":j.date,"operation":j.operation,"annule":j.annule,"total":j.crees.len()});
            if details{r["fichiers"]=json!(j.crees.keys().collect::<Vec<_>>())}
            r
        }).collect::<Vec<_>>();
        return Ok(json!({"ecrit":false,"lots":lots}));
    }
    if o.commande == "annuler" {
        let cle = disque::annuler(base, &prive, f[1], accord)?;
        return Ok(json!({"ecrit":accord.is_some(),"confirmation":cle}));
    }
    let d = Destination {
        nom: v("nom").unwrap_or("capture").into(),
        style: match v("style").unwrap_or("simple") {
            "simple" => Style::Simple,
            "compact" => Style::Compact,
            "cadre" => Style::Cadre,
            _ => return Err(Refus::Choix.into()),
        },
        cible: match v("cible") {
            None => Cible::Markdown,
            Some("gitlab") => Cible::GitLab,
            Some("github") => Cible::GitHub,
            Some("jira") => Cible::Jira,
            _ => return Err(Refus::Choix.into()),
        },
    };
    let source = Image::ouvrir(base)?;
    let mut correction = None;
    let mut plan = if matches!(o.commande, "deposer" | "ticket") {
        let p = fs::canonicalize(f[1]).map_err(|_| Refus::Source)?;
        let doc = (d.cible == Cible::Markdown).then_some(p.as_path());
        let dossier = if doc.is_some() {
            p.parent().ok_or(Refus::Source)?
        } else {
            &p
        };
        disque::depot(
            dossier,
            doc,
            &presenter(&source.pixels, d.style)?,
            &source.pixels,
            &d,
            disque::Description {
                alt: v("texte").ok_or(Refus::Texte)?,
                complement: v("complement").is_some(),
                en: v("anglais").is_some(),
            },
        )?
    } else {
        let apres = Image::ouvrir(Path::new(f[1]))?;
        let mut inv = disque::chercher(Path::new(f[2]), &source.pixels, &apres.pixels, &prive)?;
        if o.commande == "examiner" {
            let mots = v("ocr")
                .map(|l| Ok::<_, Refus>((ocr(&source, l)?, ocr(&apres, l)?)))
                .transpose()?;
            let usages = inv
                .usages
                .iter()
                .enumerate()
                .map(|(i, u)| {
                    let prop = mots
                        .as_ref()
                        .filter(|_| !matches!(u.etat, disque::Etat::Figee | disque::Etat::Actuelle))
                        .and_then(|(a, b)| suggestion(a, b, &format!("{} {}", u.alt, u.legende)));
                    let mut r = json!({
                        "numero":i+1, "etat":u.etat, "ligne":u.reference.ligne,
                        "suggestion":prop.is_some()
                    });
                    if details {
                        r["document"] = json!(u.document);
                        r["image"] = json!(u.image);
                        r["retrouvee"] = json!(u.retrouvee);
                        r["texte"] = json!(u.alt);
                        r["legende"] = json!(u.legende);
                        r["proposition"] = json!(prop);
                    }
                    r
                })
                .collect::<Vec<_>>();
            return Ok(json!({"ecrit":false,"usages":usages,"ignores":inv.ignores}));
        }
        let choix = numeros(v("choix").ok_or(Refus::Choix)?, inv.usages.len())?;
        let attaches = numeros(v("rattacher").unwrap_or(""), inv.usages.len())?;
        if !attaches.is_subset(&choix) {
            return Err(Refus::Choix.into());
        }
        // Une image sans texte alternatif : --texte le donne. Sans lui, dire laquelle.
        let muets: Vec<usize> = choix
            .iter()
            .copied()
            .filter(|i| inv.usages[i - 1].alt.trim().is_empty())
            .collect();
        match v("texte") {
            Some(_) if muets.is_empty() => return Err(Refus::Choix.into()),
            Some(t) => {
                texte(t)?;
                for i in &muets {
                    inv.usages[i - 1].alt = t.to_owned();
                }
            }
            None if !muets.is_empty() => {
                return Err(Echec {
                    refus: Refus::Texte,
                    usages: muets,
                });
            }
            None => {}
        }
        let mut change = false;
        for i in choix {
            let u = &mut inv.usages[i - 1];
            u.choisi = true;
            u.rattache = attaches.contains(&i);
            if let (Some(a), Some(b)) = (v("ancien"), v("nouveau")) {
                texte(a)?;
                texte(b)?;
                for champ in [&u.alt, &u.legende] {
                    let n = champ.matches(a).count();
                    if champ.len() - n * a.len() + n * b.len() > 4096 {
                        return Err(Refus::Limite.into());
                    }
                    change |= n != 0;
                }
                u.alt = u.alt.replace(a, b);
                u.legende = u.legende.replace(a, b);
            }
        }
        if !change && v("ancien").is_some() {
            return Err(Refus::Texte.into());
        }
        let plan = disque::preparer(
            &inv,
            &presenter(&apres.pixels, d.style)?,
            &apres.pixels,
            &d.nom,
        )?;
        correction = Some(apres);
        plan
    };
    let mut r = json!({"ecrit":false,"total":plan.fichiers.len()});
    if details {
        r["fichiers"] = json!(plan.fichiers.keys().collect::<Vec<_>>());
        r["apercu"] = json!(plan.apercu);
        r["revisions"] = json!(
            plan.fichiers
                .iter()
                .filter(|(p, _)| p.extension().is_some_and(|s| s == "md"))
                .map(|(p, b)| (p, String::from_utf8_lossy(b)))
                .collect::<BTreeMap<_, _>>()
        );
    }
    plan.lier(&source, correction.as_ref());
    r["confirmation"] = json!(plan.visa()?);
    if let Some(v) = accord {
        source.verifier()?;
        if let Some(a) = correction {
            a.verifier()?
        }
        r["lot"] = json!(disque::appliquer(&plan, &prive, v)?);
        r["ecrit"] = json!(true);
    }
    Ok(r)
}
pub(super) fn lancer(args: &[String]) -> ExitCode {
    let (code, r) = match lire(args).map(traiter) {
        Some(Ok(r)) => (0, r),
        Some(Err(Echec { refus, usages })) => {
            let mut r = json!({"ecrit":false,"refus":format!("{refus:?}")});
            if !usages.is_empty() {
                r["usages"] = json!(usages);
            }
            (if refus == Refus::Accord { 3 } else { 1 }, r)
        }
        None => (2, json!({"ecrit":false,"refus":"syntaxe"})),
    };
    println!("{r}");
    ExitCode::from(code)
}
