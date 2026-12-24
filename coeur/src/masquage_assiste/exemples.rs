//! Une série privée. Ni les valeurs lues, ni les associations, ni les décisions
//! ponctuelles ne sont sérialisables. Seule la grille de règles passe sur disque.
mod personnes;
mod rendu;
use super::{Genre, Observation, chercher, retenir};
use crate::{ImageRvba, LigneLue, RectPx};
use personnes::{Civilite, Forme, Formes, civilite, formes, ordinaire};
use regex::Regex;
pub use rendu::{Remplacement, composer, texte};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::LazyLock;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Nature {
    Nom,
    Courriel,
    Telephone,
    Adresse,
    Reference,
    Identifiant,
    Secret,
}
pub const NATURES: [Nature; 7] = [
    Nature::Nom,
    Nature::Courriel,
    Nature::Telephone,
    Nature::Adresse,
    Nature::Reference,
    Nature::Identifiant,
    Nature::Secret,
];
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Mode {
    Exemple,
    Role,
    Aplat,
}
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Regles {
    pub modes: [Mode; 7],
}
impl Regles {
    pub const COMMERCIAL: Self = Self {
        modes: [
            Mode::Exemple,
            Mode::Exemple,
            Mode::Exemple,
            Mode::Exemple,
            Mode::Exemple,
            Mode::Exemple,
            Mode::Aplat,
        ],
    };
    pub const TUTORIEL: Self = Self {
        modes: [
            Mode::Role,
            Mode::Role,
            Mode::Role,
            Mode::Role,
            Mode::Exemple,
            Mode::Exemple,
            Mode::Aplat,
        ],
    };
    pub const SUPPORT: Self = Self {
        modes: [
            Mode::Role,
            Mode::Aplat,
            Mode::Aplat,
            Mode::Aplat,
            Mode::Role,
            Mode::Aplat,
            Mode::Aplat,
        ],
    };
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Donnee {
    pub nature: Nature,
    pub valeur: String,
}
#[derive(Clone, Debug)]
pub struct Zone {
    pub rect: RectPx,
    pub donnee: Donnee,
    pub doute: bool,
}
#[derive(Clone, Debug)]
pub struct Mention {
    pub plage: Range<usize>,
    pub donnee: Donnee,
}

fn type_secret(g: Genre, v: &str) -> Nature {
    match g {
        Genre::Courriel => Nature::Courriel,
        Genre::Numero
            if v.chars().filter(char::is_ascii_digit).count() <= 15
                && !v.chars().any(char::is_alphabetic) =>
        {
            Nature::Telephone
        }
        _ => Nature::Secret,
    }
}

/// Un mot de nom, et les particules qui peuvent le précéder. « le » n'en est pas : « Voir le
/// Guide » se lirait comme un nom.
const MOT: &str = r"\p{Lu}[\p{L}\p{M}’'-]+";
const LIENS: &str = r"(?:(?:de|du|des|la|van|von|der|den|ten|ter|dos|da|del|della|di|el|al|und|zu|y|[’']t)\s+){0,3}(?:d[’'])?";
/// Une adresse commence par son numéro, ou finit par lui comme en Belgique.
static ADRESSES: LazyLock<Regex> = LazyLock::new(|| {
    let localite = r"(?:BE?-)?\d{4,5}\s+(?:(?:La|Le|Les|De|Den|Het|Sint|Saint|Sainte|Mont)\s+)?\p{L}[\p{L}\p{M}’'-]*";
    let numero = r"\d{1,4}(?:\s?[a-zA-Z]\b)?(?:\s?[-/]\s?\d{1,4}\b)?(?:,?\s*\b(?i:bte|boîte|boite|bus|box)\.?\s*\w{1,5})?";
    let fin = format!(r"(?:[,\s]+{localite}|,?\s+{numero}\b(?:[,\s]+(?:-\s*)?{localite})?)");
    let formes = [
        // 14 rue des Lilas, 25 Plum Street
        format!(
            r"\b(?i:\d{{1,5}}[, ]+((rue|place|avenue|av\.|boulevard|bd|chemin|allée|impasse|route|quai|chaussée|square|clos|drève)\s+(\p{{L}}[\p{{L}}\p{{M}}’'\-]*\s*){{1,5}}|([\p{{L}}.'-]+\s+){{1,4}}(street|road|avenue|lane|drive|blvd|st\.|rd\.)))([, ]+{localite})?"
        ),
        // Rue de la Loi 16, 1000 Bruxelles. Le nom de la voie porte une capitale : « place
        // disponible 12 » n'est pas une adresse.
        format!(
            r"\b(?i:rue|place|avenue|av\.|boulevard|bd\.?|chemin|allée|impasse|route|quai|chaussée|square|clos|drève|sentier|venelle|parvis|esplanade|cours|résidence)\s+(?:(?:de|du|des|la|le|les|à|aux|en|et|sur|sous|lez)\s+|[ld][’'])*{MOT}(?:[\s-]+[\p{{L}}\p{{M}}’'.-]+){{0,5}}?{fin}"
        ),
        // Kerkstraat 12, 9000 Gent ; Grote Markt 1
        format!(
            r"\b(?:\p{{Lu}}[\p{{L}}\p{{M}}’'.-]*\s+){{0,3}}(?:[\p{{L}}\p{{M}}-]{{2,}}(?i:straat|strasse|straße|laan|plein|steenweg|dreef|markt|kaai|singel|gracht|baan|weg|lei)|\p{{Lu}}[\p{{L}}\p{{M}}’'.-]+\s+(?:Markt|Steenweg|Dreef|Kaai|Baan|Weg|Laan)){fin}"
        ),
    ];
    Regex::new(&formes.map(|m| format!("(?:{m})")).join("|")).unwrap()
});
static CIVILITES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"\b(?:{})\s+{LIENS}{MOT}(?:\s+{LIENS}{MOT}){{0,4}}\b",
        personnes::CIVILITES
    ))
    .unwrap()
});
static NOMS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(&format!(
        r"\b(?:{MOT}|\p{{Lu}}\.(?:-?\p{{Lu}}\.)*)(?:\s+{LIENS}{MOT}){{1,5}}\b"
    ))
    .unwrap()
});
static MOTIFS: LazyLock<Vec<(Nature, Regex)>> = LazyLock::new(|| {
    [
    (Nature::Reference,r"(?i)\b(?:[a-z]{2,10}[-_/]\d[\w\-/]*|(?:ref|réf|invoice|commande|order|facture|ticket)\.?[ #:°-]*[a-z]*\d[\w\-/]*)\b|#\d{3,}"),
    (Nature::Identifiant,r"(?i)(?:\b(?:matricule|id|uid|login|identifiant|username|user id)(?:\s*[:=#-]\s*|\s+)[\w.\-]+|@[\w.\-]{2,}|\b[\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12}\b)"),
].into_iter().map(|(n,r)|(n,Regex::new(r).unwrap())).collect()
});

