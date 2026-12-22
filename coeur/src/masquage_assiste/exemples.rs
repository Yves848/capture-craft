//! Une série privée. Ni les valeurs lues, ni les associations, ni les décisions
//! ponctuelles ne sont sérialisables. Seule la grille de règles passe sur disque.
mod rendu;
use super::{Genre, Observation, chercher, retenir};
use crate::{ImageRvba, LigneLue, RectPx};
use regex::Regex;
pub use rendu::{composer, texte};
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

static MOTIFS: LazyLock<Vec<(Nature, Regex)>> = LazyLock::new(|| {
    [
    (Nature::Adresse,r"(?i)\b\d{1,5}[, ]+((rue|place|avenue|av\.|boulevard|bd|chemin|allée|impasse|route|quai)\s+(\p{L}[\p{L}’'\-]*\s*){1,5}|([\p{L}.'-]+\s+){1,4}(street|road|avenue|lane|drive|blvd|st\.|rd\.))([, ]+\d{4,5}\s+[\p{L}-]+)?"),
    (Nature::Reference,r"(?i)\b(?:[a-z]{2,10}[-_/]\d[\w\-/]*|(?:ref|réf|invoice|commande|order|facture|ticket)\.?[ #:°-]*[a-z]*\d[\w\-/]*)\b|#\d{3,}"),
    (Nature::Identifiant,r"(?i)(?:\b(?:matricule|id|uid|login|identifiant|username|user id)(?:\s*[:=#-]\s*|\s+)[\w.\-]+|@[\w.\-]{2,}|\b[\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12}\b)"),
    (Nature::Nom,r"\b(?:\p{Lu}[\p{L}’'-]+|\p{Lu}\.)(?:\s+(?:(?:de|du|van|von|des|la)\s+){0,2}\p{Lu}[\p{L}’'-]+){1,5}\b"),
].into_iter().map(|(n,r)|(n,Regex::new(r).unwrap())).collect()
});

/// Les intervalles sont exprimés en octets UTF-8. Deux motifs en conflit
/// ne doivent jamais laisser apparaître la fin du plus long.
pub fn relever(s: &str) -> Vec<Mention> {
    Connus::default().mentions(s)
}

