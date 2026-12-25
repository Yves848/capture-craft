//! Le masquage assisté (issue #62, ADR 0049) : ce que la lecture d'une image propose de
//! masquer.
//!
//! Le moteur du système lit le texte de l'image, mot par mot, chacun avec son cadre
//! ([`LigneLue`]). Le cœur y cherche, par motifs, ce qui ne doit pas sortir d'une capture —
//! courriels, adresses IP, jetons et mots de passe, numéros de téléphone, de carte ou de
//! compte — et propose pour chacun la zone des mots qui le portent, une marge autour. Les
//! motifs et les zones vivent ici, pas dans le code de chaque système : un même texte lu donne
//! les mêmes propositions sous macOS et sous Windows, et tout s'éprouve sous Linux, sans
//! moteur.
//!
//! **Une proposition n'est qu'une proposition.** Le cœur ne masque rien : l'éditeur montre les
//! zones, on coche ce qu'on masque, et chaque masque posé est un aplat ou une mosaïque
//! ordinaire. Ce que la lecture ne voit pas — un texte trop petit, penché, pris dans une image —
//! n'est pas proposé, et rien ici ne prétend le contraire : il n'y a pas de « tout est
//! masqué ».
//!
//! **La zone est celle de mots entiers.** Un secret collé à autre chose — `mdp=hunter2`,
//! `<jean@exemple.test>` — fait masquer le mot entier : le cadre d'un mot est ce que les deux
//! moteurs donnent de même, et masquer un peu trop vaut mieux que laisser un bout du secret.
//!
//! **Les motifs préfèrent proposer trop que trop peu**, sans noyer la liste : un numéro de
//! version n'est pas une adresse IP, une date suivie d'une heure n'est pas un téléphone, un
//! chemin n'est pas un jeton. Ce qui se vérifie se vérifie — la clé d'un IBAN, celle d'un
//! numéro de carte — ; le reste se juge à l'œil, puisque rien n'est masqué sans être montré.

pub mod exemples;
use std::net::Ipv6Addr;

use crate::lecture::en_ordre_de_lecture;
use crate::{Annotation, ImageRvba, LigneLue, RectPx, masque};

/// Ce qu'une proposition masquerait.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Genre {
    Courriel,
    /// Une adresse IPv4 ou IPv6, son port ou son préfixe compris.
    AdresseIp,
    /// Un jeton d'accès, une clé d'API, un mot de passe : ce que dit son préfixe, sa forme, ou
    /// le mot qui le précède.
    Jeton,
    /// Un numéro de téléphone, de carte de paiement ou de compte (IBAN).
    Numero,
}

impl Genre {
    pub const TOUS: [Genre; 4] = [
        Genre::Courriel,
        Genre::AdresseIp,
        Genre::Jeton,
        Genre::Numero,
    ];
}

/// Une zone que la lecture propose de masquer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proposition {
    pub genre: Genre,
    /// Ce qui a été lu, tel que lu : ce que l'éditeur montre dans sa liste.
    pub texte: String,
    /// Les mots qui le portent, une marge autour, en pixels de l'image lue, sur la grille
    /// des pixels et dans l'image : ce que le masque couvrira.
    pub zone: RectPx,
    /// L'encre des mots : le rectangle de ce qui, dans leur cadre, se détache du fond. C'est
    /// ce qu'un masque déjà posé doit couvrir pour que le secret soit déjà masqué
    /// ([`deja_masquee`]) : un masque tracé à la main serre les lettres, et le cadre qu'un
    /// moteur donne à un mot les déborde — de 1 à 4 pixels sur l'image de l'essai, lue par
    /// Vision. Sans encre qui se détache — un texte pâle, un fond qui n'est pas uni —, le
    /// cadre des mots entier.
    pub encre: RectPx,
}

/// Les zones à proposer dans `image`, d'après les lignes que son moteur y a lues : dans
/// l'ordre de lecture, de haut en bas puis de gauche à droite, une seule par zone.
pub fn proposer(lignes: &[LigneLue], image: &ImageRvba) -> Vec<Proposition> {
    let (largeur, hauteur) = (image.largeur(), image.hauteur());
    let observations: Vec<Observation> = lignes.iter().map(Observation::de).collect();
    let mut trouvees: Vec<Vec<Trouvaille>> = observations.iter().map(chercher).collect();
    // Une étiquette ouverte en bout de ligne — « Mot de passe : » — trouve sa valeur dans la
    // ligne suivante de la même rangée : un formulaire, un tableau.
    let rangees = en_ordre_de_lecture(
        lignes
            .iter()
            .enumerate()
            .filter(|(i, _)| !observations[*i].chars.is_empty())
            .map(|(i, l)| (l.cadre, i)),
    );
    for rangee in rangees {
        for paire in rangee.windows(2) {
            let (a, b) = (paire[0], paire[1]);
            if !etiquette_ouverte(&observations[a].chars) {
                continue;
            }
            let mots = mots_de(&observations[b].chars);
            if let Some(valeur) = valeur_apres(&observations[b].chars, &mots, 0) {
                trouvees[b].push(Trouvaille {
                    genre: Genre::Jeton,
                    rang: RANG_MOT_CLE,
                    debut: valeur.0,
                    fin: valeur.1,
                });
            }
        }
    }
    let mut propositions: Vec<Proposition> = Vec::new();
    for (observation, trouvailles) in observations.iter().zip(trouvees) {
        for t in retenir(trouvailles) {
            let Some((mots, zone)) = observation.cadres(t.debut, t.fin, largeur, hauteur) else {
                continue;
            };
            if propositions.iter().any(|p| p.zone == zone) {
                continue;
            }
            propositions.push(Proposition {
                genre: t.genre,
                texte: observation.chars[t.debut..t.fin].iter().collect(),
                zone,
                encre: encre(image, mots),
            });
        }
    }
    propositions.sort_by_key(|p| (p.zone.y, p.zone.x));
    propositions
}

/// `zone` est-elle déjà entièrement sous les masques qui détruisent — aplats et mosaïques —
/// parmi `annotations`, dans une image de `largeur` × `hauteur` ? Une pixelisation n'y compte
/// pas : elle garde la teinte de ce qu'elle couvre. Une zone hors de l'image n'a rien à
/// masquer. On lui donne l'encre d'une proposition, [`Proposition::encre`].
pub fn deja_masquee(zone: RectPx, annotations: &[Annotation], largeur: u32, hauteur: u32) -> bool {
    let Some((x0, y0, x1, y1)) = zone.dans(largeur, hauteur) else {
        return true;
    };
    let l = (x1 - x0) as usize;
    let mut couvert = vec![false; l * (y1 - y0) as usize];
    for annotation in annotations {
        let Annotation::Masque {
            zone: masque,
            motif,
        } = annotation
        else {
            continue;
        };
        if !motif.detruit() {
            continue;
        }
        masque::segments(masque, largeur, hauteur, |y, a, b| {
            if y < y0 || y >= y1 {
                return;
            }
            let rangee = (y - y0) as usize * l;
            for x in a.max(x0)..b.min(x1) {
                couvert[rangee + (x - x0) as usize] = true;
            }
        });
    }
    couvert.iter().all(|&c| c)
}

/// Le rectangle de l'encre dans `cadre` : les pixels qui s'écartent du fond de plus de
/// [`ENCRE_SEUIL`] sur l'un des canaux. Le fond est la couleur la plus fréquente du cadre —
/// les traits d'un mot occupent moins de place que ce qui les entoure. Sans encre, le cadre
/// entier.
///
/// On ne cherche pas au-delà du cadre que le moteur donne au mot : deux pixels de plus
/// prenaient, sur l'image de l'essai, la dernière colonne du deux-points de « session : »,
/// cinq pixels avant le `s` de `sk_test_…` — et le masque tracé à la main sur le jeton
/// passait pour ne pas le couvrir.
fn encre(image: &ImageRvba, cadre: RectPx) -> RectPx {
    let (x0, y0) = (cadre.x, cadre.y);
    let x1 = (cadre.x + cadre.largeur).min(image.largeur());
    let y1 = (cadre.y + cadre.hauteur).min(image.hauteur());
    let mut comptes: std::collections::HashMap<[u8; 3], usize> = std::collections::HashMap::new();
    for y in y0..y1 {
        for x in x0..x1 {
            let [r, v, b, _] = image.pixel(x, y);
            *comptes.entry([r, v, b]).or_default() += 1;
        }
    }
    let Some(fond) = comptes.into_iter().max_by_key(|&(_, n)| n).map(|(c, _)| c) else {
        return cadre;
    };
    let mut etendue: Option<(u32, u32, u32, u32)> = None;
    for y in y0..y1 {
        for x in x0..x1 {
            let p = image.pixel(x, y);
            let ecart = (0..3).map(|i| p[i].abs_diff(fond[i])).max().unwrap_or(0);
            if ecart > ENCRE_SEUIL {
                etendue = Some(match etendue {
                    None => (x, y, x + 1, y + 1),
                    Some((a, b, c, d)) => (a.min(x), b.min(y), c.max(x + 1), d.max(y + 1)),
                });
            }
        }
    }
    match etendue {
        Some((a, b, c, d)) => RectPx {
            x: a,
            y: b,
            largeur: c - a,
            hauteur: d - b,
        },
        None => cadre,
    }
}

