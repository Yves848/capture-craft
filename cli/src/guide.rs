//! L'analyse n'approuve rien. Seuls les PNG de la révision déjà approuvée
//! peuvent sortir, après une nouvelle vérification de chaque association.
use super::*;
use ccraft_coeur::{
    comparaison::{self, Regles, Verdict},
    guide::{Etape, Etat, Guide, Motif, identite, langues::ImageLue},
};
use std::collections::BTreeMap;

fn usage() -> Echec {
    Echec::Usage("guide analyser GUIDE.json [--etape ID SOURCE]… ou guide regenerer GUIDE.json --sortie DOSSIER [--langue original|fr|en|de]".into())
}
fn refus() -> Echec {
    Echec::Refus("guide illisible, incomplet ou destination indisponible".into())
}

fn instantane(racine: &Path, lue: &ImageLue) -> Option<Vec<u8>> {
    let dir = racine.join(&lue.dossier);
    let png = fs::read(dir.join("rendu.png")).ok()?;
    let original = fs::read(dir.join(".originaux/capture.png")).ok()?;
    let doc = if lue.capture.document.is_some() {
        let d = Document::lire(&fs::read_to_string(dir.join("capture.json")).ok()?).ok()?;
        if d.origine.fichier != ".originaux/capture.png" {
            return None;
        }
        Some(d)
    } else {
        None
    };
    if !lue.capture.verifier(doc.as_ref(), &original, &png) {
        return None;
    }
    decoder_png(&png).ok()?;
    Some(png)
}

fn source(e: &Etape, p: &Path) -> Option<Motif> {
    let lien = crate::catalogue::resoudre(p);
    let p = lien.as_path();
    if e.source == Path::new(ccraft_coeur::guide::INTERNE) {
        return None;
    }
    let Ok(octets) = fs::read(p) else {
        return Some(Motif::SourceAbsente);
    };
    if let Some(attendu) = &e.capture.document {
        let Some(d) = std::str::from_utf8(&octets)
            .ok()
            .and_then(|s| Document::lire(s).ok())
        else {
            return Some(Motif::SourceModifiee);
        };
        if identite(&d) != *attendu {
            return Some(Motif::SourceModifiee);
        }
        let Ok(original) = fs::read(p.parent()?.join(&d.origine.fichier)) else {
            return Some(Motif::SourceAbsente);
        };
        if d.origine.verifier(&original).is_err() {
            return Some(Motif::SourceModifiee);
        }
    } else if empreinte_sha256(&octets) != e.capture.origine {
        return Some(Motif::SourceModifiee);
    }
    None
}

