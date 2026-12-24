//! Destinations, texte accessible et révisions locales. Les positions sont celles du
//! document vérifié, jamais celles d'une recherche/remplacement sur tout le fichier.
use crate::{ImageRvba, LigneLue, mode_operatoire::echapper};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use serde::{Deserialize, Serialize};
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Refus {
    Source,
    Limite,
    Nom,
    Texte,
    Destination,
    Conflit,
    Choix,
    Accord,
    Journal,
    Protege,
}
pub type Bilan<T> = Result<T, Refus>;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    #[default]
    Simple,
    Cadre,
    Compact,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Cible {
    #[default]
    Markdown,
    GitLab,
    GitHub,
    Jira,
}
impl Cible {
    pub fn nom(self) -> &'static str {
        match self {
            Self::Markdown => "Markdown",
            Self::GitLab => "GitLab",
            Self::GitHub => "GitHub",
            Self::Jira => "Jira",
        }
    }
}
pub fn nom(s: &str) -> Bilan<()> {
    if s.len() > 64 {
        return Err(Refus::Nom);
    }
    nom_sortie(s)
}
fn nom_sortie(s: &str) -> Bilan<()> {
    if s.is_empty()
        || s.len() > 72
        || !s.starts_with(char::is_alphanumeric)
        || s.ends_with(' ')
        || !s.chars().all(|c| c.is_alphanumeric() || " -_".contains(c))
        || matches!(
            s.to_ascii_uppercase().as_str(),
            "CON" | "AUX" | "PRN" | "NUL"
        )
        || (s.chars().count() == 4
            && ["COM", "LPT"]
                .iter()
                .any(|debut| s.to_ascii_uppercase().starts_with(debut))
            && s.ends_with(char::is_numeric))
    {
        return Err(Refus::Nom);
    }
    Ok(())
}
pub fn texte(s: &str) -> Bilan<()> {
    if s.trim().is_empty()
        || s.len() > 4096
        || s.contains(|c: char| {
            c.is_control() || matches!(c,'\u{202a}'..='\u{202e}'|'\u{2066}'..='\u{2069}')
        })
    {
        Err(Refus::Texte)
    } else {
        Ok(())
    }
}
/// Les seules valeurs passées ici sont des noms de sortie sans répertoire.
pub fn lien(fichier: &str, alt: &str) -> Bilan<String> {
    texte(alt)?;
    nom_sortie(fichier.strip_suffix(".png").ok_or(Refus::Nom)?)?;
    let mut url = String::new();
    for b in fichier.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.".contains(&b) {
            url.push(b as char)
        } else {
            url.push_str(&format!("%{b:02X}"))
        }
    }
    Ok(format!("![{}]({url})", echapper(alt, true)))
}
/// Une adresse nue reste telle quelle : GitLab, GitHub et Jira la reconnaissent avant de
/// lever les échappements, qui entreraient dans le lien. Elle s'arrête à un signe de `arret`.
/// Le reste passe par `echapper`, qui apprend si le morceau ouvre la ligne. Un échappement
/// collé à l'adresse en est séparé par une espace, pour la même raison.
fn description(s: &str, arret: &str, echapper: impl Fn(&str, bool) -> String) -> String {
    let mot = |s: &str| s.split_whitespace().next().unwrap_or_default().to_owned();
    let mut sortie = String::new();
    let (mut debut, mut cherche) = (0, 0);
    let ajouter = |sortie: &mut String, brut: &str, tete: bool| {
        let sur = echapper(brut, tete);
        if !tete && !brut.starts_with(char::is_whitespace) && mot(brut) != mot(&sur) {
            sortie.push(' ');
        }
        sortie.push_str(&sur);
    };
    while let Some(n) = s[cherche..].find("http") {
        let a = cherche + n;
        cherche = a + 4;
        let libre = !s[..a].ends_with(|c: char| c.is_ascii_alphanumeric());
        if !libre
            || !["http://", "https://"]
                .iter()
                .any(|p| s[a..].starts_with(p))
        {
            continue;
        }
        let fin = s[a..]
            .find(|c: char| c.is_whitespace() || arret.contains(c))
            .map_or(s.len(), |n| a + n);
        ajouter(&mut sortie, &s[debut..a], debut == 0);
        sortie.push_str(&s[a..fin]);
        (debut, cherche) = (fin, fin);
    }
    ajouter(&mut sortie, &s[debut..], debut == 0);
    sortie
}
pub fn ticket(cible: Cible, fichier: &str, alt: &str, complement: bool, en: bool) -> Bilan<String> {
    let alt = alt.trim();
    let image = lien(fichier, alt)?;
    let titre = match (complement, en) {
        (true, true) => "Follow-up",
        (true, false) => "Complément",
        (false, true) => "Evidence",
        (false, false) => "Preuve",
    };
    let description = match cible {
        Cible::Jira => description(alt, "<>[]{}|*`\"\\$", jira::echapper),
        _ => description(alt, "<>[]|*`\"\\$", |s, _| echapper(s, true)),
    };
    let note = if en {
        "Attach the PNG before posting."
    } else {
        "Joindre le PNG avant publication."
    };
    Ok(match cible {
        Cible::Markdown => return Err(Refus::Choix),
        Cible::Jira => format!("h3. {titre}\n\n{description}\n\n!{fichier}!\n\n{note}\n"),
        _ => format!(
            "### {titre} · {}\n\n{description}\n\n{image}\n\n{note}\n",
            cible.nom()
        ),
    })
}
/// Recomposer sur un fond opaque avant tout sous-échantillonnage. Jamais de pixels
/// transparents cachés dans une pièce jointe.
pub fn presenter(im: &ImageRvba, style: Style) -> Bilan<ImageRvba> {
    let (w, h) = (im.largeur(), im.hauteur());
    if u64::from(w) * u64::from(h) > 48 * 1024 * 1024 {
        return Err(Refus::Limite);
    }
    let bord = if style == Style::Cadre { 10 } else { 0 };
    let pas = if style == Style::Compact { 2 } else { 1 };
    let (l, r) = (w.div_ceil(pas) + 2 * bord, h.div_ceil(pas) + 2 * bord);
    let mut b = [226, 231, 240, 255u8].repeat(l as usize * r as usize);
    for y in 0..r - 2 * bord {
        for x in 0..l - 2 * bord {
            let mut s = [0u32; 3];
            let mut n = 0;
            for dy in y * pas..((y + 1) * pas).min(h) {
                for dx in x * pas..((x + 1) * pas).min(w) {
                    let p = im.pixel(dx, dy);
                    let a = u32::from(p[3]);
                    for c in 0..3 {
                        s[c] += a * u32::from(p[c]) + (255 - a) * 255
                    }
                    n += 255;
                }
            }
            let i = (((y + bord) * l + x + bord) * 4) as usize;
            for c in 0..3 {
                b[i + c] = ((s[c] + n / 2) / n) as u8
            }
        }
    }
    ImageRvba::new(l, r, b)
        .map(|p| p.avec_densite(if pas == 1 { im.densite() } else { None }))
        .map_err(|_| Refus::Source)
}
#[derive(Clone, Debug)]
pub struct Reference {
    pub url: String,
    pub alt: String,
    pub titre: String,
    pub plage: Range<usize>,
    pub contexte: Option<Range<usize>>,
    pub ligne: usize,
}
impl Reference {
    pub fn legende<'a>(&self, s: &'a str) -> &'a str {
        self.contexte.as_ref().map_or("", |r| &s[r.clone()])
    }
}
/// Une légende hors de l'image n'est modifiable que si elle est un paragraphe
/// simple adjacent à une image isolée. Ne jamais réécrire listes, code ou HTML.
pub fn references(s: &str) -> Bilan<Vec<Reference>> {
    if s.len() > 4 * 1024 * 1024 {
        return Err(Refus::Limite);
    }
    let mut v = vec![];
    let mut image: Option<Reference> = None;
    let mut paragraphe: Option<Range<usize>> = None;
    let mut precedent: Option<Range<usize>> = None;
    let mut simple = false;
    let mut profondeur = 0;
    let (mut curseur, mut ligne) = (0, 1);
    for (ev, plage) in Parser::new_ext(s, Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH)
        .into_offset_iter()
    {
        match ev {
            Event::Start(Tag::Paragraph) => {
                simple = true;
                paragraphe = Some(plage);
            }
            Event::End(TagEnd::Paragraph) => {
                precedent = paragraphe.take().filter(|_| simple).and_then(|r| {
                    let a = &s[r.clone()];
                    let b = a.trim_end();
                    (!b.is_empty() && !b.contains(['\n', '\r']) && b.len() <= 4096)
                        .then_some(r.start..r.start + b.len())
                });
            }
            Event::Start(Tag::Image {
                dest_url, title, ..
            }) => {
                simple = false;
                profondeur += 1;
                if profondeur > 1 {
                    continue;
                }
                if v.len() >= 4096 {
                    return Err(Refus::Limite);
                }
                let contexte = precedent.clone().filter(|avant| {
                    avant.end <= plage.start
                        && s[avant.end..plage.start].trim().is_empty()
                        && paragraphe
                            .as_ref()
                            .is_some_and(|p| s[p.clone()].trim() == s[plage.clone()].trim())
                });
                ligne += s
                    .get(curseur..plage.start)
                    .ok_or(Refus::Source)?
                    .bytes()
                    .filter(|&b| b == b'\n')
                    .count();
                curseur = plage.start;
                image = Some(Reference {
                    url: dest_url.into_string(),
                    alt: String::new(),
                    titre: title.into_string(),
                    plage,
                    contexte,
                    ligne,
                });
            }
            Event::End(TagEnd::Image) => {
                profondeur -= 1;
                if profondeur == 0
                    && let Some(im) = image.take()
                {
                    v.push(im)
                }
            }
            Event::Text(t) | Event::Code(t) if image.is_some() => {
                let r = image.as_mut().unwrap();
                if r.alt.len() + t.len() > 4096 {
                    return Err(Refus::Limite);
                }
                r.alt.push_str(&t)
            }
            Event::Text(_) => {}
            _ => simple = false,
        }
    }
    Ok(v)
}
pub fn modifier(s: &str, changements: &[(&Reference, &str, &str, &str)]) -> Bilan<String> {
    let mut morceaux = vec![];
    for &(r, nom, alt, legende) in changements {
        let mut balise = lien(nom, alt)?;
        if !r.titre.is_empty() {
            texte(&r.titre)?;
            balise.pop();
            balise.push_str(&format!(
                " \"{}\")",
                r.titre
                    .replace('&', "&amp;")
                    .replace('\\', "\\\\")
                    .replace('"', "\\\"")
            ));
        }
        morceaux.push((r.plage.clone(), balise));
        if legende != r.legende(s) {
            texte(legende)?;
            morceaux.push((
                r.contexte.clone().ok_or(Refus::Choix)?,
                echapper(legende, true),
            ));
        }
    }
    morceaux.sort_by_key(|(r, _)| r.start);
    let mut sortie = String::new();
    let mut debut = 0;
    for (r, texte) in morceaux {
        sortie.push_str(s.get(debut..r.start).ok_or(Refus::Choix)?);
        sortie.push_str(&texte);
        debut = r.end;
        if sortie.len() > 4 * 1024 * 1024 {
            return Err(Refus::Limite);
        }
    }
    sortie.push_str(s.get(debut..).ok_or(Refus::Choix)?);
    if sortie.len() > 4 * 1024 * 1024 {
        return Err(Refus::Limite);
    }
    Ok(sortie)
}
/// Comparer les lignes de même position. Aucun rapprochement ambigu ne devient une
/// décision. Seul un libellé présent dans le texte documentaire peut être suggéré.
pub fn suggestion(
    avant: &[LigneLue],
    apres: &[LigneLue],
    legende: &str,
) -> Option<(String, String)> {
    for a in avant {
        let mot = a.texte.trim();
        if mot.chars().count() < 3
            || !legende.contains(mot)
            || apres.iter().any(|b| b.texte.trim() == mot)
        {
            continue;
        }
        let [x, y, w, h] = a.cadre;
        let mut voisins = apres.iter().filter(|b| {
            let [u, v, l, r] = b.cadre;
            (x + w * 0.5 - u - l * 0.5).abs() < w.max(l) * 0.55
                && (y + h * 0.5 - v - r * 0.5).abs() < h.max(r) * 0.8
                && texte(b.texte.trim()).is_ok()
        });
        if let Some(b) = voisins.next()
            && voisins.next().is_none()
        {
            return Some((mot.to_owned(), b.texte.trim().to_owned()));
        }
    }
    None
}

mod jira;
#[cfg(test)]
mod tests;
