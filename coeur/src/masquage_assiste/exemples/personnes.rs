//! Les écritures sous lesquelles une personne déjà connue de la série peut revenir :
//! « Martin, Jean », `jean.martin`, « J. Martin », « Martin » seul.
//!
//! Une écriture qui porte le prénom et le nom désigne la personne. Une écriture qui n'en
//! porte qu'un morceau ne suffit pas à la désigner, mais ne doit pas passer sans être vue :
//! elle est relevée, et la correspondance reste à choisir.
use super::{Donnee, Nature, cle};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::LazyLock;

/// De la plus sûre à la moins sûre : l'ordre départage deux lectures du même texte.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub(super) enum Forme {
    /// Le prénom et le nom, tels que les donne un courriel.
    Adresse,
    /// Le prénom et le nom, tels qu'ils ont été lus.
    Complete,
    /// Les mêmes, sans rien entre eux : `jeanmartin`.
    Collee,
    /// Le nom d'abord : « Martin, Jean », `martin.jean`.
    Inversee,
    /// Un courriel dont la partie locale est d'un seul mot : `lmartin`.
    Boite,
    /// « J. Martin », `jmartin`, « Martin J. ».
    Initiale,
    /// « Jean M. ».
    Abregee,
    /// « J.M. ».
    Initiales,
    /// Un seul des mots : « Martin », « Van den Bossche ».
    Seule,
}
impl Forme {
    /// Assez précise pour choisir d'office la personne, quand une seule répond. Une boîte
    /// `jean@…` donne l'identifiant `jean`, mais pas à coup sûr le « Jean » d'une phrase.
    pub(super) fn sure(self, nature: Nature) -> bool {
        self < Forme::Initiales && !(self == Forme::Boite && nature == Nature::Nom)
    }
}

/// Une particule prolonge le mot qui la suit. « Van den Bossche » est un nom, pas trois.
const PARTICULES: &str = "van von vander vanden den der de du des la le el al ten ter dos da das del della di zu zum ben und t d";
/// Les mots courants d'une interface ou d'une légende, en français, en anglais et un peu en
/// néerlandais, sans accent ni capitale : « Contacter Noé Vidal », « Order History ». Ils ne
/// désignent personne. Un mot absent de la liste donne au pire un doute de trop. Un
/// patronyme qui y entrerait ne serait plus signalé quand il est écrit seul.
const ORDINAIRES: &str = include_str!("ordinaires.txt");
static PARTICULE: LazyLock<HashSet<&str>> =
    LazyLock::new(|| PARTICULES.split_whitespace().collect());
static ORDINAIRE: LazyLock<HashSet<&str>> =
    LazyLock::new(|| ORDINAIRES.split_whitespace().collect());

/// `s` ne contient que des mots ordinaires : le retirer d'un nom n'en montre rien. Un mot de
/// deux lettres ne l'est qu'en minuscules : « An » et « Le » sont aussi des noms.
pub(super) fn ordinaire(s: &str) -> bool {
    // Un accent écrit à part (« e » puis U+0301) ne coupe pas un mot.
    s.split(|c: char| !c.is_alphanumeric() && !('\u{300}'..='\u{36f}').contains(&c))
        .filter(|m| !m.is_empty())
        .all(|m| {
            let minuscule = m.starts_with(char::is_lowercase);
            (ORDINAIRE.contains(cle(m).as_str()) && (minuscule || m.chars().count() > 2))
                || (minuscule && PARTICULE.contains(cle(m).as_str()))
        })
}
/// Un mot assez long et assez rare pour désigner quelqu'un à lui seul.
fn parlant(m: &str) -> bool {
    m.chars().count() >= 3 && !ORDINAIRE.contains(m) && !PARTICULE.contains(m)
}