/// Deuxième passe sur la série. Un nom déjà repéré dans une vue est
/// recherché aussi dans les autres vues et les textes écrits en minuscules.
#[derive(Default)]
pub struct Connus {
    noms: HashSet<String>,
    adresses: HashSet<String>,
}
impl Connus {
    pub fn de<'a>(donnees: impl IntoIterator<Item = &'a Donnee>) -> Self {
        let mut d = Self::default();
        for v in donnees {
            match v.nature {
                Nature::Nom => {
                    d.noms.insert(cle(&v.valeur));
                }
                Nature::Courriel => {
                    d.adresses.insert(cle(v.valeur.split('@').next().unwrap()));
                }
                _ => {}
            }
        }
        d
    }
    /// Les mots de « Compte de Camille Roy » se chevauchent avec un nom
    /// possible. Chercher toutes les positions, en ignorant accents et casse.
    /// Préférer un courriel concordant, puis les noms courts déjà rencontrés.
    fn personnes(&self, s: &str) -> Vec<Range<usize>> {
        if self.noms.is_empty() && self.adresses.is_empty() {
            return vec![];
        }
        static MOT: LazyLock<Regex> =
            LazyLock::new(|| Regex::new(r"\b\p{L}[\p{L}’'-]*\.?").unwrap());
        let mots: Vec<_> = MOT.find_iter(s).collect();
        let mut candidats = vec![];
        for (i, premier) in mots.iter().enumerate() {
            let mut k = cle(premier.as_str());
            for j in i + 1..(i + 6).min(mots.len()) {
                let avant = &s[mots[j - 1].end()..mots[j].start()];
                if avant.is_empty() || !avant.chars().all(char::is_whitespace) {
                    break;
                }
                k.push_str(&cle(mots[j].as_str()));
                let mail = self.adresses.contains(&k);
                if mail || self.noms.contains(&k) {
                    let fin = mots[j].end() - usize::from(mots[j].as_str().ends_with('.'));
                    candidats.push((!mail, j - i, premier.start()..fin));
                }
            }
        }
        candidats.sort_by_key(|(sans_mail, n, _)| (*sans_mail, *n));
        let mut ranges: Vec<Range<usize>> = vec![];
        for (_, _, r) in candidats {
            if !ranges.iter().any(|a| a.start < r.end && r.start < a.end) {
                ranges.push(r)
            }
        }
        ranges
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
        for (n, re) in MOTIFS.iter() {
            for r in re.find_iter(s) {
                m.push((r.start()..r.start() + r.as_str().trim_end().len(), *n))
            }
        }
        let noms = self.personnes(s);
        // Une fin de nom déjà reconnue prime sur le verbe ou le libellé
        // en tête de phrase. Ne jamais retrancher un suffixe non identifié.
        m.retain(|(r, n)| {
            *n != Nature::Nom
                || !noms
                    .iter()
                    .any(|p| r.start <= p.start && p.start < r.end && r.end <= p.end)
        });
        m.extend(noms.into_iter().map(|r| (r, Nature::Nom)));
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
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'à' | 'â' | 'ä' => 'a',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            _ => c,
        })
        .filter(|c| c.is_alphanumeric())
        .collect()
}
fn initiale(s: &str) -> bool {
    s.split_whitespace()
        .next()
        .is_some_and(|s| s.ends_with('.') || s.chars().count() == 1)
}
fn correspond(nom: &str, autre: &str) -> bool {
    let v = cle(autre);
    if initiale(nom) {
        let s = cle(nom);
        v.starts_with(s.chars().next().unwrap_or(' '))
            && v.ends_with(&cle(nom.split_once(' ').map_or("", |(_, n)| n)))
    } else {
        cle(nom) == v
    }
}
#[derive(Default)]
pub struct Dictionnaire {
    entites: Vec<Donnee>,
    indices: HashMap<(Nature, String), Vec<usize>>,
    reserve: HashSet<String>,
    identites: Vec<(String, String)>,
}
fn index(v: &Donnee) -> (Nature, String) {
    (
        v.nature,
        match v.nature {
            Nature::Nom | Nature::Telephone => cle(&v.valeur),
            _ => v.valeur.to_lowercase(),
        },
    )
}
impl Dictionnaire {
    pub fn nouveau<'a>(donnees: impl IntoIterator<Item = &'a Donnee>) -> Self {
        let mut d = Self::default();
        let liste: Vec<_> = donnees.into_iter().collect();
        // Une adresse est plus précise qu'un nom. Deux adresses distinctes
        // au même nom constituent deux candidats, même sur des vues éloignées.
        for n in [
            Nature::Courriel,
            Nature::Nom,
            Nature::Telephone,
            Nature::Adresse,
            Nature::Reference,
            Nature::Identifiant,
            Nature::Secret,
        ] {
            for &v in &liste {
                if n == v.nature
                    && !(n == Nature::Nom && initiale(&v.valeur))
                    && d.candidats(v).is_empty()
                {
                    let i = d.entites.len();
                    d.indices.entry(index(v)).or_default().push(i);
                    d.reserve.insert(cle(&v.valeur));
                    if n == Nature::Courriel {
                        let pseudo = cle(v.valeur.split('@').next().unwrap());
                        d.reserve.insert(pseudo.clone());
                        d.indices.entry((Nature::Nom, pseudo)).or_default().push(i);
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
        for tour in 0..noms.len() {
            for (i, nom) in noms.iter().enumerate() {
                let prenom = nom.split_once(' ').unwrap().0;
                let famille = noms[(i + tour) % noms.len()].split_once(' ').unwrap().1;
                let nom = format!("{prenom} {famille}");
                if !racines.contains(cle(&nom).as_str()) {
                    d.identites
                        .push((nom, format!("{}.{}", cle(prenom), cle(famille))));
                }
            }
        }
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
        if v.nature != Nature::Nom || !initiale(&v.valeur) {
            return self.indices.get(&index(v)).cloned().unwrap_or_default();
        }
        self.entites
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                if v.nature == Nature::Nom && matches!(e.nature, Nature::Nom | Nature::Courriel) {
                    correspond(&v.valeur, e.valeur.split('@').next().unwrap_or_default())
                } else {
                    v.nature == e.nature && e.valeur.to_lowercase() == v.valeur.to_lowercase()
                }
            })
            .map(|(i, _)| i)
            .collect()
    }
    pub fn automatique(&self, v: &Donnee) -> Option<usize> {
        match self.candidats(v).as_slice() {
            [i] => Some(*i),
            _ => None,
        }
    }
    pub fn exemple(&self, i: usize, n: Nature, graine: usize) -> String {
        if matches!(n, Nature::Nom | Nature::Courriel) {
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
            return if n == Nature::Nom {
                format!("{nom}{suffixe}")
            } else {
                format!("{adresse}{suffixe}@example.org")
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
mod tests {
    use super::*;
    #[test]
    fn un_libelle_ne_doit_pas_emporter_le_prenom_et_laisser_le_nom() {
        let essais = [
            ("Compte de Camille Roy", "Camille Roy"),
            ("Contacter Noe Vidal", "Noe Vidal"),
            ("Contact noé vidal.", "noé vidal"),
            ("Client Camille Roy", "Camille Roy"),
        ];
        let emails = relever("noe.vidal@example.org · camille.roy@example.org");
        for (s, nom) in essais {
            let m = relever(s);
            let d = Connus::de(m.iter().chain(&emails).map(|m| &m.donnee));
            let x = d.mentions(s);
            assert_eq!(x.len(), 1, "{x:?}");
            assert_eq!(x[0].donnee.valeur, nom);
            assert_eq!(x[0].donnee.nature, Nature::Nom);
        }
        assert_eq!(
            relever("Contacter Noe Vidal")[0].donnee.valeur,
            "Contacter Noe Vidal"
        )
    }
    #[test]
    fn six_familles_et_secrets_dans_le_texte() {
        for (nature, s) in [
            (Nature::Nom, "Léa Martin"),
            (Nature::Courriel, "lea.martin@example.org"),
            (Nature::Telephone, "+33 6 22 33 44 55"),
            (Nature::Adresse, "14 rue des Lilas"),
            (Nature::Adresse, "25 Plum Street"),
            (Nature::Reference, "FAC-1234"),
            (Nature::Identifiant, "@lucas"),
            (Nature::Identifiant, "ID:lucas"),
            (Nature::Secret, "192.168.10.17"),
        ] {
            let m = relever(s);
            assert_eq!(m.len(), 1, "{s} {m:?}");
            assert_eq!(m[0].donnee.nature, nature, "{s}");
            assert_eq!(m[0].donnee.valeur, s)
        }
    }
    #[test]
    fn meme_identite_et_initiales_ambigues() {
        let m = relever(
            "Léa Martin · lea.martin@example.org · Louis Martin · louis.martin@example.org · L. Martin",
        );
        let d = Dictionnaire::nouveau(m.iter().map(|m| &m.donnee));
        assert_eq!(d.entites().len(), 2, "{m:?}");
        assert_eq!(d.automatique(&m[0].donnee), Some(0));
        assert_eq!(d.automatique(&m[1].donnee), Some(0));
        assert_eq!(d.automatique(&m[2].donnee), Some(1));
        assert_eq!(d.candidats(&m[4].donnee), vec![0, 1]);
        assert_eq!(d.automatique(&m[4].donnee), None);
        assert_eq!(d.exemple(0, Nature::Nom, 0), "Camille Roy");
        assert_eq!(d.exemple(0, Nature::Courriel, 0), "camille.roy@example.org");
        assert_ne!(d.exemple(1, Nature::Nom, 0), d.exemple(1, Nature::Nom, 1));
    }
    #[test]
    fn une_identite_presente_dans_la_source_est_exclue_meme_avec_un_suffixe() {
        let m =
            relever("Camille Roy · camille.roy@example.org · Noé Vidal · noe.vidal@example.org");
        let d = Dictionnaire::nouveau(m.iter().map(|m| &m.donnee));
        for graine in 0..300 {
            let nom = d.exemple(0, Nature::Nom, graine);
            let mail = d.exemple(0, Nature::Courriel, graine);
            assert!(!d.contient_une_valeur(&nom), "{nom}");
            assert!(!d.contient_une_valeur(&mail), "{mail}");
            assert_eq!(cle(&nom), cle(mail.split('@').next().unwrap()));
            assert_ne!(nom, d.exemple(1, Nature::Nom, graine));
        }
    }
    #[test]
    fn un_homonyme_ne_choisit_pas_le_premier_courriel() {
        let m = relever("Camille Roy · camille.roy@example.org · camille.roy@example.com");
        let d = Dictionnaire::nouveau(m.iter().map(|m| &m.donnee));
        assert_eq!(d.candidats(&m[0].donnee).len(), 2);
        assert_ne!(d.exemple(0, Nature::Nom, 0), "Camille Roy");
        assert_ne!(d.exemple(0, Nature::Courriel, 0), "camille.roy@example.org");
    }
    #[test]
    fn couverture_par_mots_et_doute_du_moteur() {
        use crate::MotLu;
        let i = ImageRvba::new(280, 40, [240; 4].repeat(280 * 40)).unwrap();
        let ligne = LigneLue {
            texte: String::new(),
            cadre: [0., 0., 270., 36.],
            mots: ["pour", "Léa", "Martin"]
                .into_iter()
                .enumerate()
                .map(|(i, s)| MotLu {
                    texte: s.into(),
                    confiance: Some(if i == 1 { 43 } else { 99 }),
                    cadre: [10. + 80. * i as f32, 6., 66., 24.],
                })
                .collect(),
        };
        let z = reperer(&i, &[ligne]);
        assert_eq!(z.len(), 1);
        assert!(z[0].doute);
        assert!(z[0].rect.x > 70 && z[0].rect.x <= 90 && z[0].rect.x + z[0].rect.largeur >= 236);
    }
    #[test]
    fn le_fond_uni_recoit_le_libelle_et_le_fond_complexe_reste_opaque() {
        let r = RectPx {
            x: 4,
            y: 4,
            largeur: 143,
            hauteur: 32,
        };
        let fabriquer = |simple: bool| {
            let mut pixels = [236, 244, 251, 255].repeat(300 * 60);
            for y in 8..32 {
                for x in 12..145 {
                    let a = (y * 300 + x) * 4;
                    if !simple || x % 6 == 0 {
                        pixels[a..a + 4].copy_from_slice(&[21, 50, 80, 255]);
                    }
                }
            }
            let i = ImageRvba::new(300, 60, pixels).unwrap();
            composer(&i, &[(r, "Camille".into(), false)], "Données d’exemple").unwrap()
        };
        let a = fabriquer(true);
        assert_eq!(a.pixel(132, 17), [236, 244, 251, 255]);
        assert!((4..36).any(|y| (4..108).any(|x| a.pixel(x, y)[0] < 80)));
        let b = fabriquer(false);
        assert_eq!(b.pixel(132, 17), [21, 26, 42, 255]);
    }
    #[test]
    fn une_zone_opaque_detruit_aussi_les_canaux_invisibles() {
        let r = RectPx {
            x: 4,
            y: 4,
            largeur: 18,
            hauteur: 12,
        };
        let resultat = |couleur| {
            let mut i = [242, 240, 255, 255].repeat(400 * 80);
            for y in 4..16 {
                for x in 4..22 {
                    let k = (y * 400 + x) * 4;
                    i[k..k + 4].copy_from_slice(couleur)
                }
            }
            let i = ImageRvba::new(400, 80, i).unwrap();
            composer(
                &i,
                &[(r, "un libellé qui ne tient pas".into(), true)],
                "Données d’exemple",
            )
            .unwrap()
        };
        let a = resultat(&[102, 35, 90, 0]);
        let b = resultat(&[230, 15, 20, 255]);
        assert_eq!(a.octets(), b.octets());
        assert_eq!(a.pixel(7, 7), [21, 26, 42, 255]);
        assert_eq!(a.hauteur(), 112);
        let reprise = composer(&a, &[], "Données d’exemple").unwrap();
        assert_eq!(a.hauteur(), reprise.hauteur());
        assert_eq!(a.octets(), reprise.octets());
        assert!(a.octets()[400 * 80 * 4..].contains(&255))
    }
}