/// Ce qui reste de `r` une fois `pris` reconnu dedans : « Livraison » devant une adresse
/// s'écarte, « Dupont » se garde.
fn restes(s: &str, r: &Range<usize>, pris: &Range<usize>) -> Vec<Range<usize>> {
    if r.end <= pris.start || pris.end <= r.start {
        return vec![r.clone()];
    }
    [r.start..pris.start.max(r.start), pris.end.min(r.end)..r.end]
        .into_iter()
        .filter(|r| !ordinaire(&s[r.clone()]))
        .map(|r| {
            let brut = &s[r.clone()];
            let debut = r.start + brut.len() - brut.trim_start().len();
            debut..debut + brut.trim().len()
        })
        .collect()
}

/// Les intervalles sont exprimés en octets UTF-8. Deux motifs en conflit
/// ne doivent jamais laisser apparaître la fin du plus long.
pub fn relever(s: &str) -> Vec<Mention> {
    Connus::default().mentions(s)
}

/// Deuxième passe sur la série. Une personne déjà repérée dans une vue est
/// recherchée aussi dans les autres vues et les textes, sous ses autres écritures.
#[derive(Default)]
pub struct Connus {
    formes: Formes,
}
impl Connus {
    pub fn de<'a>(donnees: impl IntoIterator<Item = &'a Donnee>) -> Self {
        let mut d = Self::default();
        for v in donnees {
            d.formes.ajouter(v);
        }
        d
    }
    pub fn mentions(&self, s: &str) -> Vec<Mention> {
        let o = Observation {
            chars: s.chars().collect(),
            mots: vec![],
        };
        let indices: Vec<_> = s.char_indices().map(|(i, _)| i).chain([s.len()]).collect();
        let mut m = Vec::new();
        for t in retenir(chercher(&o)) {
            let plage = indices[t.debut]..indices[t.fin];
            let nature = type_secret(t.genre, &s[plage.clone()]);
            m.push((plage, nature))
        }
        let surs: Vec<_> = m.iter().map(|(r, _)| r.clone()).collect();
        let motif = |re: &Regex| -> Vec<Range<usize>> {
            re.find_iter(s)
                .map(|r| {
                    // Le point qui finit la phrase ne fait pas partie de l'identifiant.
                    let lu = r.as_str().trim_end_matches(|c: char| {
                        c.is_whitespace() || matches!(c, '.' | '-' | '\'' | '’')
                    });
                    r.start()..r.start() + lu.len()
                })
                .collect()
        };
        let adresses = motif(&ADRESSES);
        // Le nom s'arrête où commence l'adresse, et « Contacter » à la civilité.
        let retrancher = |noms: Vec<Range<usize>>, pris: &[Range<usize>]| {
            pris.iter().fold(noms, |noms, a| {
                noms.iter().flat_map(|r| restes(s, r, a)).collect()
            })
        };
        let civils = retrancher(motif(&CIVILITES), &adresses);
        let simples = retrancher(retrancher(motif(&NOMS), &adresses), &civils);
        m.extend(adresses.into_iter().map(|r| (r, Nature::Adresse)));
        for (n, re) in MOTIFS.iter() {
            m.extend(motif(re).into_iter().map(|r| (r, *n)));
        }
        m.extend(civils.into_iter().chain(simples).map(|r| {
            let lu = &s[r.clone()];
            let nom = lu
                .strip_suffix("'s")
                .or(lu.strip_suffix("’s"))
                .unwrap_or(lu);
            (r.start..r.start + nom.len(), Nature::Nom)
        }));
        let mut noms: Vec<(Range<usize>, Nature)> = vec![];
        for t in self.formes.chercher(s, &surs) {
            let p = &t.plage;
            if noms.iter().any(|(a, _)| a.start < p.end && p.start < a.end) {
                continue;
            }
            // Une fin de nom déjà reconnue prime sur le verbe ou le libellé
            // en tête de phrase. Ne jamais retrancher un suffixe non identifié. Un
            // abrégé, moins sûr, ne retranche que des mots ordinaires : dans « Paul
            // Martin », « Martin » ne doit pas laisser voir « Paul ».
            let entier = t.forme <= Forme::Collee;
            let remplace = |r: &Range<usize>, n: Nature| {
                r.start <= p.start
                    && p.start < r.end
                    && (r.end <= p.end
                        || (entier && n == Nature::Nom && ordinaire(&s[p.end..r.end])))
                    && (entier || n == Nature::Identifiant || ordinaire(&s[r.start..p.start]))
            };
            let concurrents: Vec<bool> = m
                .iter()
                .map(|(r, n)| {
                    matches!(n, Nature::Nom | Nature::Identifiant)
                        && r.start < p.end
                        && p.start < r.end
                        && remplace(r, *n)
                })
                .collect();
            let garde = m.iter().zip(&concurrents).any(|((r, _), remplace)| {
                !entier && !remplace && r.start < p.end && p.start < r.end
            });
            if garde {
                continue;
            }
            let mut i = 0;
            m.retain(|_| {
                i += 1;
                !concurrents[i - 1]
            });
            noms.push((t.plage, t.nature));
        }
        m.extend(noms);
        m.sort_by_key(|(r, _)| r.start);
        let mut resultat: Vec<Mention> = vec![];
        for (plage, nature) in m {
            if let Some(dernier) = resultat.last_mut()
                && dernier.plage.end > plage.start
            {
                if dernier.plage.end < plage.end {
                    dernier.plage.end = plage.end;
                    dernier.donnee.valeur = s[dernier.plage.clone()].into();
                    dernier.donnee.nature = Nature::Secret;
                }
            } else {
                resultat.push(Mention {
                    donnee: Donnee {
                        nature,
                        valeur: s[plage.clone()].into(),
                    },
                    plage,
                });
            }
        }
        resultat
    }
    pub fn zones(&self, image: &ImageRvba, lignes: &[LigneLue]) -> Vec<Zone> {
        let mut zones = vec![];
        for l in lignes {
            let o = Observation::de(l);
            let s: String = o.chars.iter().collect();
            for m in self.mentions(&s) {
                let a = s[..m.plage.start].chars().count();
                let b = a + m.donnee.valeur.chars().count();
                if let Some((_, rect)) = o.cadres(a, b, image.largeur(), image.hauteur()) {
                    let doute = l
                        .mots
                        .iter()
                        .any(|mot| mot.confiance.is_some_and(|c| c < 65));
                    if let Some(z) = zones.iter_mut().find(|z: &&mut Zone| z.rect == rect) {
                        z.doute = true;
                    } else {
                        zones.push(Zone {
                            rect,
                            donnee: m.donnee,
                            doute,
                        })
                    }
                }
            }
        }
        // Une étiquette et sa valeur peuvent être lues sur deux lignes séparées.
        for p in super::proposer(lignes, image) {
            if !zones.iter().any(|z| z.rect == p.zone) {
                zones.push(Zone {
                    rect: p.zone,
                    donnee: Donnee {
                        nature: type_secret(p.genre, &p.texte),
                        valeur: p.texte,
                    },
                    doute: false,
                })
            }
        }
        zones.sort_by_key(|z| (z.rect.y, z.rect.x));
        zones
    }
}
pub fn reperer(image: &ImageRvba, lignes: &[LigneLue]) -> Vec<Zone> {
    Connus::default().zones(image, lignes)
}

