//! Une sortie de diffusion, jamais le fichier de travail. Le rapport est
//! indexé par rang pour ne reprendre ni nom de projet ni contenu OCR.
use super::*;

fn produire(chemin: &str, svg: bool) -> Result<Vec<u8>, &'static str> {
    let doc = fs::canonicalize(chemin).map_err(|_| "source_absente")?;
    let texte = fs::read_to_string(&doc).map_err(|_| "document_illisible")?;
    let d = Document::lire(&texte).map_err(|_| "document_invalide")?;
    let i = d.illustration.as_ref().ok_or("sans_illustration")?;
    if !i.validee(&d) {
        return Err("revision_requise");
    }
    let chemin = doc
        .parent()
        .ok_or("source_absente")?
        .join(&d.origine.fichier);
    let png = fs::read(&chemin).map_err(|_| "source_absente")?;
    let origine = OrigineChargee::charger(&d.origine, &png).map_err(|_| "source_modifiee")?;
    if svg {
        ccraft_coeur::illustration::svg(&d)
            .map(String::into_bytes)
            .map_err(|_| "svg_impossible_utiliser_png")
    } else {
        let image = origine.aplatir(&d).map_err(|_| "rendu_impossible")?;
        encoder_png(&image).map_err(|_| "rendu_impossible")
    }
}
pub(super) fn lancer(args: &[String]) -> ExitCode {
    let usage = || {
        eprintln!("ccraft illustration DOCUMENT.json… --format png|svg --sortie DOSSIER");
        ExitCode::from(2)
    };
    let [documents @ .., opt, format, sortie, dir] = args else {
        return usage();
    };
    if documents.is_empty()
        || documents.iter().any(|d| d.starts_with("--"))
        || opt != "--format"
        || !matches!(format.as_str(), "png" | "svg")
        || sortie != "--sortie"
    {
        return usage();
    }
    let mut articles = Vec::new();
    let mut fichiers = Vec::new();
    let mut total = 0usize;
    for (rang, chemin) in documents.iter().enumerate() {
        let numero = rang + 1;
        let verdict = match produire(chemin, format == "svg") {
            Ok(octets) if total.saturating_add(octets.len()) <= 512 * 1024 * 1024 => {
                total += octets.len();
                fichiers.push((format!("{numero:02}.{format}"), octets));
                "pret"
            }
            Ok(_) => "lot_trop_grand",
            Err(raison) => raison,
        };
        articles.push(json!({"numero":numero,"verdict":verdict}));
    }
    let code = if fichiers.len() != documents.len() {
        3
    } else {
        let liste: Vec<_> = fichiers
            .iter()
            .map(|(n, b)| (n.as_str(), b.as_slice()))
            .collect();
        if absolu_a_venir(Path::new(dir))
            .and_then(|p| ecrire_le_dossier(&p, &liste))
            .is_ok()
        {
            0
        } else {
            1
        }
    };
    println!(
        "{}",
        json!({"commande":"illustration","format":format,"elements":articles,"ecrit":code==0})
    );
    ExitCode::from(code)
}
