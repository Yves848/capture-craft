//! Un texte que Jira affiche tel qu'il a été saisi. L'échappement de Markdown n'y vaut rien :
//! la barre oblique n'y protège que `- # * _ + ? ^ ~ | % { } [ ] ( ) ! @`, et s'affiche
//! devant tout autre signe. Règles relevées dans le moteur de Jira 9.12
//! (atlassian-renderer 8.0.33), voir docs/verification-270.md.

/// Les émoticônes entre parenthèses de Jira.
const EMOTICONES: [&str; 19] = [
    "y", "n", "i", "/", "x", "!", "+", "-", "?", "on", "off", "*", "*r", "*g", "*b", "*y", "flag",
    "flagoff", "*n",
];

/// `s` : une ligne sans blanc aux bouts. `debut` : elle ouvre le paragraphe, où commencent
/// les titres, les listes et les tableaux.
pub(super) fn echapper(s: &str, debut: bool) -> String {
    let mut sortie = String::with_capacity(s.len() + 8);
    let mut avant = None;
    for (i, c) in s.char_indices() {
        let suite = &s[i + c.len_utf8()..];
        let apres = suite.chars().next();
        let tete = debut && i == 0;
        // Un signe ouvre une mise en forme quand le texte le suit sans espace.
        let ouvre = apres.is_some_and(|c| !c.is_whitespace());
        let dans_un_mot =
            avant.is_some_and(char::is_alphanumeric) && apres.is_some_and(char::is_alphanumeric);
        let barre = match c {
            '[' => true,
            '*' | '^' | '~' | '!' => tete || ouvre,
            '-' | '_' | '+' => tete || (ouvre && !dans_un_mot),
            '#' | '|' => tete,
            '?' => apres == Some('?'),
            '(' => EMOTICONES
                .iter()
                .any(|e| suite.strip_prefix(e).is_some_and(|r| r.starts_with(')'))),
            _ => false,
        };
        let entite = match c {
            // `\{\{` serait encore lu comme du texte à chasse fixe.
            '{' | '}' => true,
            // Devant un signe, elle l'échapperait. Doublée, elle couperait la ligne.
            '\\' => ouvre && !apres.is_some_and(char::is_alphanumeric),
            ':' | ';' => {
                let visage = suite.strip_prefix('-').unwrap_or(suite);
                visage
                    .strip_prefix(['(', ')', 'D', 'P', 'p'])
                    .is_some_and(|r| !r.starts_with(char::is_alphanumeric))
            }
            'h' => {
                tete && suite.starts_with(|c| ('1'..='6').contains(&c))
                    && suite[1..].starts_with('.')
            }
            'b' => tete && suite.starts_with("q."),
            _ => false,
        };
        if entite {
            sortie.push_str(&format!("&#{};", u32::from(c)));
        } else if c == '&' && apres.is_some_and(|c| c.is_ascii_alphanumeric() || c == '#') {
            sortie.push_str("&amp;");
        } else {
            if barre {
                sortie.push('\\');
            }
            sortie.push(c);
        }
        avant = Some(c);
    }
    sortie
}