/// L'écart au fond, sur un canal, au-delà duquel un pixel est de l'encre. L'anticrénelage
/// pâle des bords des lettres reste en deçà : il ne dit rien du secret.
const ENCRE_SEUIL: u8 = 64;

// --- Les lignes lues ------------------------------------------------------------------------

/// Une ligne lue, faite pour les motifs : son texte en caractères, les mots joints d'une
/// espace, et la place de chaque mot dans ce texte et dans l'image.
struct Observation {
    chars: Vec<char>,
    /// `(début, fin, cadre)` : les caractères `début..fin` sont dans `cadre`.
    mots: Vec<(usize, usize, [f32; 4])>,
}

impl Observation {
    fn de(ligne: &LigneLue) -> Observation {
        let mut chars = Vec::new();
        let mut mots = Vec::new();
        let morceaux: Vec<(&str, [f32; 4])> = if ligne.mots.is_empty() {
            vec![(ligne.texte.as_str(), ligne.cadre)]
        } else {
            ligne
                .mots
                .iter()
                .map(|m| (m.texte.as_str(), m.cadre))
                .collect()
        };
        for (texte, cadre) in morceaux {
            let texte = texte.trim();
            if texte.is_empty() || !cadre.iter().all(|v| v.is_finite()) {
                continue;
            }
            if !chars.is_empty() {
                chars.push(' ');
            }
            let debut = chars.len();
            chars.extend(texte.chars());
            mots.push((debut, chars.len(), cadre));
        }
        Observation { chars, mots }
    }

    /// Le cadre des mots qui portent les caractères `debut..fin`, puis leur zone : ce cadre,
    /// une marge autour — un quart de leur hauteur sur les côtés, une part plus mince en haut
    /// et en bas : le cadre d'un moteur ne serre pas toujours ses lettres, et l'anticrénelage
    /// déborde. Arrondis vers le dehors à la grille des pixels, bornés à l'image ; `None` si
    /// rien n'en reste.
    fn cadres(
        &self,
        debut: usize,
        fin: usize,
        largeur: u32,
        hauteur: u32,
    ) -> Option<(RectPx, RectPx)> {
        let mut union: Option<[f32; 4]> = None;
        for &(a, b, [x, y, l, h]) in &self.mots {
            if a < fin && debut < b {
                let (x1, y1) = (x + l.max(0.0), y + h.max(0.0));
                union = Some(match union {
                    None => [x, y, x1, y1],
                    Some(u) => [u[0].min(x), u[1].min(y), u[2].max(x1), u[3].max(y1)],
                });
            }
        }
        let [x0, y0, x1, y1] = union?;
        let h = y1 - y0;
        let (mx, my) = (
            (MARGE_LATERALE * h).max(MARGE_MIN),
            (MARGE_VERTICALE * h).max(MARGE_MIN),
        );
        let borne = |v: f32, max: u32| v.clamp(0.0, max as f32) as u32;
        let rect = |(mx, my): (f32, f32)| {
            let (a, b) = (
                borne((x0 - mx).floor(), largeur),
                borne((x1 + mx).ceil(), largeur),
            );
            let (c, d) = (
                borne((y0 - my).floor(), hauteur),
                borne((y1 + my).ceil(), hauteur),
            );
            (b > a && d > c).then_some(RectPx {
                x: a,
                y: c,
                largeur: b - a,
                hauteur: d - c,
            })
        };
        Some((rect((0.0, 0.0))?, rect((mx, my))?))
    }
}

/// La marge d'une zone sur ses côtés, en part de la hauteur des mots.
const MARGE_LATERALE: f32 = 0.25;
/// La marge d'une zone en haut et en bas, en part de la hauteur des mots.
const MARGE_VERTICALE: f32 = 0.15;
/// La plus petite marge, en pixels.
const MARGE_MIN: f32 = 2.0;

/// Ce qu'un motif a trouvé dans une ligne : les caractères `debut..fin`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Trouvaille {
    genre: Genre,
    /// Qui l'emporte quand deux trouvailles se chevauchent : la plus petite. Un motif sûr de
    /// lui — un courriel, un préfixe de jeton connu — passe devant un motif qui devine.
    rang: u8,
    debut: usize,
    fin: usize,
}

const RANG_COURRIEL: u8 = 0;
const RANG_JETON_CONNU: u8 = 1;
const RANG_ADRESSE_IP: u8 = 2;
const RANG_NUMERO_VERIFIE: u8 = 3;
const RANG_TELEPHONE: u8 = 4;
const RANG_JETON_DEVINE: u8 = 5;
const RANG_MOT_CLE: u8 = 6;

/// Toutes les trouvailles d'une ligne, avant qu'elles ne se départagent.
pub(crate) fn sensible(texte: &str) -> bool {
    !chercher(&Observation {
        chars: texte.chars().collect(),
        mots: vec![],
    })
    .is_empty()
}

fn chercher(observation: &Observation) -> Vec<Trouvaille> {
    let c = &observation.chars;
    let mots = mots_de(c);
    let mut t = Vec::new();
    courriels(c, &mut t);
    jetons_connus(c, &mut t);
    adresses_v4(c, &mut t);
    adresses_v6(c, &mut t);
    ibans(c, &mots, &mut t);
    numeros(c, &mut t);
    jetons_devines(c, &mots, &mut t);
    mots_cles(c, &mots, &mut t);
    t
}

/// Les trouvailles qui ne se chevauchent pas, la plus sûre d'abord.
fn retenir(mut trouvailles: Vec<Trouvaille>) -> Vec<Trouvaille> {
    trouvailles.sort_by_key(|t| (t.rang, t.debut, std::cmp::Reverse(t.fin)));
    let mut retenues: Vec<Trouvaille> = Vec::new();
    for t in trouvailles {
        if retenues
            .iter()
            .all(|r| r.fin <= t.debut || t.fin <= r.debut)
        {
            retenues.push(t);
        }
    }
    retenues.sort_by_key(|t| t.debut);
    retenues
}

/// Les mots d'un texte : ce qu'y séparent les espaces, en `(début, fin)`.
fn mots_de(c: &[char]) -> Vec<(usize, usize)> {
    let mut mots = Vec::new();
    let mut debut = None;
    for (i, ch) in c.iter().enumerate() {
        match (ch.is_whitespace(), debut) {
            (true, Some(d)) => {
                mots.push((d, i));
                debut = None;
            }
            (false, None) => debut = Some(i),
            _ => {}
        }
    }
    if let Some(d) = debut {
        mots.push((d, c.len()));
    }
    mots
}

/// Ce qui ouvre un mot sans en être : guillemets, parenthèses.
const OUVRANTS: &[char] = &['"', '\'', '«', '‹', '(', '[', '{', '<', '“', '‘', '`'];
/// Ce qui le ferme, ou finit la phrase.
const FERMANTS: &[char] = &[
    '"', '\'', '»', '›', ')', ']', '}', '>', '”', '’', '`', ',', ';', '.', '!', '?', ':', '…',
];

/// Le mot `(a, b)` sans la ponctuation qui l'entoure.
fn rogner(c: &[char], (mut a, mut b): (usize, usize)) -> (usize, usize) {
    while a < b && OUVRANTS.contains(&c[a]) {
        a += 1;
    }
    while b > a && FERMANTS.contains(&c[b - 1]) {
        b -= 1;
    }
    (a, b)
}

