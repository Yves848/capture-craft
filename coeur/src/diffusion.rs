//! Destinations, texte accessible et révisions locales. Les positions sont celles du
//! document vérifié, jamais celles d'une recherche/remplacement sur tout le fichier.
use crate::{ImageRvba, LigneLue, mode_operatoire::echapper};
use correction::Source;
use pulldown_cmark::{Event, LinkType, Options, Parser, Tag, TagEnd};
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
    Ok(format!("![{}]({})", echapper(alt, true), adresse(fichier)?))
}
fn adresse(fichier: &str) -> Bilan<String> {
    nom_sortie(fichier.strip_suffix(".png").ok_or(Refus::Nom)?)?;
    let mut url = String::new();
    for b in fichier.bytes() {
        if b.is_ascii_alphanumeric() || b"-_.".contains(&b) {
            url.push(b as char)
        } else {
            url.push_str(&format!("%{b:02X}"))
        }
    }
    Ok(url)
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
/// Une ligne que Jira affiche telle quelle, pour tout brouillon qui lui est destiné.
pub fn ligne_jira(s: &str) -> String {
    description(s, "<>[]{}|*`\"\\$", jira::echapper)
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
        Cible::Jira => ligne_jira(alt),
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
    /// Le texte alternatif tel qu'il est écrit, signe par signe.
    source: Source,
    genre: LinkType,
}
impl Reference {
    pub fn legende<'a>(&self, s: &'a str) -> &'a str {
        self.contexte.as_ref().map_or("", |r| &s[r.clone()])
    }
}
/// Les extensions communes à GitLab et GitHub qui changent la place d'une image. Un seul jeu
/// pour toute lecture : ce qu'une recherche voit, un retrait doit le voir aussi.
fn lecteur(s: &str) -> Parser<'_> {
    Parser::new_ext(
        s,
        Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_FOOTNOTES,
    )
}
/// Tout ce que le document appelle, images et simples liens, tel qu'écrit.
pub fn cibles(s: &str) -> Bilan<Vec<String>> {
    if s.len() > 4 * 1024 * 1024 {
        return Err(Refus::Limite);
    }
    Ok(lecteur(s)
        .filter_map(|ev| match ev {
            Event::Start(Tag::Image { dest_url, .. } | Tag::Link { dest_url, .. }) => {
                Some(dest_url.into_string())
            }
            _ => None,
        })
        .collect())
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
    for (ev, mut plage) in lecteur(s).into_offset_iter() {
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
                link_type,
                dest_url,
                title,
                ..
            }) => {
                simple = false;
                profondeur += 1;
                if profondeur > 1 {
                    continue;
                }
                if v.len() >= 4096 {
                    return Err(Refus::Limite);
                }
                // `![r][]` : le lecteur s'arrête avant les crochets vides.
                if link_type == LinkType::Collapsed && s[plage.end..].starts_with("[]") {
                    plage.end += 2;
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
                    source: Source::de(plage.start + 2),
                    genre: link_type,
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
            ev if image.is_some() => {
                let r = image.as_mut().unwrap();
                let lu = match &ev {
                    Event::Text(t) | Event::Code(t) => t.as_ref(),
                    // Un retour à la ligne se lit comme une espace.
                    Event::SoftBreak | Event::HardBreak => " ",
                    Event::FootnoteReference(_) => &s[plage.clone()],
                    Event::End(_) => {
                        r.source.clore(plage.end);
                        continue;
                    }
                    _ => continue,
                };
                if r.alt.len() + lu.len() > 4096 {
                    return Err(Refus::Limite);
                }
                r.alt.push_str(lu);
                r.source.ajouter(s, lu, plage)
            }
            // Un appel de note se garde comme le reste du paragraphe.
            Event::Text(_) | Event::FootnoteReference(_) => {}
            _ => simple = false,
        }
    }
    Ok(v)
}
/// Le lien d'une occurrence : seuls l'adresse et les mots changés du texte alternatif sont
/// réécrits. Ce qui en sort est relu, et le texte est échappé en entier si la lecture diffère.
pub fn balise(s: &str, r: &Reference, nom: &str, alt: &str) -> Bilan<String> {
    texte(alt)?;
    let url = adresse(nom)?;
    let titre = if r.titre.is_empty() {
        String::new()
    } else {
        texte(&r.titre)?;
        format!(
            " \"{}\"",
            r.titre
                .replace('&', "&amp;")
                .replace('\\', "\\\\")
                .replace('"', "\\\"")
        )
    };
    // La fin d'un lien en ligne se garde aussi : son titre, ses espaces.
    let relu = |b: &str, alt: &str| {
        matches!(references(b).as_deref(), Ok([lue]) if lue.plage == (0..b.len())
            && lue.url == url
            && lue.alt == alt
            && lue.titre == r.titre)
    };
    let fin = (r.genre == LinkType::Inline)
        .then(|| fin_du_lien(&s[r.source.fin()..r.plage.end]))
        .flatten()
        .filter(|fin| relu(&format!("![x]({url}{fin}"), "x"))
        .map_or_else(|| format!("{titre})"), str::to_owned);
    let texte = r.source.corriger(s, alt, |mots, _| echapper(mots, true));
    let b = format!("![{texte}]({url}{fin}");
    // Un texte intact garde jusqu'à ses retours à la ligne dans une citation, qu'on ne peut
    // pas relire hors d'elle.
    Ok(if alt == r.alt || relu(&b, alt) {
        b
    } else {
        format!("![{}]({url}{fin}", echapper(alt, true))
    })
}
/// Ce qui suit l'adresse dans `](adresse "titre")`.
fn fin_du_lien(s: &str) -> Option<&str> {
    let s = s.strip_prefix("](")?.trim_start();
    let mut signes = s.char_indices();
    if s.starts_with('<') {
        while let Some((i, c)) = signes.next() {
            match c {
                '\\' => drop(signes.next()),
                '>' => return Some(&s[i + 1..]),
                _ => {}
            }
        }
        return None;
    }
    let mut ouvertes = 0;
    while let Some((i, c)) = signes.next() {
        match c {
            '\\' => drop(signes.next()),
            '(' => ouvertes += 1,
            ')' if ouvertes == 0 => return Some(&s[i..]),
            ')' => ouvertes -= 1,
            c if c.is_whitespace() => return Some(&s[i..]),
            _ => {}
        }
    }
    None
}
/// Une légende corrigée. Le champ montre la source du paragraphe : ce qui n'a pas changé y
/// reste, le reste s'affiche tel qu'il a été saisi.
fn legende(ancienne: &str, nouvelle: &str) -> Bilan<String> {
    texte(nouvelle)?;
    let sure = |s: &str, tete: bool| {
        description(s, "<>[]|*`\"\\$", |s, debut| {
            if tete && debut {
                echapper(s, true)
            } else {
                // Une lettre devant : ni puce ni numéro au milieu d'une ligne.
                echapper(&format!("x{s}"), true).split_off(1)
            }
        })
    };
    let corrigee = Source::brute(ancienne).corriger(ancienne, nouvelle, sure);
    Ok(if simple(&corrigee) {
        corrigee
    } else {
        sure(nouvelle, true)
    })
}
/// Un seul paragraphe, et rien que du texte : la règle de `references` pour une légende.
fn simple(s: &str) -> bool {
    let mut blocs = 0;
    lecteur(s).all(|ev| match ev {
        Event::Start(Tag::Paragraph) => {
            blocs += 1;
            blocs == 1
        }
        Event::End(TagEnd::Paragraph) | Event::Text(_) | Event::FootnoteReference(_) => true,
        _ => false,
    })
}
pub fn modifier(s: &str, changements: &[(&Reference, &str, &str, &str)]) -> Bilan<String> {
    let mut morceaux = vec![];
    for &(r, nom, alt, nouvelle) in changements {
        morceaux.push((r.plage.clone(), balise(s, r, nom, alt)?));
        let ancienne = r.legende(s);
        if nouvelle != ancienne {
            let plage = r.contexte.clone().ok_or(Refus::Choix)?;
            morceaux.push((plage, legende(ancienne, nouvelle)?));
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

mod correction;
mod jira;
#[cfg(test)]
mod tests;
