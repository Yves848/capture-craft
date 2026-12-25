//! Entrées et sorties communes à l'atelier et à ccraft. Aucun index OCR ici.
use crate::{catalogue::Fichiers, studio::disque};
use ccraft_coeur::{
    Document,
    extraction::*,
    studio::{Incident, Source},
};
use rust_xlsxwriter::{ExcelDateTime, Format, Workbook, XlsxError};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn charger(f: &Path) -> Result<Source, Incident> {
    disque::charger(&resoudre_source(f)?)
}
pub(crate) fn resoudre_source(f: &Path) -> Result<PathBuf, Incident> {
    let f = fs::canonicalize(crate::catalogue::resoudre(f)).map_err(|_| Incident::Source)?;
    if f.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
    {
        return Ok(f);
    }
    if f.components()
        .any(|c| c.as_os_str().eq_ignore_ascii_case(".originaux"))
    {
        return Err(Incident::Protection);
    }
    let mut document = None;
    for r in f.ancestors().skip(2).take(2) {
        if let Ok(a) = Fichiers::de(r, &f) {
            a.securiser(r).map_err(|_| Incident::Protection)?;
            let [origine, _, doc, _] = a.chemins;
            if doc.is_file() {
                if document.replace(doc).is_some() {
                    return Err(Incident::Protection);
                }
            } else if origine.exists() {
                return Err(Incident::Protection);
            }
        }
    }
    if f.with_extension("json")
        .try_exists()
        .map_err(|_| Incident::Protection)?
    {
        return Err(Incident::Protection);
    }
    if let Some(doc) = document {
        return Ok(doc);
    }
    // Un PNG autonome peut avoir un document voisin nommé autrement.
    // On ne lit que la référence de l’origine, même pour une version
    // de document plus récente que celle que l’application comprend.
    let racine = f.parent().ok_or(Incident::Source)?;
    for entree in fs::read_dir(racine).map_err(|_| Incident::Protection)? {
        let entree = entree.map_err(|_| Incident::Protection)?;
        let p = entree.path();
        if !p
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("json"))
            || !entree
                .file_type()
                .map_err(|_| Incident::Protection)?
                .is_file()
        {
            continue;
        }
        let fichier = fs::File::open(&p).map_err(|_| Incident::Protection)?;
        if let Ok(doc) = serde_json::from_reader::<_, Reference>(std::io::BufReader::new(fichier))
            && fs::canonicalize(racine.join(doc.origine.fichier)).is_ok_and(|v| v == f)
        {
            return Err(Incident::Protection);
        }
    }
    Ok(f)
}
#[derive(serde::Deserialize)]
struct Reference {
    origine: Image,
}
#[derive(serde::Deserialize)]
struct Image {
    fichier: String,
}
/// Les paires document/original ne comptent qu'une fois, même si leurs noms
/// diffèrent. On ne suit ni liens ni sous-dossiers.
pub fn dossier(f: &Path) -> Result<Vec<PathBuf>, Incident> {
    let mut sources = std::collections::BTreeSet::new();
    let mut originaux = std::collections::BTreeSet::new();
    let mut docs = vec![];
    for entree in fs::read_dir(f).map_err(|_| Incident::Source)? {
        let entree = entree.map_err(|_| Incident::Source)?;
        if !entree.file_type().map_err(|_| Incident::Source)?.is_file() {
            continue;
        }
        let p = entree.path();
        if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
            sources.insert(p);
        } else if p
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("json"))
            && let Ok(s) = fs::read_to_string(&p)
            && let Ok(d) = Document::lire(&s)
        {
            originaux.insert(f.join(d.origine.fichier));
            docs.push(p);
        }
        if sources.len() + docs.len() > 2000 {
            return Err(Incident::Format);
        }
    }
    sources.retain(|p| !originaux.contains(p));
    sources.extend(docs);
    if sources.is_empty() || sources.len() > 1000 {
        return Err(Incident::Source);
    }
    Ok(sources.into_iter().collect())
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Sortie {
    Texte,
    Tsv,
    Csv,
    Markdown,
    Json,
    Xlsx,
}
impl Sortie {
    pub const TOUTES: [Self; 6] = [
        Self::Texte,
        Self::Tsv,
        Self::Csv,
        Self::Markdown,
        Self::Json,
        Self::Xlsx,
    ];
    pub fn extension(self) -> &'static str {
        match self {
            Self::Texte => "txt",
            Self::Tsv => "tsv",
            Self::Csv => "csv",
            Self::Markdown => "md",
            Self::Json => "json",
            Self::Xlsx => "xlsx",
        }
    }
    pub fn nom(self) -> &'static str {
        match self {
            Self::Texte => "TXT",
            Self::Tsv => "TSV",
            Self::Csv => "CSV",
            Self::Markdown => "Markdown",
            Self::Json => "JSON",
            Self::Xlsx => "XLSX",
        }
    }
}
/// Le signe moins, des chiffres, et au plus un séparateur décimal entre deux
/// chiffres. « +32470… » n'en est pas : le tableur ôterait le plus d'un numéro.
fn negatif(s: &str) -> bool {
    let chiffres = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    s.strip_prefix('-')
        .is_some_and(|n| match n.split_once(['.', ',']) {
            Some((entier, decimales)) => chiffres(entier) && chiffres(decimales),
            None => chiffres(n),
        })
}
/// Les guillemets CSV seuls ne désactivent pas les formules dans un tableur.
/// Un nombre négatif n'en est pas une : une apostrophe le sortirait des sommes.
fn tableur(s: &str) -> String {
    if negatif(s) {
        return s.into();
    }
    let debut = s.trim_start_matches(|c: char| {
        c.is_whitespace() || c.is_control() || matches!(c, '\u{feff}' | '\u{200b}')
    });
    if debut.starts_with(['=', '+', '-', '@', '＝', '＋', '－', '＠']) {
        format!("'{s}")
    } else {
        s.into()
    }
}
fn cellule(s: &str, format: Sortie) -> String {
    match format {
        Sortie::Csv => format!("\"{}\"", tableur(s).replace('"', "\"\"")),
        Sortie::Tsv => tableur(&s.replace(['\r', '\n', '\t'], " ")),
        Sortie::Markdown => s
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('\\', "\\\\")
            .replace('|', "\\|")
            .replace('\r', "")
            .replace('\n', "<br>"),
        _ => s.into(),
    }
}
pub fn encoder(g: &Grille, format: Sortie, mode: Mode, langage: &str) -> Result<Vec<u8>, Incident> {
    if g.sans_resultat()
        || g.noms.is_empty()
        || g.alertes().next().is_some()
        || g.types.len() != g.noms.len()
        || g.lignes.iter().any(|r| r.len() != g.noms.len())
    {
        return Err(Incident::Relecture);
    }
    if format == Sortie::Xlsx {
        return xlsx(g).map_err(|_| Incident::Destination);
    }
    if format == Sortie::Json {
        let lignes: Vec<Vec<_>> = g
            .lignes
            .iter()
            .map(|r| r.iter().map(|c| &c.valeur).collect())
            .collect();
        return serde_json::to_vec_pretty(
            &serde_json::json!({"colonnes":g.noms,"types":g.types,"lignes":lignes}),
        )
        .map_err(|_| Incident::Format);
    }
    if format == Sortie::Texte {
        return Ok(g.texte().into_bytes());
    }
    if format == Sortie::Markdown && mode == Mode::Code {
        return Ok(bloc(&g.texte(), langage).into_bytes());
    }
    let sep = match format {
        Sortie::Csv => ";",
        Sortie::Markdown => " | ",
        _ => "\t",
    };
    let rang = |valeurs: Vec<&str>| {
        let s = valeurs
            .into_iter()
            .map(|s| cellule(s, format))
            .collect::<Vec<_>>()
            .join(sep);
        if format == Sortie::Markdown {
            format!("| {s} |")
        } else {
            s
        }
    };
    let mut lignes = vec![];
    if mode != Mode::Tableau || format == Sortie::Markdown {
        lignes.push(rang(g.noms.iter().map(String::as_str).collect()))
    }
    if format == Sortie::Markdown {
        lignes.push(rang(vec!["---"; g.noms.len()]))
    }
    lignes.extend(
        g.lignes
            .iter()
            .map(|r| rang(r.iter().map(|c| c.valeur.as_str()).collect())),
    );
    Ok(lignes
        .join(if format == Sortie::Csv { "\r\n" } else { "\n" })
        .into_bytes())
}
fn xlsx(g: &Grille) -> Result<Vec<u8>, XlsxError> {
    let mut livre = Workbook::new();
    let feuille = livre.add_worksheet();
    let gras = Format::new().set_bold();
    let date = Format::new().set_num_format("yyyy-mm-dd");
    let prix = Format::new().set_num_format("#,##0.00");
    for (j, nom) in g.noms.iter().enumerate() {
        feuille.write_string_with_format(0, j as u16, nom, &gras)?;
    }
    feuille.set_freeze_panes(1, 0)?;
    for (i, r) in g.lignes.iter().enumerate() {
        let y = i as u32 + 1;
        for (j, c) in r.iter().enumerate() {
            let x = j as u16;
            let s = &c.valeur;
            if c.largeur == 0 {
                continue;
            }
            if c.largeur > 1 {
                feuille.merge_range(y, x, y, x + c.largeur as u16 - 1, s, &Format::new())?;
            } else if g.types[j] == Type::Date
                && let Ok(d) = ExcelDateTime::parse_from_str(s)
            {
                feuille.write_datetime_with_format(y, x, d, &date)?;
            } else if matches!(g.types[j], Type::Nombre | Type::Devise)
                && s.bytes().filter(u8::is_ascii_digit).count() <= 15
                && let Ok(n) = s.parse::<f64>()
                && n.is_finite()
            {
                if g.types[j] == Type::Devise {
                    feuille.write_number_with_format(y, x, n, &prix)?;
                } else {
                    feuille.write_number(y, x, n)?;
                }
            } else {
                // Toujours une chaîne, y compris si elle commence par "=" ou "http".
                feuille.write_string(y, x, s)?;
            }
        }
    }
    feuille.autofit();
    livre.save_to_buffer()
}
#[cfg(test)]
mod tests {
    use super::*;
    /// Un montant négatif reste un nombre pour le tableur. Tout ce qui n'est
    /// pas un nombre pur garde l'apostrophe, même dans une colonne de montants.
    #[test]
    fn un_nombre_negatif_sans_apostrophe_et_rien_d_autre() {
        let sortie = |v: &str, t: Type, f: Sortie| {
            let mut g = Grille::avec(&["A"]);
            g.types = vec![t];
            let mut c = Cellule::vide();
            c.valeur = v.into();
            g.lignes.push(vec![c]);
            String::from_utf8(encoder(&g, f, Mode::Tableau, "").unwrap()).unwrap()
        };
        for t in [Type::Devise, Type::Nombre, Type::Texte] {
            for v in ["-1210.50", "-12,50", "-7"] {
                assert_eq!(sortie(v, t, Sortie::Tsv), v);
                assert_eq!(sortie(v, t, Sortie::Csv), format!("\"{v}\""));
            }
            for v in [
                "-1+cmd|'/c calc'!A0",
                "-1+1",
                "-1-1",
                "-1.2.3",
                "-1,2,3",
                "-1E5",
                "-",
                "--1",
                "-A1",
                "-1 210,50",
                "-.5",
                "-5,",
                " -1",
                "-1\u{a0}",
                "=-1",
                "@-1",
                "+1",
                "+32470123456",
                "－1",
                "-１",
            ] {
                assert_eq!(sortie(v, t, Sortie::Tsv), format!("'{v}"));
                assert_eq!(sortie(v, t, Sortie::Csv), format!("\"'{v}\""));
            }
        }
    }
    #[test]
    fn formules_et_delimiteurs() {
        assert_eq!(cellule(" \t=1+2", Sortie::Tsv), "'  =1+2");
        assert_eq!(cellule("@a\";x", Sortie::Csv), "\"'@a\"\";x\"");
        assert_eq!(cellule("<a>|b", Sortie::Markdown), "&lt;a&gt;\\|b");
        let mut g = Grille::avec(&["A", "B"]);
        g.lignes.push(vec![
            Cellule::nouvelle("=1+2".into(), None),
            Cellule::vide(),
        ]);
        assert!(g.fusionner(0, 0));
        assert!(xlsx(&g).unwrap().starts_with(b"PK"));
        g.lignes[0][0].signaler(Alerte::Masque);
        for f in Sortie::TOUTES {
            assert!(encoder(&g, f, Mode::Tableau, "").is_err())
        }
    }
}