/// Les titres de civilité, et ce qu'ils disent : un monsieur n'est pas une madame. « M. »
/// peut aussi être l'initiale d'un prénom : il ne décide de rien.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Civilite {
    Incertaine,
    Monsieur,
    Madame,
    Titre,
}
pub(super) const CIVILITES: &str = r"MM?\.|(?:Mr|Mrs|Ms|Mmes?|Mlles?|Mgr|Dre?|Pre?|Prof|Me|Dhr|Mevr|Mw|Mej)\b\.?|(?i:monsieur|messieurs|madame|mesdames|mademoiselle|maître|docteur|professeur|mijnheer|meneer|de heer|mevrouw|mejuffrouw|mister|miss|doctor|professor)\b";
/// La civilité en tête de `s`, sa forme commune, et le nom qui la suit.
pub(super) fn civilite(s: &str) -> Option<(Civilite, &'static str, &str)> {
    static TETE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(&format!(r"^\s*(MM?|{CIVILITES})\s+(\S.*)$")).unwrap());
    let c = TETE.captures(s)?;
    let (genre, forme) = match cle(&c[1]).as_str() {
        "m" | "mm" => (Civilite::Incertaine, "m"),
        "mr" | "monsieur" | "messieurs" | "mgr" | "dhr" | "mijnheer" | "meneer" | "deheer"
        | "mister" => (Civilite::Monsieur, "mr"),
        "dr" | "dre" | "docteur" | "doctor" => (Civilite::Titre, "dr"),
        "pr" | "pre" | "prof" | "professeur" | "professor" => (Civilite::Titre, "pr"),
        "me" | "maitre" => (Civilite::Titre, "me"),
        _ => (Civilite::Madame, "mme"),
    };
    Some((genre, forme, c.get(2).unwrap().as_str()))
}

/// Les mots d'un nom lu, réduits pour se comparer : sans civilité, sans ce qui l'entoure, une
/// particule jointe à ce qu'elle introduit.
pub(super) fn mots_du_nom(s: &str) -> Vec<String> {
    let s = civilite(s).map_or(s, |(_, _, reste)| reste);
    let mut mots: Vec<&str> = s.split_whitespace().collect();
    // « Compte de Camille Roy » : le « de » qui reste en tête n'introduit pas un nom.
    while mots.first().is_some_and(|m| ordinaire(m)) {
        mots.remove(0);
    }
    while mots.last().is_some_and(|m| ordinaire(m)) {
        mots.pop();
    }
    let mut v = vec![];
    let mut tete = String::new();
    for m in mots {
        let k = cle(m);
        tete.push_str(&k);
        if !PARTICULE.contains(k.as_str()) && !tete.is_empty() {
            v.push(std::mem::take(&mut tete));
        }
    }
    if !tete.is_empty() {
        v.push(tete)
    }
    v
}

/// Un seul mot fait-il une personne ? « Mme Dupont », oui. « Order History », lu comme un
/// nom et réduit à « History », non : chaque « History » de la série deviendrait un doute.
fn personne_seule(s: &str) -> bool {
    civilite(s).is_some() || !s.split_whitespace().any(ordinaire)
}

