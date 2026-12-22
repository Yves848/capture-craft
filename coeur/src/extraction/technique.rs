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
static NIVEAU: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(?:TRACE|DEBUG|INFO|WARN(?:ING)?|ERR(?:OR)?|FATAL|CRITICAL|SEVERE)\b")
        .unwrap()
});
static LIEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)\b(?:correlation|trace|request|span|corr)[-_]?id["']?\s*[:=]\s*["']?([\w.-]+)"#,
    )
    .unwrap()
});
static VALEURS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?ix)
    (?P<URL>https?://[^\s<>"']+)
    |(?P<UUID>\b[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}\b)
    |(?P<IP>\b(?:\d{1,3}\.){3}\d{1,3}\b|(?:[a-f0-9]{0,4}:){2,7}[a-f0-9]{0,4})
    |(?P<HEX>\#(?:[a-f0-9]{8}|[a-f0-9]{6}|[a-f0-9]{4}|[a-f0-9]{3})\b)
    |(?P<Ticket>(?-i:\b[A-Z][A-Z0-9_]{1,15}-\d+\b)|\#\d+\b)
    |(?P<Path>(?:[a-z]:[\\/]|\\\\|(?:~|\.{1,2})?/)[^\s<>"']+)
    |(?P<Email>[\w.+-]+@[\w.-]+\.[a-z]{2,})
"#,
    )
    .unwrap()
});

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
            let niveau = NIVEAU.find(&s).map_or("", |m| m.as_str());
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
        for m in self.mots.iter().flatten() {
            for c in VALEURS.captures_iter(&m.texte) {
                let Some(nom) = VALEURS
                    .capture_names()
                    .flatten()
                    .find(|k| c.name(k).is_some())
                else {
                    continue;
                };
                let v = c[0].trim_end_matches([',', ';', ')', ']', '.']);
                if nom == "IP" && v.parse::<std::net::IpAddr>().is_err() {
                    continue;
                }
                g.lignes.push(
                    [nom, v]
                        .map(|s| Cellule::nouvelle(s.into(), Some(m.zone)))
                        .to_vec(),
                );
            }
        }
        g
    }
}
