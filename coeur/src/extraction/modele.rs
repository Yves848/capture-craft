use super::*;
use regex::RegexBuilder;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Modele {
    pub format: String,
    pub version: u8,
    pub nom: String,
    /// Convention des nombres et des dates, indépendante de la langue de l'OCR.
    pub langue: String,
    pub champs: Vec<Champ>,
}
impl Default for Modele {
    fn default() -> Self {
        Self {
            format: "capture-craft/extraction".into(),
            version: 1,
            nom: String::new(),
            langue: "fr".into(),
            champs: vec![],
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Position {
    #[default]
    Libelle,
    Fixe,
    Relative,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Champ {
    pub nom: String,
    pub nature: Type,
    pub position: Position,
    /// Pixels pour Fixe, dix-millièmes des dimensions du rendu pour Relative.
    pub zone: Option<RectPx>,
    pub libelles: Vec<String>,
    pub obligatoire: bool,
    pub repeter: bool,
    pub prefixe: String,
    pub motif: String,
    /// Noms des champs dont ce montant doit être la somme.
    pub somme: Vec<String>,
}
pub fn relative(r: RectPx, page: RectPx) -> RectPx {
    let f = |v: u32, d: u32| ((v as u64 * 10000) / d.max(1) as u64) as u32;
    let (x, y) = (f(r.x, page.largeur), f(r.y, page.hauteur));
    RectPx {
        x,
        y,
        largeur: (f(droite(r), page.largeur) - x).max(1),
        hauteur: (f(bas(r), page.hauteur) - y).max(1),
    }
}
fn propre(s: &str) -> String {
    s.trim_matches(|c: char| c.is_whitespace() || c == ':' || c == '=')
        .to_lowercase()
}
fn expression(m: &str) -> Result<regex::Regex, regex::Error> {
    RegexBuilder::new(m)
        .size_limit(512 * 1024)
        .dfa_size_limit(1024 * 1024)
        .build()
}
impl Modele {
    pub fn lire(s: &str) -> Option<Self> {
        if s.len() > 256 * 1024 {
            return None;
        }
        let m: Self = serde_json::from_str(s).ok()?;
        m.valide().then_some(m)
    }
    pub fn valide(&self) -> bool {
        if self.format != "capture-craft/extraction"
            || self.version != 1
            || self.nom.len() > 256
            || !matches!(self.langue.as_str(), "fr" | "en")
            || !(1..=64).contains(&self.champs.len())
        {
            return false;
        }
        let mut noms = BTreeSet::new();
        self.champs.iter().all(|c| {
            !c.nom.trim().is_empty()
                && c.nom.len() <= 128
                && noms.insert(propre(&c.nom))
                && c.libelles.len() <= 32
                && c.libelles
                    .iter()
                    .all(|s| !propre(s).is_empty() && s.len() <= 256)
                && c.prefixe.len() <= 256
                && c.motif.len() <= 1024
                && (c.motif.is_empty() || expression(&c.motif).is_ok())
                && c.somme
                    .iter()
                    .all(|n| *n != c.nom && self.champs.iter().any(|a| a.nom == *n))
                && match c.position {
                    Position::Libelle => !c.libelles.is_empty() && c.zone.is_none(),
                    _ => c.zone.is_some_and(|r| {
                        let max = if c.position == Position::Fixe {
                            1_000_000
                        } else {
                            10000
                        };
                        r.largeur > 0
                            && r.hauteur > 0
                            && r.x.saturating_add(r.largeur) <= max
                            && r.y.saturating_add(r.hauteur) <= max
                    }),
                }
        })
    }
    pub fn appliquer(&self, page: &Page) -> Grille {
        if !self.valide() {
            return Grille::default();
        }
        let mut g = Grille {
            noms: self.champs.iter().map(|c| c.nom.clone()).collect(),
            types: self.champs.iter().map(|c| c.nature).collect(),
            lignes: vec![],
        };
        let colonnes: Vec<_> = self
            .champs
            .iter()
            .map(|champ| champ.lire(page, &self.langue))
            .collect();
        let n = colonnes.iter().map(Vec::len).max().unwrap_or(1).max(1);
        for i in 0..n {
            let mut r: Vec<_> = self
                .champs
                .iter()
                .zip(&colonnes)
                .map(|(c, col)| {
                    let mut v = col
                        .get(if c.repeter { i } else { 0 })
                        .cloned()
                        .unwrap_or_else(Cellule::vide);
                    if v.alerte.is_none() && v.valeur.is_empty() && c.obligatoire {
                        v.signaler(Alerte::Absent)
                    }
                    v
                })
                .collect();
            self.controler_sommes(&mut r, None);
            g.lignes.push(r);
        }
        g
    }
    /// Après une modification, revérifier uniquement les montants touchés.
    /// Une autre colonne ne doit pas annuler une décision de relecture.
    pub fn controler_sommes(&self, ligne: &mut [Cellule], modification: Option<usize>) {
        if ligne.len() != self.champs.len() {
            return;
        }
        for (j, c) in self.champs.iter().enumerate() {
            if c.somme.is_empty() || !matches!(ligne[j].alerte, None | Some(Alerte::Calcul)) {
                continue;
            }
            if let Some(k) = modification
                && j != k
                && !self.champs.get(k).is_some_and(|v| c.somme.contains(&v.nom))
            {
                continue;
            }
            let total = c
                .somme
                .iter()
                .map(|s| {
                    let k = self.champs.iter().position(|v| v.nom == *s)?;
                    ligne[k].valeur.parse::<f64>().ok()
                })
                .sum::<Option<f64>>();
            let bon = total
                .zip(ligne[j].valeur.parse::<f64>().ok())
                .is_some_and(|(x, y)| (x - y).abs() < 0.005);
            ligne[j].alerte = (!bon).then_some(Alerte::Calcul);
        }
    }
}
impl Champ {
    pub fn cible(&self, page: RectPx) -> Option<RectPx> {
        let r = self.zone?;
        let f = |v: u32, d: u32| ((v as u64 * d as u64) / 10000) as u32;
        Some(match self.position {
            Position::Libelle => return None,
            Position::Fixe => r,
            Position::Relative => RectPx {
                x: f(r.x, page.largeur),
                y: f(r.y, page.hauteur),
                largeur: f(r.largeur, page.largeur).max(1),
                hauteur: f(r.hauteur, page.hauteur).max(1),
            },
        })
    }
    fn reperer(&self, r: &[Mot]) -> Option<usize> {
        for l in &self.libelles {
            let mots: Vec<_> = l
                .split_whitespace()
                .map(propre)
                .filter(|v| !v.is_empty())
                .collect();
            if !mots.is_empty()
                && let Some(i) = r
                    .windows(mots.len())
                    .position(|v| v.iter().zip(&mots).all(|(m, s)| propre(&m.texte) == *s))
            {
                let mut fin = i + mots.len();
                while fin < r.len() && matches!(r[fin].texte.as_str(), ":" | "=") {
                    fin += 1
                }
                return Some(fin);
            }
        }
        None
    }
    fn convertir(
        &self,
        brut: &str,
        langue: &str,
        re: Option<&regex::Regex>,
    ) -> Result<String, Alerte> {
        let valeur = brut.strip_prefix(&self.prefixe).unwrap_or(brut).trim();
        if re.is_some_and(|re| !re.is_match(valeur)) {
            return Err(Alerte::Type);
        }
        normaliser(valeur, self.nature, langue)
    }
    /// La saisie manuelle suit les mêmes règles que la lecture initiale.
    pub fn corriger(&self, brut: &str, langue: &str) -> Result<String, Alerte> {
        if brut.trim().is_empty() {
            return if self.obligatoire {
                Err(Alerte::Absent)
            } else {
                Ok(String::new())
            };
        }
        let re = (!self.motif.is_empty())
            .then(|| expression(&self.motif))
            .transpose()
            .map_err(|_| Alerte::Type)?;
        self.convertir(brut, langue, re.as_ref())
    }
    fn lire(&self, page: &Page, langue: &str) -> Vec<Cellule> {
        let mut valeurs = vec![];
        if let Some(z) = self.cible(page.zone) {
            if droite(z) > page.zone.largeur || bas(z) > page.zone.hauteur {
                let mut c = Cellule::vide();
                c.signaler(Alerte::Decalage);
                return vec![c];
            }
            if page.masques.iter().any(|m| touche(z, *m)) {
                let mut c = Cellule::vide();
                c.zone = Some(z);
                if self.obligatoire {
                    c.signaler(Alerte::Masque)
                }
                return vec![c];
            }
            for r in &page.mots {
                let m: Vec<_> = r.iter().filter(|m| touche(z, m.zone)).cloned().collect();
                if m.is_empty() {
                    continue;
                }
                let mut c = Cellule::structuree(&m);
                if !self.libelles.is_empty()
                    && !self
                        .reperer(r)
                        .is_some_and(|i| r.get(i).is_some_and(|a| touche(z, a.zone)))
                {
                    c.signaler(Alerte::Decalage);
                    c.suggestion = None;
                }
                valeurs.push(c);
            }
        } else {
            let mut masque = None;
            for r in &page.mots {
                let Some(i) = self.reperer(r) else { continue };
                let repere = r[i - 1].zone;
                let suite = &r[i..];
                // Le blanc au-delà duquel un mot n'appartient plus à la valeur.
                let blanc = repere.hauteur * 2;
                let limite = suite
                    .windows(2)
                    .position(|p| p[1].zone.x.saturating_sub(droite(p[0].zone)) > blanc)
                    .map_or(suite.len(), |i| i + 1);
                let mut c = Cellule::structuree(&suite[..limite]);
                let depart = droite(repere);
                // Un masque à cette portée cache la suite de la valeur : la
                // partie lisible ne doit pas sortir comme une valeur complète.
                let fin = c
                    .zone
                    .map_or(page.zone.largeur, |z| droite(z).saturating_add(blanc + 1));
                let couloir = RectPx {
                    x: depart,
                    largeur: fin.saturating_sub(depart),
                    ..repere
                };
                if let Some(m) = page.masques.iter().find(|m| touche(**m, couloir)) {
                    masque = Some(*m);
                    c = Cellule::vide();
                    c.zone = Some(*m);
                    if self.obligatoire {
                        c.signaler(Alerte::Masque)
                    }
                } else if c.zone.is_none() {
                    c.zone = Some(repere)
                }
                valeurs.push(c);
            }
            if !self.repeter
                && let Some(z) = masque
            {
                // Une seconde occurrence lisible ne peut remplacer la valeur cachée.
                let mut c = Cellule::vide();
                c.zone = Some(z);
                if self.obligatoire {
                    c.signaler(Alerte::Masque)
                }
                return vec![c];
            }
        }
        // Un libellé en fin de phrase (« sur cette commande ») n'est
        // pas un second champ si une seule occurrence porte une valeur.
        if !self.repeter && valeurs.iter().any(|c| !c.valeur.is_empty()) {
            valeurs.retain(|c| !c.valeur.is_empty() || c.alerte.is_some());
        }
        if valeurs.len() > 1 && !self.repeter {
            let masque = valeurs.iter().any(|c| c.alerte == Some(Alerte::Masque));
            valeurs.truncate(1);
            valeurs[0].signaler(if masque {
                Alerte::Masque
            } else {
                Alerte::Multiple
            });
        }
        let re = (!self.motif.is_empty())
            .then(|| expression(&self.motif).ok())
            .flatten();
        for c in &mut valeurs {
            if c.alerte == Some(Alerte::Masque) || c.valeur.is_empty() {
                continue;
            }
            match self.convertir(&c.valeur, langue, re.as_ref()) {
                Ok(v) => c.valeur = v,
                Err(a) if matches!(c.alerte, None | Some(Alerte::Incertain)) => c.signaler(a),
                Err(_) => (),
            }
        }
        valeurs
    }
}
pub fn normaliser(s: &str, t: Type, langue: &str) -> Result<String, Alerte> {
    let s = s.trim();
    match t {
        Type::Nombre | Type::Devise => {
            let mut s = s.to_string();
            if t == Type::Devise {
                for devise in ["€", "$", "£", "EUR", "USD", "GBP", "CHF", "CAD"] {
                    s = s
                        .trim_start_matches(devise)
                        .trim_end_matches(devise)
                        .trim()
                        .to_owned();
                }
            }
            let (dec, sep) = if langue == "fr" {
                (',', '.')
            } else {
                ('.', ',')
            };
            let signe = if s.starts_with('-') { "-" } else { "" };
            let s = s.strip_prefix(['+', '-']).unwrap_or(&s);
            let (entier, frac) = s.split_once(dec).map_or((s, None), |(a, b)| (a, Some(b)));
            let chiffres = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
            let groupes: Vec<_> = entier
                .split(|c: char| c == sep || c.is_whitespace())
                .collect();
            if !chiffres(groupes[0])
                || groupes.len() > 1
                    && (groupes[0].len() > 3
                        || groupes[1..].iter().any(|g| !chiffres(g) || g.len() != 3))
                || frac.is_some_and(|v| !chiffres(v) || t == Type::Devise && v.len() > 2)
            {
                return Err(Alerte::Type);
            }
            let mut n = format!("{signe}{}", groupes.concat());
            if let Some(v) = frac {
                n.push('.');
                n.push_str(v)
            }
            if !n.parse::<f64>().is_ok_and(f64::is_finite) {
                return Err(Alerte::Type);
            }
            Ok(n)
        }
        Type::Date => {
            use chrono::NaiveDate;
            if let Ok(d) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
                return Ok(d.to_string());
            }
            let s = s.replace(['.', '-'], "/");
            let fr = NaiveDate::parse_from_str(&s, "%d/%m/%Y");
            let en = NaiveDate::parse_from_str(&s, "%m/%d/%Y");
            if fr.is_ok() && en.is_ok() && fr != en {
                return Err(Alerte::Date);
            }
            (if langue == "fr" { fr } else { en })
                .map(|d| d.to_string())
                .map_err(|_| Alerte::Type)
        }
        Type::Url
            if !s
                .strip_prefix("https://")
                .or_else(|| s.strip_prefix("http://"))
                .is_some_and(|v| {
                    !v.is_empty() && !v.contains(char::is_whitespace) && !v.starts_with('/')
                }) =>
        {
            Err(Alerte::Type)
        }
        Type::Courriel
            if !s.split_once('@').is_some_and(|(u, d)| {
                !u.is_empty()
                    && d.contains('.')
                    && !d.contains('@')
                    && !s.contains(char::is_whitespace)
            }) =>
        {
            Err(Alerte::Type)
        }
        _ => Ok(s.into()),
    }
}