// --- Les courriels -------------------------------------------------------------------------

fn du_local(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '.' | '_' | '%' | '+' | '-')
}

fn du_domaine(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '.' | '-')
}

/// Un courriel, autour de chaque `@` : la lecture glisse parfois une espace d'un côté ou de
/// l'autre, `jean @exemple.test` — une seule se franchit.
fn courriels(c: &[char], t: &mut Vec<Trouvaille>) {
    for (p, &ch) in c.iter().enumerate() {
        if ch != '@' && ch != '＠' {
            continue;
        }
        let mut g = p;
        if g >= 2 && c[g - 1] == ' ' && du_local(c[g - 2]) {
            g -= 1;
        }
        let fin_du_local = g;
        while g > 0 && du_local(c[g - 1]) {
            g -= 1;
        }
        while g < fin_du_local && matches!(c[g], '.' | '-' | '+') {
            g += 1;
        }
        if g == fin_du_local {
            continue;
        }
        let mut d = p + 1;
        if d + 1 < c.len() && c[d] == ' ' && du_domaine(c[d + 1]) {
            d += 1;
        }
        let debut_du_domaine = d;
        while d < c.len() && du_domaine(c[d]) {
            d += 1;
        }
        while d > debut_du_domaine && matches!(c[d - 1], '.' | '-') {
            d -= 1;
        }
        let domaine: String = c[debut_du_domaine..d].iter().collect();
        if domaine_valide(&domaine) {
            t.push(Trouvaille {
                genre: Genre::Courriel,
                rang: RANG_COURRIEL,
                debut: g,
                fin: d,
            });
        }
    }
}

/// Au moins deux étiquettes non vides, et la dernière faite de lettres, deux au moins.
fn domaine_valide(domaine: &str) -> bool {
    let etiquettes: Vec<&str> = domaine.split('.').collect();
    let Some(derniere) = etiquettes.last() else {
        return false;
    };
    etiquettes.len() >= 2
        && etiquettes
            .iter()
            .all(|e| !e.is_empty() && !e.starts_with('-') && !e.ends_with('-'))
        && derniere.chars().count() >= 2
        && derniere.chars().all(char::is_alphabetic)
}

// --- Les adresses IP -----------------------------------------------------------------------

/// Une adresse IPv4 : quatre nombres de 0 à 255, ni plus ni moins — `3.4.1` et
/// `10.0.19045.1` sont des versions —, que ne colle aucune lettre. Son port, `:5432`, ou son
/// préfixe, `/24`, en font partie.
fn adresses_v4(c: &[char], t: &mut Vec<Trouvaille>) {
    let mut i = 0;
    while i < c.len() {
        if !c[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let debut = i;
        let mut j = i;
        while j < c.len() && (c[j].is_ascii_digit() || c[j] == '.') {
            j += 1;
        }
        i = j;
        let mut fin = j;
        while fin > debut && c[fin - 1] == '.' {
            fin -= 1;
        }
        if debut > 0 && (c[debut - 1].is_alphanumeric() || c[debut - 1] == '_') {
            continue;
        }
        if !est_une_ipv4(&c[debut..fin]) {
            continue;
        }
        // Le port, ou le préfixe d'un réseau.
        if fin == j && fin + 1 < c.len() && matches!(c[fin], ':' | '/') {
            let mut k = fin + 1;
            while k < c.len() && c[k].is_ascii_digit() {
                k += 1;
            }
            let chiffres = k - fin - 1;
            let suite_libre = k == c.len() || !c[k].is_alphanumeric();
            let valable = match c[fin] {
                ':' => (1..=5).contains(&chiffres),
                _ => {
                    (1..=2).contains(&chiffres)
                        && c[fin + 1..k].iter().collect::<String>().parse::<u32>().ok() <= Some(32)
                }
            };
            if valable && suite_libre {
                fin = k;
            }
        }
        if fin == j && j < c.len() && (c[j].is_alphanumeric() || c[j] == '_') {
            continue;
        }
        t.push(Trouvaille {
            genre: Genre::AdresseIp,
            rang: RANG_ADRESSE_IP,
            debut,
            fin,
        });
    }
}

fn est_une_ipv4(c: &[char]) -> bool {
    let texte: String = c.iter().collect();
    let parties: Vec<&str> = texte.split('.').collect();
    parties.len() == 4
        && parties.iter().all(|p| {
            (1..=3).contains(&p.len())
                && p.chars().all(|c| c.is_ascii_digit())
                && p.parse::<u16>().is_ok_and(|n| n <= 255)
        })
}

/// Une adresse IPv6, que reconnaît la bibliothèque standard : rien de collé, pour que le `::`
/// de `std::fs` n'en soit pas une, et deux groupes au moins, pour que `::` seul — `f :: Int` —
/// ni `::1`, la machine elle-même, n'en soient pas.
fn adresses_v6(c: &[char], t: &mut Vec<Trouvaille>) {
    let du_v6 = |c: char| c.is_ascii_hexdigit() || c == ':' || c == '.';
    let mut i = 0;
    while i < c.len() {
        if !du_v6(c[i]) {
            i += 1;
            continue;
        }
        let debut = i;
        let mut j = i;
        while j < c.len() && du_v6(c[j]) {
            j += 1;
        }
        i = j;
        let mut fin = j;
        while fin > debut && c[fin - 1] == '.' {
            fin -= 1;
        }
        let colle_avant = debut > 0 && (c[debut - 1].is_alphanumeric() || c[debut - 1] == '_');
        let colle_apres = fin == j && j < c.len() && (c[j].is_alphanumeric() || c[j] == '_');
        if colle_avant || colle_apres {
            continue;
        }
        let texte: String = c[debut..fin].iter().collect();
        let groupes = texte.split(':').filter(|g| !g.is_empty()).count();
        if texte.matches(':').count() >= 2 && groupes >= 2 && texte.parse::<Ipv6Addr>().is_ok() {
            t.push(Trouvaille {
                genre: Genre::AdresseIp,
                rang: RANG_ADRESSE_IP,
                debut,
                fin,
            });
        }
    }
}

// --- Les jetons ----------------------------------------------------------------------------

/// Les préfixes des jetons que publient les services courants, et le nombre de caractères
/// qui suivent au moins : sous lui, `sk-learn` ou `ghp_` seul ne sont pas des jetons.
const PREFIXES: &[(&str, usize)] = &[
    // GitHub.
    ("ghp_", 20),
    ("gho_", 20),
    ("ghu_", 20),
    ("ghs_", 20),
    ("ghr_", 20),
    ("github_pat_", 20),
    // GitLab.
    ("glpat-", 16),
    ("gldt-", 16),
    ("glrt-", 16),
    ("glptt-", 16),
    ("glft-", 16),
    ("glsoat-", 16),
    ("glcbt-", 16),
    // Anthropic, OpenAI : `sk-ant-…`, `sk-proj-…`.
    ("sk-", 16),
    // Stripe.
    ("sk_live_", 8),
    ("sk_test_", 8),
    ("rk_live_", 8),
    ("rk_test_", 8),
    ("whsec_", 8),
    // Slack.
    ("xoxb-", 10),
    ("xoxp-", 10),
    ("xoxa-", 10),
    ("xoxr-", 10),
    ("xoxs-", 10),
    ("xapp-", 10),
    // AWS, Google.
    ("AKIA", 16),
    ("ASIA", 16),
    ("AIza", 30),
    ("ya29.", 20),
    // npm, PyPI, Hugging Face, DigitalOcean, Shopify, SendGrid.
    ("npm_", 30),
    ("pypi-", 30),
    ("hf_", 30),
    ("dop_v1_", 32),
    ("shpat_", 20),
    ("shpss_", 20),
    ("SG.", 20),
];

fn du_jeton(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')
}

/// Les jetons dont le préfixe dit le service, et les jetons JWT — `eyJ…`, trois parties
/// séparées de points —, où qu'ils commencent dans un mot : `token=ghp_…` aussi.
fn jetons_connus(c: &[char], t: &mut Vec<Trouvaille>) {
    let mut i = 0;
    while i < c.len() {
        if i > 0 && (c[i - 1].is_ascii_alphanumeric() || c[i - 1] == '_') {
            i += 1;
            continue;
        }
        let mut trouve = None;
        for (prefixe, min) in PREFIXES {
            let p: Vec<char> = prefixe.chars().collect();
            if !c[i..].starts_with(&p) {
                continue;
            }
            let fin = fin_du_jeton(c, i + p.len());
            if fin - (i + p.len()) >= *min {
                trouve = Some(fin);
                break;
            }
        }
        if trouve.is_none() && c[i..].starts_with(&['e', 'y', 'J']) {
            let fin = fin_du_jeton(c, i);
            let texte: String = c[i..fin].iter().collect();
            let parties: Vec<&str> = texte.split('.').collect();
            if parties.len() == 3 && parties[..2].iter().all(|p| p.len() >= 4) && fin - i >= 30 {
                trouve = Some(fin);
            }
        }
        match trouve {
            Some(fin) => {
                t.push(Trouvaille {
                    genre: Genre::Jeton,
                    rang: RANG_JETON_CONNU,
                    debut: i,
                    fin,
                });
                i = fin;
            }
            None => i += 1,
        }
    }
}

/// La fin des caractères d'un jeton qui suivent `debut`, sans le point qui finirait la
/// phrase.
fn fin_du_jeton(c: &[char], debut: usize) -> usize {
    let mut fin = debut;
    while fin < c.len() && du_jeton(c[fin]) {
        fin += 1;
    }
    while fin > debut && c[fin - 1] == '.' {
        fin -= 1;
    }
    fin
}

/// Un jeton que ne dit aucun préfixe : un mot long, fait de lettres et de chiffres mêlés
/// comme ceux d'une clé tirée au hasard. Ce qui coupe ses tronçons — tiret, soulignement,
/// point, barre oblique — les juge un à un : le plus long doit compter 16 caractères, ce
/// qu'un chemin, un nom d'archive ou un UUID n'atteignent pas. Sans majuscules et
/// minuscules mêlées, 32 : une empreinte hexadécimale, pas un mot de passe d'une casse.
fn jetons_devines(c: &[char], mots: &[(usize, usize)], t: &mut Vec<Trouvaille>) {
    for &mot in mots {
        let (a, b) = rogner(c, mot);
        if jeton_devine(&c[a..b]) {
            t.push(Trouvaille {
                genre: Genre::Jeton,
                rang: RANG_JETON_DEVINE,
                debut: a,
                fin: b,
            });
        }
    }
}

fn jeton_devine(mot: &[char]) -> bool {
    if mot.len() < 20 {
        return false;
    }
    let permis =
        |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '+' | '/' | '=' | '.' | '~');
    if !mot.iter().all(|&c| permis(c)) {
        return false;
    }
    let chiffres = mot.iter().any(char::is_ascii_digit);
    let minuscules = mot.iter().any(char::is_ascii_lowercase);
    let majuscules = mot.iter().any(char::is_ascii_uppercase);
    if !chiffres || !(minuscules || majuscules) {
        return false;
    }
    let troncon = mot
        .split(|c| matches!(c, '-' | '_' | '.' | '/'))
        .map(<[char]>::len)
        .max()
        .unwrap_or(0);
    if troncon < 16 || (!(minuscules && majuscules) && troncon < 32) {
        return false;
    }
    // Un nom de fichier, `Rapport2026TrimestrielFinal.pdf` : une extension de lettres.
    if let Some(point) = mot.iter().rposition(|&c| c == '.') {
        let extension = &mot[point + 1..];
        if (1..=5).contains(&extension.len()) && extension.iter().all(char::is_ascii_alphabetic) {
            return false;
        }
    }
    entropie(mot) >= ENTROPIE_MIN
}

