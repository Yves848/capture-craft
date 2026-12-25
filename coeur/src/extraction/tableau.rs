use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Alerte {
    Ambigu,
    Incertain,
    Absent,
    Masque,
    Multiple,
    Type,
    Date,
    Decalage,
    Calcul,
    Colonne,
    Doublon,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cellule {
    pub valeur: String,
    pub zone: Option<RectPx>,
    pub alerte: Option<Alerte>,
    pub suggestion: Option<String>,
    /// Zéro désigne le prolongement d’une cellule fusionnée.
    pub largeur: usize,
    pub decision: bool,
}
impl Cellule {
    pub fn nouvelle(valeur: String, zone: Option<RectPx>) -> Self {
        let suggestion = correction(&valeur);
        Self {
            valeur,
            zone,
            alerte: suggestion.as_ref().map(|_| Alerte::Ambigu),
            suggestion,
            largeur: 1,
            decision: false,
        }
    }
    pub(super) fn des_mots(m: &[Mot]) -> Self {
        Self::nouvelle(joindre(m), cadre(m))
    }
    /// Un nombre plausible peut être faux sans contenir un caractère
    /// ambigu. Le seuil déclenche une relecture, jamais une substitution.
    pub(super) fn structuree(m: &[Mot]) -> Self {
        const SEUIL_RELECTURE: u8 = 85;
        let mut c = Self::des_mots(m);
        if c.alerte.is_none()
            && m.iter().any(|mot| {
                mot.confiance.is_some_and(|v| v < SEUIL_RELECTURE)
                    && mot.texte.bytes().any(|b| b.is_ascii_digit())
            })
        {
            c.signaler(Alerte::Incertain)
        }
        c
    }
    pub fn vide() -> Self {
        Self::nouvelle(String::new(), None)
    }
    pub fn signaler(&mut self, a: Alerte) {
        if a == Alerte::Masque {
            self.valeur.clear();
            self.suggestion = None;
        }
        self.alerte = Some(a);
    }
    pub fn corriger(&mut self, s: String) -> bool {
        if self.alerte == Some(Alerte::Masque) || self.largeur == 0 {
            return false;
        }
        self.valeur = s;
        self.alerte = None;
        self.suggestion = None;
        self.decision = true;
        true
    }
}
/// S, B et G ne se lisent comme 5, 8 et 6 qu'entre deux chiffres d'un même
/// nombre. Au bord, « 16 GB », « B12 » ou « S24 » sont des écritures justes.
fn dans_un_nombre(p: &str, i: usize) -> bool {
    let meme = |c: char| c.is_alphanumeric() || matches!(c, ',' | '.');
    let chiffre = |c: char| c.is_ascii_digit();
    p[..i].chars().rev().take_while(|c| meme(*c)).any(chiffre)
        && p[i + 1..].chars().take_while(|c| meme(*c)).any(chiffre)
}
/// Une hypothèse, jamais une substitution dans le texte reconnu.
fn correction(s: &str) -> Option<String> {
    let mut change = false;
    let v = s
        .split_inclusive(char::is_whitespace)
        .map(|p| {
            let chiffres = p.chars().filter(char::is_ascii_digit).count();
            if chiffres < 2 {
                return p.to_string();
            }
            let lu: Option<String> = p
                .char_indices()
                .map(|(i, c)| match c {
                    'O' | 'o' => Some('0'),
                    'I' | 'l' => Some('1'),
                    'Z' => Some('2'),
                    'S' if dans_un_nombre(p, i) => Some('5'),
                    'B' if dans_un_nombre(p, i) => Some('8'),
                    'G' if dans_un_nombre(p, i) => Some('6'),
                    _ => (c.is_ascii_digit() || ".,-+€$%:/".contains(c) || c.is_whitespace())
                        .then_some(c),
                })
                .collect();
            let t = lu.unwrap_or_else(|| p.to_string());
            change |= p != t;
            t
        })
        .collect();
    change.then_some(v)
}
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Grille {
    pub noms: Vec<String>,
    pub types: Vec<Type>,
    pub lignes: Vec<Vec<Cellule>>,
}
impl Grille {
    /// Une grille dont les repères facultatifs sont tous absents n’est pas
    /// une ligne prête à exporter. Les anomalies gardent leur propre motif.
    pub fn sans_resultat(&self) -> bool {
        self.lignes
            .iter()
            .flatten()
            .all(|c| c.valeur.trim().is_empty() && c.alerte.is_none())
    }
    pub fn avec(noms: &[&str]) -> Self {
        Self {
            noms: noms.iter().map(|s| s.to_string()).collect(),
            types: vec![Type::Texte; noms.len()],
            lignes: vec![],
        }
    }
    pub fn alertes(&self) -> impl Iterator<Item = (usize, usize, Alerte)> + '_ {
        self.lignes.iter().enumerate().flat_map(|(i, r)| {
            r.iter()
                .enumerate()
                .filter_map(move |(j, c)| c.alerte.map(|a| (i, j, a)))
        })
    }
    pub fn texte(&self) -> String {
        self.lignes
            .iter()
            .map(|r| {
                r.iter()
                    .map(|c| c.valeur.as_str())
                    .collect::<Vec<_>>()
                    .join("\t")
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub fn fusionner(&mut self, i: usize, j: usize) -> bool {
        let Some(r) = self.lignes.get_mut(i) else {
            return false;
        };
        let Some(c) = r.get(j) else { return false };
        let k = j + c.largeur;
        if j == k || k >= r.len() || r[j..=k].iter().any(|c| c.alerte.is_some()) {
            return false;
        }
        let mut suite = std::mem::replace(&mut r[k], Cellule::vide());
        r[k].largeur = 0;
        let a = &mut r[j];
        if !a.valeur.is_empty() && !suite.valeur.is_empty() {
            a.valeur.push(' ')
        }
        a.valeur.push_str(&std::mem::take(&mut suite.valeur));
        a.largeur += suite.largeur;
        a.zone = a.zone.into_iter().chain(suite.zone).reduce(union);
        true
    }
    pub fn separer(&mut self, i: usize, j: usize) -> bool {
        let Some(r) = self.lignes.get_mut(i) else {
            return false;
        };
        let Some(c) = r.get(j) else { return false };
        let n = c.largeur;
        if n < 2 || j + n > r.len() {
            return false;
        }
        for c in &mut r[j..j + n] {
            c.largeur = 1;
        }
        true
    }
    pub fn colonne(&mut self, j: usize, ajout: bool) -> bool {
        if (ajout && (j > self.noms.len() || self.noms.len() >= 256))
            || (!ajout && (j >= self.noms.len() || self.noms.len() < 2))
            || self.lignes.iter().flatten().any(|c| c.largeur != 1)
        {
            return false;
        }
        if ajout {
            self.noms.insert(j, format!("C{}", self.noms.len() + 1));
            self.types.insert(j, Type::Texte);
            for r in &mut self.lignes {
                r.insert(j, Cellule::vide());
            }
        } else {
            self.noms.remove(j);
            self.types.remove(j);
            for r in &mut self.lignes {
                r.remove(j);
            }
        }
        true
    }
    /// Conserve les rangées irrégulières. Une colonne ajoutée dans un des
    /// tableaux n'entraîne jamais de décalage silencieux des suivants.
    pub fn ajouter(&mut self, autre: &Self) -> bool {
        if self.noms.is_empty() {
            *self = autre.clone();
            return true;
        }
        if self.noms != autre.noms || self.types != autre.types {
            return false;
        }
        self.lignes.extend_from_slice(&autre.lignes);
        true
    }
}
/// Le blanc au-delà duquel deux mots sont dans deux cellules différentes.
fn blanc(hauteur: u32) -> u32 {
    hauteur * 5 / 4
}
impl Page {
    /// Un masque collé à la cellule cache son début ou sa fin. S'il ne laisse
    /// à un mot aucune place avant la colonne voisine, c'est elle qu'il cache.
    /// `voisines` donne la fin de la colonne précédente et le début de la suivante.
    fn entamee(&self, z: RectPx, voisines: [Option<u32>; 2]) -> bool {
        let portee = blanc(z.hauteur);
        let [avant, apres] = self.masques_proches(z, portee);
        self.masques.iter().any(|m| touche(z, *m))
            || avant.is_some_and(|x| voisines[0].is_none_or(|c| x > c + portee))
            || apres.is_some_and(|x| voisines[1].is_none_or(|c| x + portee < c))
    }
    pub fn tableau(&self) -> Grille {
        // La rangée la plus découpée donne les axes. Une cellule qui couvre
        // plusieurs axes est une fusion probable, réversible dans la grille.
        let rangees: Vec<Vec<&[Mot]>> = self
            .mots
            .iter()
            .map(|r| {
                let mut cases = Vec::new();
                let mut debut = 0;
                for k in 1..r.len() {
                    let (a, b) = (r[k - 1].zone, r[k].zone);
                    if b.x.saturating_sub(droite(a)) > blanc(a.hauteur.max(b.hauteur)) {
                        cases.push(&r[debut..k]);
                        debut = k;
                    }
                }
                cases.push(&r[debut..]);
                cases
            })
            .collect();
        let Some(pivot) = rangees.iter().max_by_key(|r| r.len()) else {
            return Grille::default();
        };
        if pivot.len() > 256 {
            return Grille::default();
        }
        let axes: Vec<_> = pivot.iter().filter_map(|m| cadre(m)).collect();
        let n = axes.len();
        let mut g = Grille {
            noms: (1..=n).map(|j| format!("C{j}")).collect(),
            types: vec![Type::Texte; n],
            lignes: vec![],
        };
        for r in rangees {
            let mut ligne = vec![Cellule::vide(); n];
            let mut prochain = 0;
            for (i, m) in r.iter().enumerate() {
                let Some(z) = cadre(m) else { continue };
                let max = n - (r.len() - i);
                let j = (prochain..=max)
                    .min_by_key(|&j| {
                        let a = axes[j];
                        a.x.abs_diff(z.x).min(droite(a).abs_diff(droite(z)))
                    })
                    .unwrap_or(max);
                let fin = (j + 1..=max)
                    .take_while(|&k| droite(z) > axes[k].x + axes[k].largeur / 2)
                    .last()
                    .unwrap_or(j);
                let mut c = Cellule::structuree(m);
                c.largeur = fin - j + 1;
                let voisines = [
                    j.checked_sub(1).map(|k| droite(axes[k])),
                    axes.get(fin + 1).map(|a| a.x),
                ];
                if self.entamee(z, voisines) {
                    c.signaler(Alerte::Masque)
                }
                ligne[j] = c;
                for c in &mut ligne[j + 1..fin + 1] {
                    c.largeur = 0;
                }
                prochain = fin + 1;
            }
            for (j, c) in ligne.iter_mut().enumerate() {
                if c.largeur == 1 && c.zone.is_none() {
                    let rang = cadre(r[0]).unwrap();
                    let z = RectPx {
                        x: axes[j].x,
                        largeur: axes[j].largeur,
                        ..rang
                    };
                    c.zone = Some(z);
                    c.signaler(if self.masques.iter().any(|m| touche(*m, z)) {
                        Alerte::Masque
                    } else {
                        Alerte::Colonne
                    });
                }
            }
            g.lignes.push(ligne)
        }
        g
    }
}
