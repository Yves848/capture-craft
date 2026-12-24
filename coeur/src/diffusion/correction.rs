//! Corriger un texte Markdown sans réécrire ce que personne n'a touché. Le champ de saisie
//! montre un texte, le document porte sa source : les deux se comparent mot à mot, et seuls
//! les mots changés sont échappés. Une entité, un échappement ou une adresse déjà en place
//! ressortent octet pour octet.
use regex::Regex;
use std::ops::Range;
use std::sync::LazyLock;

/// Un texte lu, chaque signe avec la source qui le porte, et la mise en forme qui les
/// sépare : `**` n'est pas lu, il reste où il est.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Source {
    signes: Vec<(char, Range<usize>)>,
    formes: Vec<(usize, Range<usize>)>,
    fin: usize,
}
impl Source {
    pub(super) fn de(debut: usize) -> Self {
        Self {
            fin: debut,
            ..Self::default()
        }
    }
    /// La source telle quelle : ce qu'on lit est ce qui est écrit.
    pub(super) fn brute(s: &str) -> Self {
        let mut t = Self::de(0);
        t.ajouter(s, s, 0..s.len());
        t
    }
    /// `r` montre `lu`. Ce qui le précède sans avoir été lu est de la mise en forme, sauf la
    /// barre oblique qui protège le signe suivant.
    pub(super) fn ajouter(&mut self, s: &str, lu: &str, mut r: Range<usize>) {
        let mut debut = self.fin;
        if debut < r.start && &s[debut..r.start] != "\\" {
            self.formes.push((self.signes.len(), debut..r.start));
            debut = r.start;
        }
        // Les accents graves entourent le code sans en faire partie.
        let fin = r.end;
        if s[r.clone()].starts_with('`')
            && let Some(n) = s[r.clone()].find(lu)
        {
            r = r.start + n..r.start + n + lu.len();
            self.formes.push((self.signes.len(), debut..r.start));
            debut = r.start;
        }
        if s[r.clone()] == *lu {
            self.signes.extend(lu.char_indices().map(|(i, c)| {
                let a = if i == 0 { debut } else { r.start + i };
                (c, a..r.start + i + c.len_utf8())
            }));
        } else {
            // Une entité : le premier signe la porte entière.
            self.signes.extend(lu.chars().enumerate().map(|(i, c)| {
                let a = if i == 0 { debut } else { r.end };
                (c, a..r.end)
            }));
        }
        self.fin = r.end;
        self.clore(fin);
    }
    /// La mise en forme qui suit le dernier signe lu, jusqu'à `fin`.
    pub(super) fn clore(&mut self, fin: usize) {
        if self.fin < fin {
            self.formes.push((self.signes.len(), self.fin..fin));
            self.fin = fin;
        }
    }
    pub(super) fn fin(&self) -> usize {
        self.fin
    }
    /// `nouveau` à la place du texte lu. `echapper` reçoit chaque suite de mots ajoutés, et
    /// apprend si elle ouvre la ligne.
    pub(super) fn corriger(
        &self,
        s: &str,
        nouveau: &str,
        echapper: impl Fn(&str, bool) -> String,
    ) -> String {
        let ancien: String = self.signes.iter().map(|(c, _)| c).collect();
        let (a, b) = (mots(&ancien), mots(nouveau));
        let mut sortie = String::new();
        let mut formes = self.formes.iter().peekable();
        let mut mise_en_forme = |sortie: &mut String, n: usize| {
            while let Some((_, r)) = formes.next_if(|(i, _)| *i <= n) {
                sortie.push_str(&s[r.clone()]);
            }
        };
        let (mut i, mut j, mut n) = (0, 0, 0);
        for (k, l) in communs(&a, &b).into_iter().chain([(a.len(), b.len())]) {
            if i < k {
                mise_en_forme(&mut sortie, n);
            }
            if j < l {
                let ajout: String = b[j..l].concat();
                let tete = sortie.is_empty();
                sortie.push_str(&echapper(&ajout, tete));
            }
            n += a[i..k].iter().map(|m| m.chars().count()).sum::<usize>();
            for _ in a.get(k).into_iter().flat_map(|m| m.chars()) {
                mise_en_forme(&mut sortie, n);
                sortie.push_str(&s[self.signes[n].1.clone()]);
                n += 1;
            }
            (i, j) = (k + 1, l + 1);
        }
        mise_en_forme(&mut sortie, n);
        sortie
    }
}