/// L'entropie d'un jeton tiré au hasard dépasse de loin ce seuil, en bits par caractère ;
/// `aaaaaaaaaaaaaaaaaaaa1` ne l'atteint pas.
const ENTROPIE_MIN: f64 = 3.0;

fn entropie(mot: &[char]) -> f64 {
    let mut comptes: Vec<(char, usize)> = Vec::new();
    for &c in mot {
        match comptes.iter_mut().find(|(d, _)| *d == c) {
            Some((_, n)) => *n += 1,
            None => comptes.push((c, 1)),
        }
    }
    let n = mot.len() as f64;
    comptes
        .iter()
        .map(|&(_, k)| {
            let p = k as f64 / n;
            -p * p.log2()
        })
        .sum()
}

/// Les mots qui annoncent un secret, en minuscules et sans accents : `Mot de passe :`
/// finit par `passe`, `DB_PASSWORD=` contient `password`, `apiKey:` contient `key`.
const MOTS_CLES: &[&str] = &[
    "password",
    "passwd",
    "pwd",
    "pass",
    "passphrase",
    "passe",
    "mdp",
    "motdepasse",
    "secret",
    "secrete",
    "secrets",
    "token",
    "jeton",
    "key",
    "cle",
    "apikey",
    "auth",
    "authorization",
    "credential",
    "credentials",
    "pin",
    "otp",
    "sig",
    "signature",
    "accountkey",
    "sharedaccesskey",
    "privatekey",
];

/// Les mots qui précèdent un jeton sans en être un : `Authorization: Bearer …`.
const SCHEMAS: &[&str] = &["bearer", "basic", "token", "digest"];

/// Combien de mots avant les deux-points un mot-clé peut se tenir : `jeton de session :`.
const MOTS_AVANT_LE_SEPARATEUR: usize = 3;

/// La valeur qui suit un mot-clé et un séparateur — `Mot de passe : hunter2`,
/// `token=abc`, `DB_PASSWORD=…`, `Authorization: Bearer …` —, ou un mot-clé seul devant
/// son jeton, `Bearer …`. Une étiquette qui finit la ligne trouve sa valeur dans la ligne
/// suivante de la rangée ([`etiquette_ouverte`]).
fn mots_cles(c: &[char], mots: &[(usize, usize)], t: &mut Vec<Trouvaille>) {
    let mut trouver = |valeur: Option<(usize, usize)>| {
        if let Some((debut, fin)) = valeur {
            t.push(Trouvaille {
                genre: Genre::Jeton,
                rang: RANG_MOT_CLE,
                debut,
                fin,
            });
        }
    };
    for (k, &(a, b)) in mots.iter().enumerate() {
        let mot = &c[a..b];
        // Le mot finit par le séparateur, ou l'est : la valeur est le mot suivant.
        if let Some(&dernier) = mot.last()
            && est_un_separateur(dernier)
        {
            let cle_dans_le_mot = mot.len() > 1;
            let premier = k.saturating_sub(MOTS_AVANT_LE_SEPARATEUR - usize::from(cle_dans_le_mot));
            let cles = &mots[premier..=k];
            if cles.iter().any(|&(x, y)| est_un_mot_cle(&c[x..y])) {
                trouver(valeur_apres(c, mots, k + 1));
            }
            continue;
        }
        // Le séparateur au milieu du mot : `token=abc`, `?sig=…&`, `mdp:hunter2`.
        for (p, &ch) in mot.iter().enumerate() {
            if !est_un_separateur(ch) || p == 0 {
                continue;
            }
            // Un chemin n'est pas un secret : `PWD=/home/jean`, `key=/etc/ssl/serveur.pem`.
            if mot.get(p + 1) == Some(&'/') {
                continue;
            }
            let debut_de_la_cle = mot[..p]
                .iter()
                .rposition(|&c| matches!(c, '?' | '&' | ';' | ',' | '(' | '"' | '\''))
                .map_or(0, |i| i + 1);
            if !est_un_mot_cle(&mot[debut_de_la_cle..p]) {
                continue;
            }
            let fin = mot[p + 1..]
                .iter()
                .position(|&c| matches!(c, '&' | ';' | ',' | ')' | '"' | '\''))
                .map_or(mot.len(), |i| p + 1 + i);
            let (debut, fin) = rogner(c, (a + p + 1, a + fin));
            if fin > debut && !cache_deja(&c[debut..fin]) {
                trouver(Some((debut, fin)));
            }
        }
        // `Bearer` seul : son jeton suit.
        if normaliser(mot) == "bearer" {
            trouver(valeur_apres(c, mots, k + 1));
        }
    }
}

