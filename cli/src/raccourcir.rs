//! Le visa d'un lot engage les sources, leur ordre et le modèle vérifié.
use super::*;
use crate::extraire::disque::resoudre_source;
use ccraft_coeur::{empreinte_sha256, encoder_png, synthese::*};
#[path = "../../commun/synthese.rs"]
mod disque;
struct Options<'a> {
    export: bool,
    sources: Vec<&'a Path>,
    projet: Option<&'a Path>,
    modele: Option<&'a Path>,
    extrait: Option<&'a str>,
    sortie: Option<&'a Path>,
    confirmation: Option<&'a str>,
}
fn options(args: &[String]) -> Option<Options<'_>> {
    let mut args = args.iter();
    let export = match args.next()?.as_str() {
        "exporter" => true,
        "verifier" => false,
        _ => return None,
    };
    let mut o = Options {
        export,
        sources: vec![],
        projet: None,
        modele: None,
        extrait: None,
        sortie: None,
        confirmation: None,
    };
    while let Some(a) = args.next() {
        match a.as_str() {
            "--projet" if o.projet.is_none() => o.projet = Some(Path::new(args.next()?)),
            "--modele" if o.modele.is_none() => o.modele = Some(Path::new(args.next()?)),
            "--sortie" if o.sortie.is_none() => o.sortie = Some(Path::new(args.next()?)),
            "--extrait" if o.extrait.is_none() => o.extrait = Some(args.next()?),
            "--confirmer" if o.confirmation.is_none() => o.confirmation = Some(args.next()?),
            s if !s.starts_with('-') => o.sources.push(Path::new(s)),
            _ => return None,
        }
    }
    (o.projet.is_some() != o.modele.is_some()
        && (o.projet.is_some() || o.extrait.is_none())
        && o.export == o.sortie.is_some()
        && (o.export || o.confirmation.is_none())
        && (1..=256).contains(&o.sources.len()))
    .then_some(o)
}
fn motif(e: Refus) -> &'static str {
    match e {
        Refus::Format => "format",
        Refus::Source => "source",
        Refus::Limite => "limite",
        Refus::Vide => "vide",
        Refus::Reperes => "reperes",
        Refus::Loupe => "loupe",
        Refus::Revoir => "a_revoir",
        Refus::Destination => "destination",
    }
}
fn produire(o: Options<'_>, rapport: &mut Value) -> Result<(), Refus> {
    let fichier = o.projet.or(o.modele).ok_or(Refus::Format)?;
    let octets = disque::lire(fichier)?;
    let modele: Option<Modele> = if o.modele.is_some() {
        Some(serde_json::from_slice(&octets).map_err(|_| Refus::Format)?)
    } else {
        None
    };
    let mut cle = vec![
        empreinte_sha256(&octets),
        o.extrait.unwrap_or("").to_string(),
    ];
    let mut images = vec![];
    let mut sources = vec![];
    let mut taille = 0;
    let mut refus = None;
    for (i, f) in o.sources.iter().enumerate() {
        let fiche = (|| {
            let p = disque::charger(f)?;
            cle.push(p.source.empreinte.clone());
            let plan = if let Some(m) = &modele {
                m.appliquer(&p)?
            } else {
                let s = Projet::lire(&octets, &p)?;
                let e = if let Some(n) = o.extrait {
                    s.etat
                        .extraits
                        .iter()
                        .find(|e| e.nom == n)
                        .ok_or(Refus::Format)?
                } else {
                    s.etat.extrait()
                };
                if e.revoir {
                    return Err(Refus::Revoir);
                }
                e.plan.clone()
            };
            let b = p.bilan(&plan)?;
            if b.coupes.is_empty() {
                return Err(Refus::Vide);
            }
            let image = p.rendre(&plan)?;
            let png = encoder_png(&image).map_err(|_| Refus::Limite)?;
            cle.push(empreinte_sha256(&png));
            if o.export {
                taille += png.len();
                if taille > 512 * 1024 * 1024 {
                    return Err(Refus::Limite);
                }
                images.push(png);
            }
            Ok(
                json!({"numero":i+1,"etat":"pret","largeur":b.largeur,"hauteur":b.hauteur,"omissions":b.coupes.len(),"annotations_touchees":b.annotations,"masques_touches":b.masques}),
            )
        })();
        sources.push(fiche.unwrap_or_else(|e| {
            refus.get_or_insert(e);
            json!({"numero":i+1,"etat":motif(e)})
        }));
    }
    rapport["sources"] = json!(sources);
    if let Some(e) = refus {
        return Err(e);
    }
    let visa = empreinte_sha256(&serde_json::to_vec(&cle).map_err(|_| Refus::Format)?);
    if modele.is_some() {
        rapport["confirmation"] = json!(visa)
    }
    if let Some(d) = o.sortie {
        if (modele.is_some() || o.confirmation.is_some()) && o.confirmation != Some(&visa) {
            return Err(Refus::Revoir);
        }
        if disque::lire(fichier)? != octets {
            return Err(Refus::Source);
        }
        for (f, cle) in o.sources.iter().zip(empreintes_sources(&cle)) {
            if disque::charger(f)?.source.empreinte != *cle {
                return Err(Refus::Source);
            }
        }
        disque::lot(d, &images)?;
    }
    Ok(())
}
fn empreintes_sources(cle: &[String]) -> impl Iterator<Item = &String> {
    cle.iter().skip(2).step_by(2)
}
pub(super) fn lancer(args: &[String]) -> ExitCode {
    let mut r = json!({"format":"capture-craft/lot-extraits","version":1,"commande":"raccourcir"});
    let (code, etat) = if let Some(o) = options(args) {
        let succes = if o.export { "ecrit" } else { "pret" };
        match produire(o, &mut r) {
            Ok(()) => (0, succes),
            Err(e) => (1, motif(e)),
        }
    } else {
        (2, "syntaxe")
    };
    r["code"] = json!(code);
    r["etat"] = json!(etat);
    println!("{r}");
    ExitCode::from(code)
}