fn executer(args: &[String]) -> Result<(Value, u8), Echec> {
    let [action, chemin, mut_suite @ ..] = args else {
        return Err(usage());
    };
    let mut suite = mut_suite;
    let mut candidats = BTreeMap::new();
    let mut destination = None;
    let mut langue = None;
    match action.as_str() {
        "analyser" => {
            while !suite.is_empty() {
                let [option, id, chemin, reste @ ..] = suite else {
                    return Err(usage());
                };
                if option != "--etape" || candidats.insert(id.as_str(), Path::new(chemin)).is_some()
                {
                    return Err(usage());
                }
                suite = reste;
            }
        }
        "regenerer" => {
            while !suite.is_empty() {
                let [opt, p, reste @ ..] = suite else {
                    return Err(usage());
                };
                match opt.as_str() {
                    "--sortie" if destination.is_none() => {
                        destination = Some(absolu_a_venir(Path::new(p)).map_err(|_| refus())?)
                    }
                    "--langue"
                        if langue.is_none()
                            && matches!(p.as_str(), "fr" | "en" | "de" | "original") =>
                    {
                        langue = Some(p.as_str())
                    }
                    _ => return Err(usage()),
                }
                suite = reste;
            }
            if destination.is_none() {
                return Err(usage());
            }
        }
        _ => return Err(usage()),
    }
    let fichier = fs::canonicalize(chemin).map_err(|_| refus())?;
    let racine = fichier.parent().ok_or_else(refus)?;
    let texte = fs::read_to_string(&fichier).map_err(|_| refus())?;
    let g = Guide::lire(&texte).map_err(|_| refus())?;
    let mut etapes = Vec::new();
    // Par dossier : l'image de chaque étape, et celles qui n'appartiennent qu'à une langue.
    let mut images = BTreeMap::new();
    let intact = || {
        g.fusion.as_ref().is_none_or(|f| {
            fs::read(racine.join(&f.fichier)).is_ok_and(|b| empreinte_sha256(&b) == f.empreinte)
        })
    };
    let texte_verifie = g.texte_verifie() && intact();
    let mut valide = g.valide() && texte_verifie;
    for e in &g.etapes {
        let lue = ImageLue::de(e);
        let image = instantane(racine, &lue);
        let mut propres = vec![];
        for (code, t) in &e.parcours.traductions {
            if let Some(ecran) = &t.ecran {
                let lue = ImageLue::propre(e, code, ecran);
                propres.push((instantane(racine, &lue), lue.dossier));
            }
        }
        let lien = racine.join(&e.source);
        let mut incident = if image.is_none() || propres.iter().any(|(i, _)| i.is_none()) {
            Some(Motif::InstantaneInvalide)
        } else {
            source(e, &lien)
        };
        let mut ecarts = None;
        if let Some(p) = candidats.remove(e.id.as_str()) {
            let resultat = image.as_ref().and_then(|img| {
                let a = decoder_png(img).ok()?.image;
                let b = comparer::image(p, None).ok()?;
                comparaison::comparer(&a, &b, &Regles::default()).ok()
            });
            match resultat {
                Some(b) => {
                    if b.verdict != Verdict::Identique && incident.is_none() {
                        incident = Some(Motif::SourceModifiee);
                    }
                    ecarts = Some(
                        json!({"verdict":b.verdict,"compares":b.compares,"differents":b.differents,"regions":b.regions.len()}),
                    );
                }
                None => incident = Some(Motif::VerificationRequise),
            }
        }
        let (etat, motif) = e.analyser(incident);
        valide &= motif.is_none() && matches!(etat, Etat::Validee | Etat::Inchangee);
        etapes.push(json!({"id":e.id,"etat":etat,"motif":motif,"comparaison":ecarts}));
        if destination.is_some() {
            propres.push((image, lue.dossier));
            images.extend(propres.into_iter().filter_map(|(i, d)| Some((d, i?))));
        }
    }
    if !candidats.is_empty() {
        return Err(usage());
    }
    let lecture = destination.as_ref().and_then(|_| g.lecture(langue));
    if destination.is_some() && lecture.is_none() {
        valide = false
    }
    let mut ecrit = false;
    if let Some(dossier) = destination
        && valide
    {
        if !intact()
            || fs::read_to_string(&fichier).ok().as_ref() != Some(&texte)
            || g.etapes
                .iter()
                .any(|e| source(e, &racine.join(&e.source)).is_some())
        {
            return Err(refus());
        }
        let lecture = lecture.ok_or_else(refus)?;
        let plan = lecture.plan;
        let sorties = (lecture.images.iter().map(|i| images.get(&i.dossier)))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(refus)?;
        let mut fichiers = vec![(TEXTE_DU_MODE_OPERATOIRE, plan.texte.as_bytes())];
        fichiers.extend(
            plan.images
                .iter()
                .map(String::as_str)
                .zip(sorties.iter().map(|png| png.as_slice())),
        );
        ecrire_le_dossier(&dossier, &fichiers).map_err(|_| refus())?;
        ecrit = true;
    }
    Ok((
        json!({"commande":"guide","action":action,"langue":langue,"multilingue":g.multilingue(),"texte_verifie":texte_verifie,"titres_a_traduire":g.titres_a_traduire(),"guide":g.id,"revision":g.revision,
        "verdict":if valide{"valide"}else{"revision_requise"},"etapes":etapes,"ecrit":ecrit}),
        if valide { 0 } else { 3 },
    ))
}

pub(super) fn lancer(args: &[String]) -> ExitCode {
    let (resultat, code) = match executer(args) {
        Ok(r) => r,
        Err(e) => {
            let (msg, code) = match e {
                Echec::Usage(s) => (s, 2),
                Echec::Refus(s) => (s, 1),
            };
            eprintln!("ccraft : {msg}");
            (json!({"commande":"guide","verdict":"impossible"}), code)
        }
    };
    println!("{resultat}");
    ExitCode::from(code)
}