/// La ligne finit-elle par une étiquette qui attend sa valeur : un mot-clé et ses
/// deux-points, rien après ?
fn etiquette_ouverte(c: &[char]) -> bool {
    let mots = mots_de(c);
    let Some(&(a, b)) = mots.last() else {
        return false;
    };
    let Some(&dernier) = c[a..b].last() else {
        return false;
    };
    if !est_un_separateur(dernier) {
        return false;
    }
    let k = mots.len() - 1;
    let premier = k.saturating_sub(MOTS_AVANT_LE_SEPARATEUR);
    mots[premier..=k]
        .iter()
        .any(|&(x, y)| est_un_mot_cle(&c[x..y]))
}

/// La valeur que porte le mot `k` — ou le suivant, quand `k` est un schéma comme `Bearer`.
/// Des points ou des astérisques, `••••••`, sont un secret que l'écran cache déjà.
fn valeur_apres(c: &[char], mots: &[(usize, usize)], mut k: usize) -> Option<(usize, usize)> {
    let &mot = mots.get(k)?;
    if SCHEMAS.contains(&normaliser(&c[mot.0..mot.1]).as_str()) && mots.get(k + 1).is_some() {
        k += 1;
    }
    let (debut, fin) = rogner(c, mots[k]);
    (fin > debut && !cache_deja(&c[debut..fin])).then_some((debut, fin))
}

fn est_un_separateur(c: char) -> bool {
    matches!(c, ':' | '=' | '：')
}

/// Ce que l'écran a déjà caché : des points, des astérisques.
fn cache_deja(valeur: &[char]) -> bool {
    valeur.iter().all(|c| {
        matches!(
            c,
            '•' | '●' | '*' | '·' | '∙' | '◦' | '⁎' | '＊' | '…' | '.'
        )
    })
}

/// Le mot est-il un mot-clé, ou en contient-il un : ses parties, coupées aux tirets, aux
/// soulignements, aux points, aux apostrophes et aux majuscules d'un `camelCase`, en
/// minuscules et sans accents.
fn est_un_mot_cle(mot: &[char]) -> bool {
    let entier = normaliser(mot);
    if MOTS_CLES.contains(&entier.as_str()) {
        return true;
    }
    let mut parties = Vec::new();
    let mut partie = String::new();
    let mut precedente: Option<char> = None;
    for &c in mot {
        let coupe = !c.is_alphanumeric()
            || (c.is_uppercase() && precedente.is_some_and(char::is_lowercase));
        if coupe && !partie.is_empty() {
            parties.push(std::mem::take(&mut partie));
        }
        if c.is_alphanumeric() {
            partie.push_str(&normaliser(&[c]));
        }
        precedente = Some(c);
    }
    if !partie.is_empty() {
        parties.push(partie);
    }
    parties.iter().any(|p| MOTS_CLES.contains(&p.as_str()))
}

/// En minuscules, sans accents ni ce qui n'est ni lettre ni chiffre.
fn normaliser(mot: &[char]) -> String {
    mot.iter()
        .flat_map(|c| c.to_lowercase())
        .filter_map(|c| {
            let sans_accent = match c {
                'à' | 'â' | 'ä' | 'á' => 'a',
                'é' | 'è' | 'ê' | 'ë' => 'e',
                'î' | 'ï' | 'í' => 'i',
                'ô' | 'ö' | 'ó' => 'o',
                'ù' | 'û' | 'ü' | 'ú' => 'u',
                'ç' => 'c',
                c => c,
            };
            sans_accent.is_alphanumeric().then_some(sans_accent)
        })
        .collect()
}

// --- Les numéros ---------------------------------------------------------------------------

/// Un IBAN : deux lettres, deux chiffres, puis des groupes de quatre au plus, que sa clé
/// vérifie — la plus longue suite de groupes qui la vérifie.
fn ibans(c: &[char], mots: &[(usize, usize)], t: &mut Vec<Trouvaille>) {
    let du_compte = |c: &char| c.is_ascii_uppercase() || c.is_ascii_digit();
    for (k, &mot) in mots.iter().enumerate() {
        let (a, b) = rogner(c, mot);
        let premier = &c[a..b];
        let debut_valable = premier.len() >= 4
            && premier[..2].iter().all(char::is_ascii_uppercase)
            && premier[2..4].iter().all(char::is_ascii_digit)
            && premier.iter().all(du_compte);
        if !debut_valable {
            continue;
        }
        let mut compact: String = premier.iter().collect();
        let mut meilleure = iban_valide(&compact).then_some(b);
        for &suivant in &mots[k + 1..] {
            let (x, y) = rogner(c, suivant);
            let groupe = &c[x..y];
            if groupe.is_empty() || groupe.len() > 4 || !groupe.iter().all(du_compte) {
                break;
            }
            compact.extend(groupe);
            if compact.len() > 34 {
                break;
            }
            if iban_valide(&compact) {
                meilleure = Some(y);
            }
        }
        if let Some(fin) = meilleure {
            t.push(Trouvaille {
                genre: Genre::Numero,
                rang: RANG_NUMERO_VERIFIE,
                debut: a,
                fin,
            });
        }
    }
}

/// La clé d'un IBAN (ISO 13616) : les quatre premiers caractères passés à la fin, chaque
/// lettre comptée de 10 à 35, le tout vaut 1 modulo 97.
fn iban_valide(iban: &str) -> bool {
    if !(15..=34).contains(&iban.len()) {
        return false;
    }
    let (tete, reste) = iban.split_at(4);
    let mut modulo = 0u32;
    for c in reste.chars().chain(tete.chars()) {
        let Some(v) = c.to_digit(36) else {
            return false;
        };
        modulo = if v < 10 {
            (modulo * 10 + v) % 97
        } else {
            (modulo * 100 + v) % 97
        };
    }
    modulo == 1
}

/// Un numéro de carte de paiement — 13 à 19 chiffres, par groupes d'espaces ou de tirets,
/// que vérifie la clé de Luhn — ou de téléphone : 9 à 15 chiffres, commençant par `+`, `0`
/// ou une parenthèse, ou coupés en trois groupes au moins par autre chose que des points. Un
/// nombre collé à une lettre, à des deux-points — l'heure qui suit une date,
/// `2026-11-18 14:02` — ou à une barre oblique n'en est pas un, sauf la barre qui suit
/// l'indicatif d'un numéro belge, `0475/12.34.56`.
fn numeros(c: &[char], t: &mut Vec<Trouvaille>) {
    let separateur = |c: char| matches!(c, ' ' | '.' | '-' | '(' | ')' | '\u{a0}' | '\u{202f}');
    let mut i = 0;
    while i < c.len() {
        let debut_permis = i == 0
            || c[i - 1].is_whitespace()
            || matches!(c[i - 1], '(' | '[' | '{' | '<' | '«' | '"' | '\'' | '=')
            || (c[i - 1] == ':' && i >= 2 && c[i - 2].is_alphabetic());
        if !(c[i].is_ascii_digit() || c[i] == '+' || c[i] == '(') || !debut_permis {
            i += 1;
            continue;
        }
        let debut = i;
        let mut j = if c[i] == '+' { i + 1 } else { i };
        let (mut chiffres, mut groupes, mut separateurs_de_suite) = (0, 0, 0);
        let mut dernier_chiffre = None;
        let mut barre = None;
        while j < c.len() {
            if c[j].is_ascii_digit() {
                if separateurs_de_suite > 0 || dernier_chiffre.is_none() {
                    groupes += 1;
                }
                chiffres += 1;
                dernier_chiffre = Some(j);
                separateurs_de_suite = 0;
            } else if c[j] == '/' && barre.is_none() && indicatif_belge(&c[debut..j]).is_some() {
                barre = Some(j);
                separateurs_de_suite = 1;
            } else if separateur(c[j]) {
                separateurs_de_suite += 1;
                if separateurs_de_suite > 2 {
                    break;
                }
            } else {
                break;
            }
            j += 1;
        }
        let Some(dernier) = dernier_chiffre else {
            i += 1;
            continue;
        };
        let fin = dernier + 1;
        i = fin;
        if let Some(b) = barre {
            // `03/2026 125` : quatre chiffres après la barre sont une année.
            let suite = c[b + 1..].iter().take_while(|c| c.is_ascii_digit());
            if indicatif_belge(&c[debut..b]) != Some(chiffres)
                || !matches!(suite.count(), 2 | 3 | 6 | 7)
            {
                // Une date ou un compte de pages : reprendre après la barre, où un vrai
                // numéro peut encore commencer.
                i = b;
                continue;
            }
        }
        let fin_permise = fin == c.len() || {
            let apres = c[fin];
            apres.is_whitespace()
                || matches!(
                    apres,
                    ')' | ']' | '}' | '>' | '»' | '"' | '\'' | ',' | ';' | '!' | '?'
                )
                || (apres == '.' && c.get(fin + 1).is_none_or(|c| c.is_whitespace()))
        };
        if !fin_permise {
            continue;
        }
        let numero = &c[debut..fin];
        let carte = numero
            .iter()
            .all(|c| c.is_ascii_digit() || *c == ' ' || *c == '-')
            && (13..=19).contains(&chiffres)
            && luhn(numero);
        // Des points seuls coupent aussi une version, `10.0.19045.1` : il faut alors le `0`
        // ou le `+` d'un numéro, `04.70.12.34.56`.
        let points_seulement = numero.iter().all(|c| c.is_ascii_digit() || *c == '.');
        let telephone = (9..=15).contains(&chiffres)
            && (matches!(numero[0], '+' | '0' | '(') || (groupes >= 3 && !points_seulement));
        if carte || telephone {
            t.push(Trouvaille {
                genre: Genre::Numero,
                rang: if carte {
                    RANG_NUMERO_VERIFIE
                } else {
                    RANG_TELEPHONE
                },
                debut,
                fin,
            });
        }
    }
}

