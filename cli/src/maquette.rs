//! Sorties locales de conception. Les chemins du projet et les phrases
//! saisies ne font jamais partie du bilan JSON.
use super::*;
use ccraft_coeur::maquette::{Projet, Refus, Scene, Sortie, Verdict};

fn scene(chemin: &str) -> Result<Scene, Refus> {
    let f = fs::canonicalize(chemin).map_err(|_| Refus::Source)?;
    let document = Document::lire(&fs::read_to_string(&f).map_err(|_| Refus::Source)?)
        .map_err(|_| Refus::Fichier)?;
    let png = fs::read(
        f.parent()
            .ok_or(Refus::Source)?
            .join(&document.origine.fichier),
    )
    .map_err(|_| Refus::Source)?;
    let origine = OrigineChargee::charger(&document.origine, &png).map_err(|_| Refus::Source)?;
    Scene::nouvelle(&document, origine)
}
fn executer(args: &[String]) -> Result<(Value, u8), Refus> {
    let [action, projet, document, options @ ..] = args else {
        return Err(Refus::Selection);
    };
    let mode = match action.as_str() {
        "rendu" => Sortie::Rendu,
        "ticket" => Sortie::Ticket,
        "controle" => Sortie::Controle,
        _ => return Err(Refus::Selection),
    };
    let (mut id, mut sortie, mut nouvelle) = (None, None, None);
    let mut parametres = vec![];
    for paire in options.chunks(2) {
        let [cle, valeur] = paire else {
            return Err(Refus::Selection);
        };
        if valeur.starts_with("--") {
            return Err(Refus::Selection);
        }
        match cle.as_str() {
            "--variante" if id.is_none() => {
                id = Some(valeur.parse::<u64>().map_err(|_| Refus::Selection)?)
            }
            "--sortie" if sortie.is_none() => sortie = Some(valeur),
            "--nouvelle" if nouvelle.is_none() && mode == Sortie::Controle => {
                nouvelle = Some(valeur.as_str())
            }
            "--aligner" | "--strict" | "--ignorer" | "--standard" | "--seuil"
                if mode == Sortie::Controle =>
            {
                parametres.extend_from_slice(paire)
            }
            _ => return Err(Refus::Selection),
        }
    }
    let id = id.ok_or(Refus::Selection)?;
    let sortie = sortie.ok_or(Refus::Selection)?;
    if mode == Sortie::Controle && nouvelle.is_none() {
        return Err(Refus::Selection);
    }
    let regles = comparer::regles(&parametres).map_err(|_| Refus::Selection)?;
    let p = Projet::lire(&fs::read_to_string(projet).map_err(|_| Refus::Fichier)?)?;
    let s = scene(document)?;
    let n = nouvelle.map(scene).transpose()?;
    // Le ticket sort en français : `ccraft` n'a pas d'autre langue.
    let d = p.produire(id, &s, mode, n.as_ref(), &regles, false)?;
    let fichiers: Vec<_> = d
        .fichiers
        .iter()
        .map(|f| (f.nom, f.octets.as_slice()))
        .collect();
    let destination = absolu_a_venir(Path::new(sortie)).map_err(|_| Refus::Fichier)?;
    ecrire_le_dossier(&destination, &fichiers).map_err(|_| Refus::Fichier)?;
    let revoir = d.controle.as_ref().is_some_and(|c| {
        // Aucun critère : rien n'a été vérifié.
        c.criteres.is_empty() || c.criteres.iter().any(|e| e.verdict != Verdict::Conforme)
    });
    let noms: Vec<_> = d.fichiers.iter().map(|f| f.nom).collect();
    Ok((
        json!({"commande":"maquette","action":action,"variante":id,"operations":d.operations,
        "controle":d.controle,"fichiers":noms,"ecrit":true,"verdict":if revoir{"a_revoir"}else{"pret"}}),
        if revoir { 3 } else { 0 },
    ))
}
pub(super) fn lancer(args: &[String]) -> ExitCode {
    let (json, code) = match executer(args) {
        Ok(r) => r,
        Err(motif) => {
            let code = match motif {
                Refus::Selection => 2,
                Refus::Fichier | Refus::Rendu | Refus::Source => 1,
                _ => 3,
            };
            (
                json!({"commande":"maquette","motif":motif,"ecrit":false,"verdict":if code==3{"a_revoir"}else{"impossible"}}),
                code,
            )
        }
    };
    println!("{json}");
    ExitCode::from(code)
}