/// Tout ce qui peut désigner la personne de `d`, et sous quelle forme.
pub(super) fn formes(d: &Donnee) -> Vec<(Forme, String)> {
    let adresse = d.nature == Nature::Courriel;
    let mots: Vec<String> = match d.nature {
        Nature::Courriel => {
            let local = d.valeur.split('@').next().unwrap_or_default();
            let local = local.split('+').next().unwrap_or_default();
            local
                .split(['.', '_'])
                .map(cle)
                .filter(|m| !m.is_empty())
                .collect()
        }
        Nature::Nom => mots_du_nom(&d.valeur),
        _ => return vec![],
    };
    let mut f = vec![];
    let sans_chiffres = |m: &str| m.trim_end_matches(char::is_numeric).to_owned();
    if mots.len() >= 2 {
        let tout = mots.concat();
        f.push((
            if adresse {
                Forme::Adresse
            } else {
                Forme::Complete
            },
            tout.clone(),
        ));
        // « Log In » lu comme un nom ne fait pas de chaque « login » une personne.
        if mots.iter().all(|m| parlant(m)) || (adresse && mots.iter().any(|m| parlant(m))) {
            f.push((Forme::Collee, tout));
        }
        let (premier, dernier) = (&mots[0], &mots[mots.len() - 1]);
        // Rien ne dit lequel des mots est le prénom : le courriel et la liste triée d'un
        // annuaire commencent souvent par le nom.
        for (prenom, nom, inverse) in [
            (
                premier,
                mots[1..].concat(),
                mots[1..].concat() + premier.as_str(),
            ),
            (
                dernier,
                mots[..mots.len() - 1].concat(),
                dernier.clone() + &mots[..mots.len() - 1].concat(),
            ),
        ] {
            let (p, n) = (sans_chiffres(prenom), sans_chiffres(&nom));
            f.push((Forme::Inversee, inverse));
            let (Some(i), Some(j)) = (p.chars().next(), n.chars().next()) else {
                continue;
            };
            if parlant(&n) {
                f.push((Forme::Initiale, format!("{i}{n}")));
                f.push((Forme::Initiale, format!("{n}{i}")));
            }
            if parlant(&p) {
                f.push((Forme::Abregee, format!("{p}{j}")));
            }
            f.push((Forme::Initiales, format!("{i}{j}")));
        }
        if mots.len() > 2 && parlant(dernier) {
            f.extend(
                premier
                    .chars()
                    .next()
                    .map(|i| (Forme::Initiale, format!("{i}{dernier}"))),
            );
        }
    }
    if let ([seul], true) = (mots.as_slice(), adresse) {
        if parlant(seul) {
            f.push((Forme::Boite, seul.clone()));
        }
    } else if mots.len() >= 2 || personne_seule(&d.valeur) {
        for m in &mots {
            let m = sans_chiffres(m);
            if parlant(&m) {
                f.push((Forme::Seule, m));
            }
        }
        // « Bossche » pour « Van den Bossche ».
        if d.nature == Nature::Nom {
            for m in d.valeur.split_whitespace().map(cle) {
                if parlant(&m) && mots.iter().any(|n| n.len() > m.len() && n.ends_with(&m)) {
                    f.push((Forme::Seule, m));
                }
            }
        }
    }
    f.sort();
    f.dedup();
    f
}

/// Une écriture trouvée dans un texte.
pub(super) struct Trouvee {
    pub(super) plage: Range<usize>,
    pub(super) nature: Nature,
    pub(super) forme: Forme,
}
#[derive(Default)]
pub(super) struct Formes(HashMap<String, Vec<Forme>>);
impl Formes {
    pub(super) fn ajouter(&mut self, d: &Donnee) {
        for (forme, k) in formes(d) {
            let v = self.0.entry(k).or_default();
            if !v.contains(&forme) {
                v.push(forme)
            }
        }
    }
    /// Toutes les positions possibles, dans l'ordre où les préférer. « Compte de Camille
    /// Roy » contient plusieurs noms possibles : un courriel concordant l'emporte, puis le
    /// nom le plus court déjà rencontré, puis l'abrégé le plus long.
    pub(super) fn chercher(&self, s: &str, occupe: &[Range<usize>]) -> Vec<Trouvee> {
        static ATOMES: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"[\p{L}\p{M}]+|\p{N}+").unwrap());
        if self.0.is_empty() {
            return vec![];
        }
        let atomes: Vec<Range<usize>> = ATOMES.find_iter(s).map(|m| m.range()).collect();
        let libre = |a: &Range<usize>| !occupe.iter().any(|r| r.start < a.end && a.start < r.end);
        let mut trouvees = vec![];
        for i in 0..atomes.len() {
            let mut k = String::new();
            let mut virgule = false;
            for j in i..(i + 10).min(atomes.len()) {
                if !libre(&atomes[j]) {
                    break;
                }
                if j > i {
                    match joint(
                        &s[atomes[j - 1].clone()],
                        &s[atomes[j - 1].end..atomes[j].start],
                    ) {
                        Some(v) if !(v && virgule) => virgule |= v,
                        _ => break,
                    }
                }
                k.push_str(&cle(&s[atomes[j].clone()]));
                let Some(formes) = self.0.get(&k) else {
                    continue;
                };
                for &forme in formes {
                    if let Some((plage, nature)) =
                        admise(forme, s, &atomes[i..=j], atomes.get(j + 1), virgule)
                    {
                        let n = (j - i) as isize;
                        let n = if forme <= Forme::Complete { n } else { -n };
                        trouvees.push((
                            forme,
                            n,
                            Trouvee {
                                plage,
                                nature,
                                forme,
                            },
                        ));
                    }
                }
            }
        }
        trouvees.sort_by_key(|(f, n, _)| (*f, *n));
        trouvees.into_iter().map(|(_, _, t)| t).collect()
    }
}