/// `c`, ce qui précède une barre oblique, est-il l'indicatif d'un numéro belge ? Rend alors
/// le nombre de chiffres du numéro entier : neuf pour un fixe, `02/123.45.67`, dix pour un
/// mobile, `0475/12.34.56`. Précédé du pays, le zéro peut manquer, `+32 475/12.34.56`.
fn indicatif_belge(c: &[char]) -> Option<usize> {
    let chiffres: String = c.iter().filter(|c| c.is_ascii_digit()).collect();
    let local = |s: &str| match (s.len(), s.as_bytes()) {
        (1, b"2" | b"3" | b"4" | b"9") => Some(8),
        (2, [b'1' | b'5'..=b'8', _]) => Some(8),
        (3, [b'4', b'5'..=b'9', _]) => Some(9),
        _ => None,
    };
    if let Some(suite) = chiffres
        .strip_prefix("0032")
        .or(chiffres.strip_prefix("32").filter(|_| c[0] == '+'))
    {
        let pays = chiffres.len() - suite.len();
        let zero = usize::from(suite.starts_with('0'));
        return local(&suite[zero..]).map(|n| n + pays + zero);
    }
    if c.iter().all(char::is_ascii_digit) {
        return local(chiffres.strip_prefix('0')?).map(|n| n + 1);
    }
    None
}