/// Un mot, une adresse, une entité ou un échappement d'un seul tenant, sinon un signe.
fn mots(s: &str) -> Vec<&str> {
    static MOTS: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(
            r"(?s)https?://[^\s<>]+|&#?[A-Za-z0-9]{1,32};|\\[!-/:-@\[-`{-~]|[\p{L}\p{M}\p{N}]+|\s+|.",
        )
        .unwrap()
    });
    MOTS.find_iter(s).map(|m| m.as_str()).collect()
}

/// Les mots gardés, `(rang dans a, rang dans b)` : la plus longue suite commune.
fn communs(a: &[&str], b: &[&str]) -> Vec<(usize, usize)> {
    let tete = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let queue = a[tete..]
        .iter()
        .rev()
        .zip(b[tete..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    let (m, n) = (a.len() - tete - queue, b.len() - tete - queue);
    let (x, y) = (&a[tete..tete + m], &b[tete..tete + n]);
    // `longueur[i][j]` : la plus longue suite commune à `x[i..]` et `y[j..]`. Les deux textes
    // sont bornés à 4 096 octets.
    let mut longueur = vec![0u16; (m + 1) * (n + 1)];
    for i in (0..m).rev() {
        for j in (0..n).rev() {
            longueur[i * (n + 1) + j] = if x[i] == y[j] {
                longueur[(i + 1) * (n + 1) + j + 1] + 1
            } else {
                longueur[(i + 1) * (n + 1) + j].max(longueur[i * (n + 1) + j + 1])
            };
        }
    }
    let mut v: Vec<_> = (0..tete).map(|i| (i, i)).collect();
    let (mut i, mut j) = (0, 0);
    while i < m && j < n {
        if x[i] == y[j] {
            v.push((tete + i, tete + j));
            (i, j) = (i + 1, j + 1);
        } else if longueur[(i + 1) * (n + 1) + j] >= longueur[i * (n + 1) + j + 1] {
            i += 1
        } else {
            j += 1
        }
    }
    v.extend((0..queue).map(|k| (tete + m + k, tete + n + k)));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    fn brut(ancien: &str, nouveau: &str) -> String {
        Source::brute(ancien).corriger(ancien, nouveau, |s, tete| {
            format!("{}{s}]", if tete { "^[" } else { "[" })
        })
    }
    #[test]
    fn seuls_les_mots_changes_passent_par_l_echappement() {
        for (ancien, nouveau, attendu) in [
            ("a&nbsp;: b", "a&nbsp;: b", "a&nbsp;: b"),
            (
                "Réserver&nbsp;: prix",
                "Choisir&nbsp;: prix",
                "^[Choisir]&nbsp;: prix",
            ),
            (
                "1\\. Réserver, \\*Réserver\\*",
                "1\\. Payer, \\*Payer\\*",
                "1\\. [Payer], \\*[Payer]\\*",
            ),
            (
                "https://a.be/x_y et a",
                "https://a.be/x_y et b",
                "https://a.be/x_y et [b]",
            ),
            (
                "https://a.be/x_y",
                "https://a.be/x_z",
                "^[https://a.be/x_z]",
            ),
            ("un deux trois", "un trois", "un trois"),
            ("un trois", "un deux trois", "un [deux ]trois"),
            ("", "neuf", "^[neuf]"),
        ] {
            assert_eq!(brut(ancien, nouveau), attendu);
        }
    }
}