/// Ce qui peut séparer deux morceaux d'un même nom, et si c'est une virgule. Un point suivi
/// d'une espace finit une phrase, sauf après une initiale.
fn joint(avant: &str, entre: &str) -> Option<bool> {
    let initiale = avant.chars().count() == 1;
    match entre {
        "" | "-" | "_" | "." | "'" | "’" => Some(false),
        _ if entre.chars().all(char::is_whitespace) => Some(false),
        ".-" if initiale => Some(false),
        _ => match entre.strip_prefix(['.', ',']) {
            Some(r) if r.chars().all(char::is_whitespace) => {
                if entre.starts_with(',') {
                    Some(true)
                } else {
                    initiale.then_some(false)
                }
            }
            _ => None,
        },
    }
}

/// `atomes` écrivent-ils vraiment `forme` dans `s` ? Rend la plage à couvrir et la nature.
fn admise(
    forme: Forme,
    s: &str,
    atomes: &[Range<usize>],
    suivant: Option<&Range<usize>>,
    virgule: bool,
) -> Option<(Range<usize>, Nature)> {
    let n = atomes.len();
    let (debut, mut fin) = (atomes[0].start, atomes[n - 1].end);
    let avant = s[..debut].chars().next_back();
    let apres = s[fin..].chars().next();
    let capitale = |a: &Range<usize>| s[a.clone()].starts_with(char::is_uppercase);
    let lettre = |a: &Range<usize>| s[a.clone()].chars().count() == 1 && capitale(a);
    let espace = |k: usize| s[atomes[k].end..atomes[k + 1].start].contains(char::is_whitespace);
    // « Jean » dans « Jean-Luc », « Martin » dans « Saint-Martin ». Mais « PC-MARTIN » nomme
    // quelqu'un.
    let titre = |a: &str| a.starts_with(char::is_uppercase) && a.contains(char::is_lowercase);
    let compose = || {
        let mot_avant = s[..debut]
            .strip_suffix('-')
            .map(|r| r.rsplit(|c: char| !c.is_alphabetic()).next().unwrap());
        let mot_apres = (apres == Some('-'))
            .then_some(suivant)
            .flatten()
            .filter(|a| a.start == fin + 1)
            .map(|a| &s[a.clone()]);
        mot_avant.is_some_and(titre) || mot_apres.is_some_and(titre)
    };
    let admise = match forme {
        Forme::Adresse | Forme::Complete => n >= 2 && !virgule,
        Forme::Collee => n == 1,
        Forme::Inversee => n >= 2,
        Forme::Boite => !virgule,
        // « Il a Martin au bout du fil » : une lettre détachée n'est une initiale qu'en
        // capitale.
        Forme::Initiale => {
            !virgule
                && (0..n).all(|k| {
                    let detachee = k > 0 && espace(k - 1) || k + 1 < n && espace(k);
                    capitale(&atomes[k]) || !detachee || s[atomes[k].clone()].chars().count() > 1
                })
        }
        // « Jean M’a dit » n'abrège rien.
        Forme::Abregee => {
            !virgule
                && n >= 2
                && capitale(&atomes[0])
                && lettre(&atomes[n - 1])
                && !matches!(apres, Some('\'' | '’'))
        }
        Forme::Initiales => {
            n == 2
                && atomes.iter().all(lettre)
                && s[atomes[0].end..].starts_with('.')
                && apres == Some('.')
        }
        Forme::Seule => {
            !virgule
                && (atomes.iter().any(capitale) || matches!(avant, Some('/' | '\\' | '~' | '@')))
                && !compose()
        }
    };
    if !admise {
        return None;
    }
    // Le point d'une abréviation en fait partie, celui d'une fin de phrase non.
    let abrege = lettre(&atomes[n - 1]) && apres == Some('.');
    if abrege
        && (forme == Forme::Initiales || s[fin + 1..].trim_start().starts_with(char::is_lowercase))
    {
        fin += 1;
    }
    let brut = &s[debut..fin];
    let mut nature = if !brut.contains(|c: char| c.is_whitespace() || c == ',')
        && forme != Forme::Initiales
        && (brut.starts_with(char::is_lowercase)
            || brut.contains('_')
            || (n == 1 && matches!(forme, Forme::Collee | Forme::Boite | Forme::Initiale)))
    {
        Nature::Identifiant
    } else {
        Nature::Nom
    };
    // Le numéro collé à un identifiant en fait partie : `jean.martin2`.
    if let Some(a) = suivant
        && a.start == fin
        && s[a.clone()].starts_with(char::is_numeric)
    {
        fin = a.end;
        nature = Nature::Identifiant;
    }
    Some((debut..fin, nature))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Un de ces noms dans la liste, et « Dupont conteste » passerait sans rien dire.
    #[test]
    fn aucun_prenom_ni_patronyme_courant_n_est_un_mot_ordinaire() {
        let noms = "Adam Albert Alexandre Alice Amélie André Anna Anne Antoine Arnaud Arthur \
            Aurélie Baptiste Benoît Bernard Bertrand Camille Caroline Catherine Cécile Céline \
            Charles Charlotte Chloé Christian Christophe Claire Claude Clément Damien Daniel \
            David Denis Didier Dominique Dirk Édouard Élise Élodie Emma Éric Étienne Eva Fabrice \
            Florence France François Frédéric Gabriel Geert Georges Gérard Gilles Grégory \
            Guillaume Guy Hélène Henri Hugo Isabelle Jacques Jan Jean Jeanne Jérôme Joseph Jules \
            Julie Julien Karel Karim Laura Laurence Laurent Léa Léon Lola Louis Louise Luc Lucas \
            Marc Marcel Margot Marie Mark Martin Mathieu Max Michel Mohamed Nadia Nathalie Nicolas \
            Noah Noé Olivier Pascal Patrick Paul Philippe Pierre Rachid René Robert Roger Rose \
            Sarah Sébastien Serge Simon Sophie Stéphane Sylvie Théo Thierry Thomas Valérie \
            Victor Vincent Virginie Willem Xavier Zoé \
            Adams Baert Baker Bauwens Blanc Boulanger Brown Carpentier Chevalier Claes Collard \
            Cools Cooper Cuvelier Declercq Delvaux Desmet Dubois Dupont Dupuis Durand Evrard \
            Fontaine Fournier Garcia Girard Goossens Grand Hendrickx Henry Hermans Jacobs Janssens \
            Johnson Jones Lambert Leclercq Lefebvre Legrand Lejeune Lemaire Leroy Maes Marchal \
            Marchand Marin Martens Masson Mercier Mertens Meunier Michaux Miller Moreau Morel \
            Nguyen Noël Parker Peeters Petit Pauwels Renard Richard Rousseau Roy Segers Smets \
            Smith Taylor Thys Vidal Walker West White Willems Williams Wilson Wouters Young";
        for nom in noms.split_whitespace() {
            assert!(parlant(&cle(nom)), "{nom}");
        }
    }
}