/// La clé de Luhn des chiffres de `numero`, les autres caractères ignorés.
fn luhn(numero: &[char]) -> bool {
    let somme: u32 = numero
        .iter()
        .filter_map(|c| c.to_digit(10))
        .rev()
        .enumerate()
        .map(|(i, d)| match (i % 2, d * 2) {
            (0, _) => d,
            (_, double) if double > 9 => double - 9,
            (_, double) => double,
        })
        .sum();
    somme % 10 == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Couleur, GenreMasque, MotLu, ZoneMasque};

    /// Une ligne lue d'une seule ligne de texte, chaque mot posé à 10 pixels par caractère
    /// et une espace, haut de 20 pixels, à partir de `(x, y)`.
    fn ligne(texte: &str, x: f32, y: f32) -> LigneLue {
        let mut mots = Vec::new();
        let mut gauche = x;
        for mot in texte.split(' ') {
            let largeur = 10.0 * mot.chars().count() as f32;
            mots.push(MotLu {
                confiance: None,
                texte: mot.into(),
                cadre: [gauche, y, largeur, 20.0],
            });
            gauche += largeur + 10.0;
        }
        LigneLue {
            texte: texte.into(),
            cadre: [x, y, gauche - 10.0 - x, 20.0],
            mots,
        }
    }

    /// Une image unie, sans encre : la lecture est donnée, l'image ne sert qu'à l'encre.
    fn unie(largeur: u32, hauteur: u32) -> ImageRvba {
        ImageRvba::new(
            largeur,
            hauteur,
            [30; 4].repeat((largeur * hauteur) as usize),
        )
        .unwrap()
    }

    /// Ce que propose une ligne seule : le genre et le texte de chaque proposition.
    fn lu(texte: &str) -> Vec<(Genre, String)> {
        proposer(&[ligne(texte, 0.0, 0.0)], &unie(10_000, 100))
            .into_iter()
            .map(|p| (p.genre, p.texte))
            .collect()
    }

    fn un(genre: Genre, texte: &str) -> Vec<(Genre, String)> {
        vec![(genre, texte.to_owned())]
    }

    #[test]
    fn un_courriel_se_trouve_sans_ce_qui_l_entoure() {
        assert_eq!(
            lu("alerte envoyée à exploitation@exemple.test"),
            un(Genre::Courriel, "exploitation@exemple.test")
        );
        assert_eq!(
            lu("De : Jean <jean.dupont+tri@mail.exemple.be>,"),
            un(Genre::Courriel, "jean.dupont+tri@mail.exemple.be")
        );
        assert_eq!(
            lu("écrire à mailto:support@exemple.test."),
            un(Genre::Courriel, "support@exemple.test")
        );
    }

    /// La lecture glisse parfois une espace autour de l'arobase.
    #[test]
    fn un_courriel_lu_avec_une_espace_se_trouve() {
        assert_eq!(
            lu("jean @exemple.test"),
            un(Genre::Courriel, "jean @exemple.test")
        );
        assert_eq!(
            lu("jean@ exemple.test"),
            un(Genre::Courriel, "jean@ exemple.test")
        );
    }

    #[test]
    fn une_mention_ou_un_domaine_sans_extension_n_est_pas_un_courriel() {
        assert!(lu("merci @jean pour la relecture").is_empty());
        assert!(lu("root@localhost est le compte").is_empty());
        assert!(lu("jean@exemple.42 non plus").is_empty());
    }

    #[test]
    fn une_adresse_ip_se_trouve_avec_son_port_ou_son_prefixe() {
        assert_eq!(
            lu("connexion à la base 10.20.30.40:5432"),
            un(Genre::AdresseIp, "10.20.30.40:5432")
        );
        assert_eq!(
            lu("réseau 192.168.50.0/24."),
            un(Genre::AdresseIp, "192.168.50.0/24")
        );
        assert_eq!(lu("(127.0.0.1)"), un(Genre::AdresseIp, "127.0.0.1"));
    }

    #[test]
    fn une_version_n_est_pas_une_adresse_ip() {
        assert!(lu("démarrage du service, version 3.4.1").is_empty());
        assert!(lu("Windows 10.0.19045.1 et v1.2.3.4").is_empty());
        assert!(lu("300.1.1.1 ne se route pas").is_empty());
    }

    #[test]
    fn une_adresse_ipv6_se_trouve_sans_prendre_le_code_pour_elle() {
        assert_eq!(
            lu("passerelle 2001:db8:85a3::8a2e:370:7334"),
            un(Genre::AdresseIp, "2001:db8:85a3::8a2e:370:7334")
        );
        assert_eq!(lu("lien fe80::1%eth0"), un(Genre::AdresseIp, "fe80::1"));
        assert!(lu("std::fs::read et Class::method").is_empty());
        assert!(lu("f :: Int -> Int, écoute sur ::1").is_empty());
        assert!(lu("à 14:02:11 précises").is_empty());
    }

    #[test]
    fn un_jeton_se_trouve_par_son_prefixe() {
        assert_eq!(
            lu("jeton ghp_aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY3z0"),
            un(Genre::Jeton, "ghp_aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY3z0")
        );
        // En deux morceaux : d'une pièce, GitHub le prend pour un vrai et refuse tout l'envoi.
        let gitlab = concat!("glpat-", "x8Yz2Wq4Rt6Uv8Kp0Ls1");
        assert_eq!(
            lu(&format!("export GITLAB_TOKEN={gitlab}")),
            un(Genre::Jeton, gitlab)
        );
        assert_eq!(
            lu("clé AKIAIOSFODNN7EXAMPLE."),
            un(Genre::Jeton, "AKIAIOSFODNN7EXAMPLE")
        );
        // Trop court pour être un jeton : un mot ordinaire qui commence comme un préfixe.
        assert!(lu("installer sk-learn et ghp_ seul").is_empty());
    }

    #[test]
    fn un_jeton_jwt_se_trouve() {
        let jwt =
            "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxMjM0In0.dBjftJeZ4CVPmB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        assert_eq!(lu(&format!("Authorization {jwt}")), un(Genre::Jeton, jwt));
        // Pris dans du JSON, sans espace autour : seule sa forme `eyJ…` le trouve.
        assert_eq!(lu(&format!(r#"{{"jwt":"{jwt}"}}"#)), un(Genre::Jeton, jwt));
    }

    /// Deux secrets dans un même mot font une seule zone, le mot entier : une seule
    /// proposition, pas deux masques l'un sur l'autre.
    #[test]
    fn un_mot_qui_porte_deux_secrets_n_est_propose_qu_une_fois() {
        let p = proposer(
            &[ligne("hote=10.0.0.1,mdp=hunter2", 0.0, 0.0)],
            &unie(1000, 100),
        );
        assert_eq!(p.len(), 1, "{p:?}");
        assert_eq!(
            (p[0].genre, p[0].texte.as_str()),
            (Genre::AdresseIp, "10.0.0.1")
        );
    }

    /// Le jeton de la capture d'essai : `sk_test_` et douze caractères, annoncé par « jeton
    /// de session : ». Le préfixe et le mot-clé le trouvent tous deux ; une seule proposition.
    #[test]
    fn le_jeton_de_l_essai_se_trouve_une_fois() {
        assert_eq!(
            lu("jeton de session : sk_test_4f9a2c7e1b5d"),
            un(Genre::Jeton, "sk_test_4f9a2c7e1b5d")
        );
    }

    #[test]
    fn un_jeton_sans_prefixe_se_devine_a_sa_forme() {
        assert_eq!(
            lu("AWS_SECRET wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY"),
            un(Genre::Jeton, "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY")
        );
        assert_eq!(
            lu("empreinte da39a3ee5e6b4b0d3255bfef95601890afd80709"),
            un(Genre::Jeton, "da39a3ee5e6b4b0d3255bfef95601890afd80709")
        );
    }

    /// Ce qui ressemble à un jeton sans en être : un chemin, un nom d'archive, un UUID, un nom
    /// de fichier, un mot long sans chiffre, un hexadécimal court.
    #[test]
    fn un_chemin_ou_un_nom_n_est_pas_un_jeton() {
        for texte in [
            "/home/yves/Images/Capture-Craft/2026-12/capture.png",
            "Capture-Craft-0.10.0-x86_64-pc-windows-msvc.zip",
            "123e4567-e89b-12d3-a456-426614174000",
            "IMG_20261201_143000Abcdefgh.jpeg",
            "Rapport2026TrimestrielFinal.pdf",
            "/Users/Jean/Projets/Capture2/src",
            "Anticonstitutionnellement",
            "deadbeef0123456789abcdef",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa1",
        ] {
            assert!(lu(texte).is_empty(), "{texte}");
        }
    }

    #[test]
    fn la_valeur_qui_suit_un_mot_cle_se_trouve() {
        assert_eq!(lu("Mot de passe : hunter2"), un(Genre::Jeton, "hunter2"));
        assert_eq!(
            lu("password: correct-horse"),
            un(Genre::Jeton, "correct-horse")
        );
        assert_eq!(lu("DB_PASSWORD=s3cr3t!x"), un(Genre::Jeton, "s3cr3t!x"));
        assert_eq!(lu("mdp:azerty123,"), un(Genre::Jeton, "azerty123"));
        assert_eq!(lu("apiKey: 12345"), un(Genre::Jeton, "12345"));
        assert_eq!(lu("Clé d'accès secrète : Zx9"), un(Genre::Jeton, "Zx9"));
        assert_eq!(
            lu("https://stockage.exemple.test/b?sv=2024&sig=Abc%2Fdef&se=1"),
            un(Genre::Jeton, "Abc%2Fdef")
        );
        // Un chemin, après le mot-clé : le dossier courant, l'emplacement d'une clé.
        assert!(lu("PWD=/home/jean").is_empty());
        assert!(lu("key=/etc/ssl/serveur.pem").is_empty());
    }

    #[test]
    fn le_jeton_d_un_en_tete_d_autorisation_se_trouve_apres_son_schema() {
        assert_eq!(
            lu("Authorization: Basic dXNlcjpwYXNz"),
            un(Genre::Jeton, "dXNlcjpwYXNz")
        );
        assert_eq!(lu("Bearer abc.def.ghi"), un(Genre::Jeton, "abc.def.ghi"));
    }

    #[test]
    fn un_mot_cle_sans_separateur_ou_une_valeur_cachee_ne_donnent_rien() {
        assert!(lu("Mot de passe oublié ?").is_empty());
        assert!(lu("Changer le mot de passe").is_empty());
        assert!(lu("Mot de passe : ••••••••").is_empty());
        assert!(lu("password: ********").is_empty());
        assert!(lu("voir https://exemple.test/clé").is_empty());
    }

    /// Un formulaire : l'étiquette dans une ligne, sa valeur dans la suivante, sur la même
    /// rangée.
    #[test]
    fn une_etiquette_trouve_sa_valeur_dans_la_ligne_voisine() {
        let lignes = [
            ligne("Mot de passe :", 0.0, 100.0),
            ligne("hunter2", 300.0, 101.0),
        ];
        let p = proposer(&lignes, &unie(1000, 400));
        assert_eq!(p.len(), 1);
        assert_eq!((p[0].genre, p[0].texte.as_str()), (Genre::Jeton, "hunter2"));
        // Ailleurs sur l'écran, la ligne n'est pas sa valeur.
        let lignes = [
            ligne("Mot de passe :", 0.0, 100.0),
            ligne("hunter2", 300.0, 200.0),
        ];
        assert!(proposer(&lignes, &unie(1000, 400)).is_empty());
    }

    #[test]
    fn un_telephone_se_trouve_par_groupes() {
        assert_eq!(
            lu("GSM : 0470 12 34 56"),
            un(Genre::Numero, "0470 12 34 56")
        );
        assert_eq!(
            lu("tél. +32 2 123 45 67."),
            un(Genre::Numero, "+32 2 123 45 67")
        );
        assert_eq!(
            lu("appeler (555) 123-4567"),
            un(Genre::Numero, "(555) 123-4567")
        );
        assert_eq!(lu("ou 555-123-4567"), un(Genre::Numero, "555-123-4567"));
        assert_eq!(lu("tel:+33612345678"), un(Genre::Numero, "+33612345678"));
        // L'indicatif belge se sépare souvent d'une barre oblique.
        for numero in [
            "0475/12.34.56",
            "0475/123456",
            "02/123.45.67",
            "010/12 34 56",
            "+32 (0)475/12.34.56",
            "0032 2/123 45 67",
        ] {
            assert_eq!(
                lu(&format!("GSM {numero}, merci")),
                un(Genre::Numero, numero)
            );
        }
        // La barre d'une date n'avale pas le numéro qui la suit.
        assert_eq!(
            lu("01/2026 0475 12 34 56"),
            un(Genre::Numero, "0475 12 34 56")
        );
    }

    /// Les lignes de la capture d'essai : une date et une heure, une version, une commande,
    /// une durée — aucun numéro.
    #[test]
    fn une_date_une_heure_une_duree_ne_sont_pas_des_numeros() {
        for texte in [
            "2026-11-18 14:02:11 INFO démarrage du service, version 3.4.1",
            "délai dépassé : commande n° 48213 non transmise",
            "réponse lente de l'API facturation (2 400 ms)",
            "le 01/12/2026 à 14h30",
            "le 01/12/2026 14 000 200",
            "03/2026 125 dossiers",
            "page 02/125 000 12",
            "0475/2026/12",
            "identifiant 123456789",
            "ISBN978207036822",
        ] {
            assert!(lu(texte).is_empty(), "{texte}");
        }
    }

    #[test]
    fn un_numero_de_carte_se_verifie() {
        assert_eq!(
            lu("carte 4111 1111 1111 1111"),
            un(Genre::Numero, "4111 1111 1111 1111")
        );
        assert_eq!(
            lu("carte 5555-5555-5555-4444"),
            un(Genre::Numero, "5555-5555-5555-4444")
        );
        // Une clé fausse : seize chiffres qui ne sont pas une carte, ni un téléphone.
        assert!(lu("carte 4111 1111 1111 1112").is_empty());
    }

    #[test]
    fn un_iban_se_verifie_groupe_par_groupe() {
        assert_eq!(
            lu("IBAN BE68 5390 0754 7034, BIC GKCCBEBB"),
            un(Genre::Numero, "BE68 5390 0754 7034")
        );
        assert_eq!(
            lu("compte FR1420041010050500013M02606"),
            un(Genre::Numero, "FR1420041010050500013M02606")
        );
        // Une clé fausse : ce n'est pas un IBAN — ses groupes, eux, ressemblent à un numéro.
        assert!(lu("IBAN BE69539007547034").is_empty());
        assert_eq!(
            lu("IBAN BE69 5390 0754 7034"),
            un(Genre::Numero, "5390 0754 7034")
        );
    }

    /// Ce que plusieurs motifs trouvent se départage : l'adresse IP n'est pas un téléphone,
    /// le courriel n'est pas la valeur de son mot-clé.
    #[test]
    fn un_texte_trouve_par_deux_motifs_n_est_propose_qu_une_fois() {
        assert_eq!(
            lu("hôte 192.168.100.200"),
            un(Genre::AdresseIp, "192.168.100.200")
        );
        assert_eq!(
            lu("token: jean@exemple.test"),
            un(Genre::Courriel, "jean@exemple.test")
        );
    }

    #[test]
    fn la_zone_couvre_les_mots_entiers_et_une_marge() {
        // « mdp=hunter2 » : le mot entier, de 0 à 110 pixels, haut de 20.
        let p = proposer(
            &[ligne("mdp=hunter2 et la suite", 40.0, 60.0)],
            &unie(1000, 400),
        );
        assert_eq!(p.len(), 1);
        assert_eq!(
            p[0].zone,
            RectPx {
                x: 35,
                y: 57,
                largeur: 110 + 10,
                hauteur: 20 + 6
            }
        );
        // Sur un fond uni, pas d'encre : celle de la proposition est le cadre des mots, sans
        // la marge.
        assert_eq!(p[0].encre, rect(40, 60, 110, 20));
        // Un téléphone en quatre mots : leur union.
        let p = proposer(&[ligne("GSM 0470 12 34 56", 0.0, 0.0)], &unie(1000, 400));
        let premier = 4.0 * 10.0;
        let dernier = premier + 40.0 + 10.0 + 20.0 + 10.0 + 20.0 + 10.0 + 20.0;
        assert_eq!(p[0].zone.x, (premier - 5.0) as u32);
        assert_eq!(p[0].zone.x + p[0].zone.largeur, (dernier + 5.0) as u32);
    }

    /// Au bord de l'image, la zone s'y arrête ; une ligne sans mots rendus compte pour un mot.
    #[test]
    fn la_zone_reste_dans_l_image_et_une_ligne_sans_mots_compte_pour_un() {
        let p = proposer(&[ligne("jean@exemple.test", 0.0, 0.0)], &unie(100, 18));
        assert_eq!(
            p[0].zone,
            RectPx {
                x: 0,
                y: 0,
                largeur: 100,
                hauteur: 18
            }
        );
        let mut entiere = ligne("contact jean@exemple.test", 100.0, 100.0);
        entiere.mots.clear();
        let p = proposer(&[entiere.clone()], &unie(1000, 400));
        assert_eq!(p[0].zone.x, 95);
        assert_eq!(p[0].zone.largeur, 250 + 10);
    }

    #[test]
    fn les_propositions_suivent_l_ordre_de_lecture() {
        let lignes = [
            ligne("bas 10.0.0.2", 0.0, 200.0),
            ligne("haut jean@exemple.test", 0.0, 10.0),
            ligne("milieu 0470 12 34 56", 0.0, 100.0),
        ];
        let genres: Vec<Genre> = proposer(&lignes, &unie(1000, 400))
            .into_iter()
            .map(|p| p.genre)
            .collect();
        assert_eq!(genres, [Genre::Courriel, Genre::Numero, Genre::AdresseIp]);
    }

    fn masque(zone: ZoneMasque, motif: GenreMasque) -> Annotation {
        Annotation::Masque { zone, motif }
    }

    fn rect(x: u32, y: u32, largeur: u32, hauteur: u32) -> RectPx {
        RectPx {
            x,
            y,
            largeur,
            hauteur,
        }
    }

    #[test]
    fn une_zone_sous_un_aplat_ou_une_mosaique_est_deja_masquee() {
        let zone = rect(10, 10, 40, 10);
        let aplat = GenreMasque::Aplat {
            couleur: Couleur::opaque(0, 0, 0),
        };
        let mosaique = GenreMasque::Mosaique {
            couleur: Couleur::opaque(90, 96, 112),
            grain: 6,
            graine: 1,
        };
        assert!(!deja_masquee(zone, &[], 100, 100));
        assert!(deja_masquee(
            zone,
            &[masque(ZoneMasque::Rectangle(rect(0, 0, 60, 30)), aplat)],
            100,
            100
        ));
        // Deux masques qui se partagent la zone la couvrent ensemble.
        assert!(deja_masquee(
            zone,
            &[
                masque(ZoneMasque::Rectangle(rect(10, 10, 20, 10)), aplat),
                masque(ZoneMasque::Rectangle(rect(30, 10, 20, 10)), mosaique),
            ],
            100,
            100
        ));
        // Un pixel découvert suffit à la proposer encore.
        assert!(!deja_masquee(
            zone,
            &[masque(ZoneMasque::Rectangle(rect(10, 10, 39, 10)), aplat)],
            100,
            100
        ));
    }

    /// La pixelisation garde la teinte de ce qu'elle couvre : elle ne compte pas.
    #[test]
    fn une_zone_sous_une_pixelisation_n_est_pas_masquee() {
        let zone = rect(10, 10, 40, 10);
        assert!(!deja_masquee(
            zone,
            &[masque(
                ZoneMasque::Rectangle(rect(0, 0, 60, 30)),
                GenreMasque::Pixelisation { grain: 8 }
            )],
            100,
            100
        ));
    }

    /// L'encre d'un mot : ce qui se détache du fond, dans son cadre. Le pâle de
    /// l'anticrénelage n'en est pas ; la ponctuation voisine, hors du cadre, non plus.
    #[test]
    fn l_encre_d_un_mot_est_ce_qui_se_detache_du_fond() {
        let mut octets = [30u8, 32, 40, 255].repeat(200 * 60);
        let mut peindre = |x0: u32, y0: u32, x1: u32, y1: u32, gris: u8| {
            for y in y0..y1 {
                for x in x0..x1 {
                    let i = ((y * 200 + x) * 4) as usize;
                    octets[i..i + 3].copy_from_slice(&[gris; 3]);
                }
            }
        };
        // Le mot : dix traits de deux pixels, chacun bordé du pâle de l'anticrénelage. Puis
        // un voisin, à six pixels du cadre.
        for k in 0..10 {
            let x = 50 + 5 * k;
            peindre(x - 1, 20, x, 40, 60);
            peindre(x, 20, x + 2, 40, 210);
            peindre(x + 2, 20, x + 3, 40, 60);
        }
        peindre(108, 20, 110, 40, 210);
        // Un pixel d'une teinte unique, dans un trait : la couleur la plus rare n'est pas le fond.
        peindre(50, 30, 51, 31, 120);
        // Le deux-points qui précède le mot, à un pixel du cadre que le moteur lui donne.
        peindre(46, 28, 48, 31, 210);
        peindre(46, 35, 48, 38, 210);
        let image = ImageRvba::new(200, 60, octets).unwrap();
        assert_eq!(encre(&image, rect(49, 17, 53, 26)), rect(50, 20, 47, 20));
        // Rien qui se détache : le cadre entier.
        assert_eq!(
            encre(&unie(200, 60), rect(49, 17, 53, 26)),
            rect(49, 17, 53, 26)
        );
    }

    #[test]
    fn la_cle_d_un_iban_et_celle_de_luhn() {
        assert!(iban_valide("BE68539007547034"));
        assert!(iban_valide("GB82WEST12345698765432"));
        assert!(!iban_valide("GB82WEST12345698765433"));
        assert!(luhn(&"4111111111111111".chars().collect::<Vec<_>>()));
        assert!(!luhn(&"4111111111111112".chars().collect::<Vec<_>>()));
    }
}
