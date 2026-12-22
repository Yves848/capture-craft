use super::*;
use ccraft_coeur::relecture::*;
#[path = "../../commun/relecture.rs"]
mod disque;

struct Options<'a> {
    commande: &'a str,
    fichiers: Vec<&'a Path>,
    sortie: Option<&'a Path>,
    visa: Option<&'a str>,
    fils: bool,
    en: bool,
}
fn options(args: &[String]) -> Option<Options<'_>> {
    let mut a = args.iter();
    let mut o = Options {
        commande: a.next()?,
        fichiers: vec![],
        sortie: None,
        visa: None,
        fils: false,
        en: false,
    };
    while let Some(s) = a.next() {
        match s.as_str() {
            "--sortie" if o.sortie.is_none() => o.sortie = Some(Path::new(a.next()?)),
            "--confirmer" if o.visa.is_none() => o.visa = Some(a.next()?),
            "--discussions" if !o.fils && o.commande == "lecteur" => o.fils = true,
            "--anglais" if !o.en && matches!(o.commande, "lecteur" | "rapport") => o.en = true,
            f if !f.starts_with('-') => o.fichiers.push(Path::new(f)),
            _ => return None,
        }
    }
    if (o.commande != "verifier") != o.sortie.is_some()
        || matches!(o.commande, "lecteur" | "rapport") != o.visa.is_some()
    {
        return None;
    }
    match (o.commande, o.fichiers.len()) {
        ("preparer", 1..=128) | ("verifier" | "rapport" | "lecteur", 1) | ("importer", 2..=129) => {
            Some(o)
        }
        _ => None,
    }
}
fn traiter(o: Options<'_>) -> Bilan<Value> {
    let mut d = if o.commande == "preparer" {
        let mut d = disque::nouveau("Relecture".into());
        for (i, p) in o.fichiers.iter().enumerate() {
            let s = crate::extraire::disque::charger(p).map_err(|_| Refus::Format)?;
            d.ajouter(&s.image, format!("Vue {}", i + 1), String::new())?;
        }
        d
    } else {
        disque::ouvrir(o.fichiers[0])?
    };
    let mut n = 0;
    if o.commande == "importer" {
        for p in &o.fichiers[1..] {
            n += disque::importer(&mut d, p)?
        }
    }
    let mut resultat = json!({"revision":d.revision(),"vues":d.vues.len(),"remarques":d.fils.len(),"ouverts":d.fils.iter().filter(|f| f.ouvert()).count(),"ajouts":n,"ecrit":false});
    if let Some(p) = o.sortie {
        match o.commande {
            "lecteur" => {
                disque::ecrire(p, d.lecteur(o.visa.unwrap_or(""), o.fils, o.en)?.as_bytes())?
            }
            "rapport" => disque::rapport(p, &d, o.visa.unwrap_or(""), o.en)?,
            _ => disque::ecrire(p, &d.octets()?)?,
        }
        resultat["ecrit"] = json!(true);
    } else {
        resultat["confirmation"] = json!(d.visa()?)
    }
    Ok(resultat)
}
pub(super) fn lancer(args: &[String]) -> ExitCode {
    let (code, r) = match options(args).map(traiter) {
        Some(Ok(r)) => (0, r),
        Some(Err(e)) => (
            if e == Refus::Accord { 3 } else { 1 },
            json!({"ecrit":false,"refus":format!("{e:?}")}),
        ),
        None => (2, json!({"ecrit":false,"refus":"syntaxe"})),
    };
    println!("{r}");
    ExitCode::from(code)
}
