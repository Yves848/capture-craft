use super::*;
use regex::Regex;
use std::sync::LazyLock;

pub const LANGAGES: [&str; 12] = [
    "",
    "rust",
    "python",
    "javascript",
    "typescript",
    "sql",
    "json",
    "bash",
    "go",
    "java",
    "cpp",
    "html",
];
pub fn langage(s: &str) -> &'static str {
    if serde_json::from_str::<serde_json::Value>(s).is_ok()
        && s.trim_start().starts_with(['{', '['])
    {
        return "json";
    }
    for (nom, motifs) in [
        ("rust", &["fn ", "let mut ", "impl ", "println!"][..]),
        (
            "python",
            &["def ", "from ", "print(", "import sys", "#!/usr/bin/python"],
        ),
        ("typescript", &["interface ", ": string", ": number"]),
        ("javascript", &["function ", "const ", "console.log", "=>"]),
        ("go", &["func ", "package main"]),
        ("java", &["public class ", "System.out."]),
        ("cpp", &["#include", "std::"]),
        ("bash", &["#!/bin/", "#!/usr/bin/env bash", "echo "]),
        ("html", &["<html", "<div", "<!DOCTYPE"]),
    ] {
        if motifs.iter().any(|m| s.contains(m)) {
            return nom;
        }
    }
    let haut = s.to_uppercase();
    if haut.contains("SELECT ") && haut.contains("FROM ") {
        return "sql";
    }
    ""
}
pub fn bloc(code: &str, langue: &str) -> String {
    let mut barriere = String::new();
    barriere.extend(std::iter::repeat_n('`', 3));
    while code.contains(&barriere) {
        barriere.push('`')
    }
    let l = if LANGAGES.contains(&langue) {
        langue
    } else {
        ""
    };
    format!("{barriere}{l}\n{code}\n{barriere}")
}
static HORLOGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(?:\d{4}[-/]\d\d[-/]\d\d[T ])?\d\d:\d\d:\d\d(?:[.,]\d+)?(?:Z|[+-]\d\d:?\d\d)?\b",
    )
    .unwrap()
});
const GRAVES: &str = "WARN(?:ING)?|ERR(?:OR)?|FATAL|CRIT(?:ICAL)?|SEVERE";
/// Un niveau seul : ni « Logger.error( », ni « /api/error », ni « error.log ».
/// Monolog écrit « production.ERROR: », en capitales.
static NIVEAU: LazyLock<Regex> = LazyLock::new(|| {
    let niveaux = format!("TRACE|DEBUG|INFO|{GRAVES}");
    Regex::new(&format!(
        r"(?:^|[^\w./\\])((?i:{niveaux}))(?:$|[^\w./\\(])|\.({niveaux}):"
    ))
    .unwrap()
});
static GRAVE: LazyLock<Regex> = LazyLock::new(|| Regex::new(&format!("^(?i:{GRAVES})$")).unwrap());
/// Ce mot est-il un niveau d'erreur ou d'avertissement ?
pub(crate) fn grave(mot: &str) -> bool {
    GRAVE.is_match(mot)
}
/// Ce qui précède un niveau en tête de ligne : rien, un cadre entre crochets
/// ou le service que nomme Docker Compose, ou bien la clé qui le porte.
static TETE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)^\W*(?:\[[^\]]*\]\W*|[\w.-]+\s*\|\W*)*$|\b(?:level|lvl|severity|niveau)["']?\s*[:=]\s*["']?$"#,
    )
    .unwrap()
});
/// Les lignes d'une trace, qui citent des classes et des fichiers.
static SUITE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)^\W*(?:at|caused by|suppressed|file|traceback|raise|throw|from)\b"#).unwrap()
});
/// Sans heure, un niveau n'ouvre un événement qu'en tête de ligne, ou en
/// capitales parmi les premiers mots. Ailleurs, c'est un mot du message.
fn ouvre(avant: &str, niveau: &str) -> bool {
    TETE.is_match(avant)
        || niveau.chars().all(char::is_uppercase)
            && avant.split_whitespace().count() <= 3
            && !SUITE.is_match(avant)
}
static LIEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)\b(?:correlation|trace|request|span|corr)[-_]?id["']?\s*[:=]\s*["']?([\w.-]+)"#,
    )
    .unwrap()
});
/// Un chemin s'ouvre au début d'un mot : « et/ou », « km/h » et une date n'en
/// portent pas. Relatif, il se reconnaît à l'extension de son fichier.
static VALEURS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?ix)
    (?P<URL>https?://[^\s<>"']+)
    |(?P<UUID>\b[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}\b)
    |(?P<IP>\b(?:\d{1,3}\.){3}\d{1,3}\b|(?:[a-f0-9]{0,4}:){2,7}[a-f0-9]{0,4})
    |(?P<HEX>\#(?:[a-f0-9]{8}|[a-f0-9]{6}|[a-f0-9]{4}|[a-f0-9]{3})\b)
    |(?P<Ticket>(?-i:\b[A-Z][A-Z0-9_]{1,15}-\d+\b)|\#\d+\b)
    |(?:^|[\s(\[\{"'`=:,;|>])(?P<Path>
        (?:[a-z]:[\\/]|\\\\|(?:~|\.{1,2})?/)[^\s<>"'/][^\s<>"']*
        |[\w.-]+(?:[\\/][\w.-]+)*[\\/][\w-]+(?:\.[\w-]+)*\.[a-z][a-z0-9]*(?::\d+)*)
    |(?P<Email>[\w.+-]+@[\w.-]+\.[a-z]{2,})
"#,
    )
    .unwrap()
});

/// Ce qui annonce une couleur juste avant elle, en CSS ou en toutes lettres.
static COULEUR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)(?:colou?r|couleur|background|\bfond|fill|stroke|border|shadow)[\w-]*\s*(?:["'(]*|[:=][^\#;]*)$"#,
    )
    .unwrap()
});
/// « #303 » est un ticket, « #333 » un gris : sans une lettre de a à f, seul
/// un motif répété ou une propriété de couleur désigne une couleur.
fn couleur(v: &str, avant: &str) -> bool {
    let c = v.trim_start_matches('#').as_bytes();
    c.iter().any(|b| !b.is_ascii_digit())
        || c.iter().all(|b| *b == c[0])
        || c.len() == 6 && (c[..2] == c[2..4] && c[2..4] == c[4..])
        || c.len() == 6 && c.chunks(2).all(|p| p[0] == p[1])
        || COULEUR.is_match(avant)
}

impl Page {
    pub fn lignes(&self, code: bool) -> Grille {
        let mut g = Grille::avec(&[if code { "Code" } else { "Text" }]);
        let origine = self
            .mots
            .iter()
            .flatten()
            .map(|m| m.zone.x)
            .min()
            .unwrap_or(0);
        let mut ch: Vec<_> = self
            .mots
            .iter()
            .flatten()
            .map(|m| m.zone.largeur as f32 / m.texte.chars().count().max(1) as f32)
            .collect();
        ch.sort_by(f32::total_cmp);
        let pas = ch.get(ch.len() / 2).copied().unwrap_or(1.).max(1.);
        let mut precedent: Option<RectPx> = None;
        for r in &self.mots {
            let mut c = Cellule::des_mots(r);
            if code {
                let Some(z) = c.zone else { continue };
                if let Some(p) = precedent
                    && z.y.saturating_sub(bas(p)) > p.hauteur.max(z.hauteur) * 3 / 2
                {
                    g.lignes.push(vec![Cellule::vide()]);
                }
                precedent = Some(z);
                let mut s = String::new();
                let mut x = origine;
                for m in r {
                    let n = (m.zone.x.saturating_sub(x) as f32 / pas).round().min(256.) as usize;
                    s.push_str(&" ".repeat(n));
                    s.push_str(&m.texte);
                    x = droite(m.zone)
                }
                c.valeur = s;
                c.alerte = None;
                c.suggestion = None;
            }
            g.lignes.push(vec![c])
        }
        g
    }
    pub fn journaux(&self) -> Grille {
        let mut g = Grille::avec(&["Timestamp", "Level", "Correlation", "Message"]);
        for r in &self.mots {
            let s = joindre(r);
            let zone = cadre(r);
            let heure = HORLOGE.find(&s).map_or("", |m| m.as_str());
            let mut niveaux = NIVEAU
                .captures_iter(&s)
                .filter_map(|c| c.get(1).or(c.get(2)))
                .peekable();
            let premier = niveaux.peek().copied().filter(|_| !heure.is_empty());
            let mut niveau = niveaux
                .find(|m| ouvre(&s[..m.start()], m.as_str()))
                .or(premier)
                .map_or("", |m| m.as_str());
            // Node écrit « Error: … » sous l'erreur du journal qu'il détaille.
            if heure.is_empty()
                && s.starts_with("Error:")
                && let Some(p) = g.lignes.last()
                && !p[0].valeur.is_empty()
                && grave(&p[1].valeur)
            {
                niveau = "";
            }
            let lien = LIEN
                .captures(&s)
                .map(|c| c[1].to_owned())
                .unwrap_or_default();
            if heure.is_empty()
                && niveau.is_empty()
                && let Some(p) = g.lignes.last_mut()
            {
                if !lien.is_empty() && p[2].valeur.is_empty() {
                    p[2].valeur = lien;
                }
                p[3].valeur.push('\n');
                p[3].valeur.push_str(&s);
                p[3].zone = p[3].zone.into_iter().chain(zone).reduce(union);
            } else {
                g.lignes.push(
                    [heure, niveau, &lien, &s]
                        .map(|v| Cellule::nouvelle(v.into(), zone))
                        .to_vec(),
                );
            }
        }
        g
    }
    pub fn donnees(&self) -> Grille {
        let mut g = Grille::avec(&["Type", "Value"]);
        let espace = self.espace();
        for r in &self.mots {
            let mut avant = String::new();
            for m in r {
                self.valeurs(m, &avant, espace, &mut g);
                avant.push_str(&m.texte);
                avant.push(' ');
            }
        }
        g
    }
    fn valeurs(&self, m: &Mot, avant: &str, espace: f32, g: &mut Grille) {
        let [gauche, droit] = self.masques_proches(m.zone, portee(m.zone, espace));
        for c in VALEURS.captures_iter(&m.texte) {
            let Some((nom, v)) = VALEURS
                .capture_names()
                .flatten()
                .find_map(|k| Some((k, c.name(k)?)))
            else {
                continue;
            };
            let coupee =
                gauche.is_some() && v.start() == 0 || droit.is_some() && v.end() == m.texte.len();
            let (devant, suite) = (&m.texte[..v.start()], &m.texte[v.end()..]);
            let v = v.as_str().trim_end_matches([',', ';', ')', ']', '.']);
            // « std::fs » contient « d::f », qui se lit comme une adresse.
            let colle =
                devant.ends_with(char::is_alphanumeric) || suite.starts_with(char::is_alphanumeric);
            if nom == "IP" && (colle || v.parse::<std::net::IpAddr>().is_err()) {
                continue;
            }
            let nom = if nom == "HEX" && !couleur(v, &format!("{avant}{devant}")) {
                "Ticket"
            } else {
                nom
            };
            let mut r = [nom, v].map(|s| Cellule::nouvelle(s.into(), Some(m.zone)));
            if coupee {
                r[1].signaler(Alerte::Masque)
            }
            g.lignes.push(r.to_vec());
        }
    }
}