fn cle(s: &str) -> String {
    let mut k = String::with_capacity(s.len());
    for c in s.to_lowercase().chars() {
        match c {
            'à'..='å' | 'ā' | 'ă' | 'ą' => k.push('a'),
            'ç' | 'ć' | 'č' => k.push('c'),
            'ď' | 'đ' => k.push('d'),
            'è'..='ë' | 'ē' | 'ė' | 'ę' | 'ě' => k.push('e'),
            'ğ' => k.push('g'),
            'ì'..='ï' | 'ī' | 'į' | 'ı' => k.push('i'),
            'ł' | 'ľ' => k.push('l'),
            'ñ' | 'ń' | 'ň' => k.push('n'),
            'ò'..='ö' | 'ø' | 'ō' | 'ő' => k.push('o'),
            'ř' => k.push('r'),
            'ś' | 'š' | 'ş' | 'ș' => k.push('s'),
            'ť' | 'ţ' | 'ț' => k.push('t'),
            'ù'..='ü' | 'ū' | 'ů' | 'ű' => k.push('u'),
            'ý' | 'ÿ' => k.push('y'),
            'ź' | 'ż' | 'ž' => k.push('z'),
            'æ' => k.push_str("ae"),
            'œ' => k.push_str("oe"),
            'ß' => k.push_str("ss"),
            // Un accent écrit à part, « e » puis U+0301, tombe avec la ponctuation.
            c if c.is_alphanumeric() => k.push(c),
            _ => {}
        }
    }
    k
}
fn initiale(s: &str) -> bool {
    s.split_whitespace()
        .next()
        .is_some_and(|s| s.ends_with('.') || s.chars().count() == 1)
}
fn correspond(nom: &str, autre: &str) -> bool {
    let v = cle(autre);
    let s = cle(nom);
    v.starts_with(s.chars().next().unwrap_or(' '))
        && v.ends_with(&cle(nom.split_once(' ').map_or("", |(_, n)| n)))
}
#[derive(Default)]
pub struct Dictionnaire {
    entites: Vec<Donnee>,
    indices: HashMap<(Nature, String), Vec<usize>>,
    personnes: HashMap<(Forme, String), Vec<usize>>,
    reserve: HashSet<String>,
    identites: Vec<(String, String)>,
}
/// « Mme Dupont » : une civilité et un seul nom, sans prénom pour lever le doute.
fn civil(v: &Donnee) -> Option<(Civilite, String, String)> {
    let (genre, forme, nom) = civilite(&v.valeur).filter(|_| v.nature == Nature::Nom)?;
    match personnes::mots_du_nom(nom).as_slice() {
        [seul] => Some((genre, format!("{forme} {seul}"), seul.clone())),
        _ => None,
    }
}
fn index(v: &Donnee) -> (Nature, String) {
    (
        v.nature,
        match v.nature {
            Nature::Nom => civil(v).map_or_else(|| cle(&v.valeur), |(_, k, _)| k),
            Nature::Telephone => cle(&v.valeur),
            _ => v.valeur.to_lowercase(),
        },
    )
}
/// Un morceau de nom ne fait pas une personne de plus : il reste à rattacher.
fn incomplet(v: &Donnee) -> bool {
    v.nature == Nature::Nom
        && match civil(v) {
            Some((genre, ..)) => genre == Civilite::Incertaine,
            None => initiale(&v.valeur) || v.valeur.split_whitespace().nth(1).is_none(),
        }
}
impl Dictionnaire {
    pub fn nouveau<'a>(donnees: impl IntoIterator<Item = &'a Donnee>) -> Self {
        let mut d = Self::default();
        let liste: Vec<_> = donnees.into_iter().collect();
        // Une adresse est plus précise qu'un nom. Deux adresses distinctes
        // au même nom constituent deux candidats, même sur des vues éloignées.
        // « Mme Dupont » attend que tous les prénoms soient connus.
        for (n, civile) in [
            (Nature::Courriel, false),
            (Nature::Nom, false),
            (Nature::Nom, true),
            (Nature::Telephone, false),
            (Nature::Adresse, false),
            (Nature::Reference, false),
            (Nature::Identifiant, false),
            (Nature::Secret, false),
        ] {
            for &v in &liste {
                if n == v.nature
                    && !incomplet(v)
                    && civil(v).is_some() == civile
                    && d.candidats(v).is_empty()
                {
                    let i = d.entites.len();
                    d.indices.entry(index(v)).or_default().push(i);
                    d.reserve.insert(cle(&v.valeur));
                    if n == Nature::Courriel {
                        d.reserve.insert(cle(v.valeur.split('@').next().unwrap()));
                    }
                    for f in formes(v) {
                        d.personnes.entry(f).or_default().push(i);
                    }
                    d.entites.push(v.clone());
                }
            }
        }
        // Écarter une identité pour toute la série, courriel compris. Un suffixe
        // numérique ne doit jamais suffire à « changer » une personne réelle.
        let racines: HashSet<_> = d
            .reserve
            .iter()
            .map(|s| s.trim_end_matches(|c: char| c.is_ascii_digit()))
            .collect();
        // « Camille Roy » donné à Paul Roy laisserait son nom lisible. Quand la série
        // emploie tous les noms du répertoire, il ne reste que la règle précédente.
        let connue = |k: &str| d.personnes.contains_key(&(Forme::Seule, k.to_owned()));
        let noms = [
            "Camille Roy",
            "Noé Vidal",
            "Alex Lenoir",
            "Lou Robin",
            "Charlie Marin",
            "Alix Rivière",
            "Maël Blanc",
            "Célia Costa",
            "Nina Bernard",
            "Hugo Petit",
            "Jade Simon",
            "Sacha Leroy",
        ];
        let (mut libres, mut partages) = (vec![], vec![]);
        for tour in 0..noms.len() {
            for (i, nom) in noms.iter().enumerate() {
                let prenom = nom.split_once(' ').unwrap().0;
                let famille = noms[(i + tour) % noms.len()].split_once(' ').unwrap().1;
                let nom = format!("{prenom} {famille}");
                if racines.contains(cle(&nom).as_str()) {
                    continue;
                }
                let partage = connue(&cle(prenom)) || connue(&cle(famille));
                let liste = if partage { &mut partages } else { &mut libres };
                liste.push((nom, format!("{}.{}", cle(prenom), cle(famille))));
            }
        }
        d.identites = if libres.is_empty() { partages } else { libres };
        d
    }
    pub fn contient_une_valeur(&self, s: &str) -> bool {
        let valeur = cle(s);
        self.reserve
            .iter()
            .any(|mot| !mot.is_empty() && valeur.contains(mot))
    }
    pub fn entites(&self) -> &[Donnee] {
        &self.entites
    }
    pub fn candidats(&self, v: &Donnee) -> Vec<usize> {
        self.rapprocher(v).0
    }
    /// Les entités que `v` peut désigner, et si l'écriture suffit à choisir quand il n'en
    /// reste qu'une.
    fn rapprocher(&self, v: &Donnee) -> (Vec<usize>, bool) {
        let exact = self.indices.get(&index(v)).cloned().unwrap_or_default();
        if !matches!(v.nature, Nature::Nom | Nature::Identifiant) {
            return (exact, true);
        }
        let par = |f: Forme, k: &str| self.personnes.get(&(f, k.to_owned()));
        if let Some((genre, _, nom)) = civil(v) {
            if !exact.is_empty() {
                return (exact, true);
            }
            // Le nom seul ne dit pas qui : Marie Dupont, ou son frère. Une autre civilité
            // l'exclut.
            let mut v = par(Forme::Seule, &nom).cloned().unwrap_or_default();
            v.retain(|&i| {
                !matches!(
                    (genre, civil(&self.entites[i]).map(|c| c.0)),
                    (Civilite::Monsieur, Some(Civilite::Madame))
                        | (Civilite::Madame, Some(Civilite::Monsieur))
                )
            });
            return (v, false);
        }
        let mut lettres = v.valeur.split(|c: char| !c.is_alphabetic());
        if v.nature == Nature::Nom && lettres.all(|l| l.chars().count() < 2) {
            let v = par(Forme::Initiales, &cle(&v.valeur));
            return (v.cloned().unwrap_or_default(), false);
        }
        if v.nature == Nature::Nom && initiale(&v.valeur) {
            let connues = par(Forme::Initiale, &cle(&v.valeur));
            let v = self.entites.iter().enumerate().filter(|(i, e)| {
                matches!(e.nature, Nature::Nom | Nature::Courriel)
                    && (connues.is_some_and(|c| c.contains(i))
                        || correspond(&v.valeur, e.valeur.split('@').next().unwrap_or_default()))
            });
            return (v.map(|(i, _)| i).collect(), true);
        }
        if v.nature == Nature::Nom && !exact.is_empty() {
            // Le même nom porté par un courriel : ce sont autant de personnes possibles.
            return (exact, true);
        }
        // `jean.martin2` peut être un homonyme : le numéro laisse la personne à choisir.
        let k = cle(&v.valeur);
        let sans_numero = k.trim_end_matches(char::is_numeric);
        for (k, entier) in [(k.as_str(), true), (sans_numero, false)] {
            for f in [
                Forme::Adresse,
                Forme::Complete,
                Forme::Inversee,
                Forme::Boite,
                Forme::Initiale,
                Forme::Abregee,
                Forme::Seule,
            ] {
                if let Some(trouvees) = par(f, k) {
                    return (trouvees.clone(), entier && f.sure(v.nature));
                }
            }
        }
        (exact, true)
    }
    pub fn automatique(&self, v: &Donnee) -> Option<usize> {
        match self.rapprocher(v) {
            (v, true) if v.len() == 1 => Some(v[0]),
            _ => None,
        }
    }
    pub fn exemple(&self, i: usize, n: Nature, graine: usize) -> String {
        let personne = self
            .entites
            .get(i)
            .is_some_and(|e| matches!(e.nature, Nature::Nom | Nature::Courriel));
        if matches!(n, Nature::Nom | Nature::Courriel) || (n == Nature::Identifiant && personne) {
            if self.identites.is_empty() {
                return String::new();
            }
            let k = i + graine;
            let (nom, adresse) = &self.identites[k % self.identites.len()];
            let tour = k / self.identites.len();
            let suffixe = if tour == 0 {
                String::new()
            } else {
                format!("{}", tour + 1)
            };
            return match n {
                Nature::Nom => format!("{nom}{suffixe}"),
                // L'identifiant d'une personne suit son nom d'exemple, comme son courriel.
                Nature::Identifiant => format!("{adresse}{suffixe}"),
                _ => format!("{adresse}{suffixe}@example.org"),
            };
        }
        let mut cycle = graine;
        loop {
            let k = i + cycle;
            let v = match n {
                Nature::Nom | Nature::Courriel | Nature::Secret => return String::new(),
                Nature::Telephone => format!(
                    "+1 202 555 01{:02}{}",
                    k % 100,
                    if k < 100 {
                        String::new()
                    } else {
                        format!(" x{}", k / 100)
                    }
                ),
                Nature::Adresse => format!("{}, rue Exemple, 00000 Démo", 10 + k),
                Nature::Reference => format!("EX-{:04}", 1200 + k),
                Nature::Identifiant => format!("demo-{:03}", k + 1),
            };
            if !self.reserve.contains(&cle(&v)) {
                return v;
            }
            cycle += self.entites.len().max(1);
        }
    }
}

#[cfg(test)]
mod tests;
