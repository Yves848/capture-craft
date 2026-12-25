//! Les renvois que l'auteur a écrits dans son README : un lien vers le titre d'une étape,
//! ou l'image d'une autre étape. Ils portent un numéro, et le numéro change avec l'ordre.
//!
//! La cible d'un lien se connaît par la version de départ : le lien suit alors son étape.
//! Une étape retirée n'a plus de cible, et un numéro cité dans une phrase peut parler
//! d'autre chose : ceux-là se montrent, ils ne se devinent pas.
use super::{Guide, fusion::Renvoi};
use crate::classement::normaliser;
use std::ops::Range;

pub(super) struct Numerotation {
    ancien_terme: String,
    terme: String,
    /// Pour chaque étape de départ : son image, puis son nouveau rang et sa nouvelle image.
    etapes: Vec<(String, Option<(usize, String)>)>,
}

struct Lien {
    destination: Range<usize>,
    /// Le texte entre crochets, pour un lien ou une image écrits en ligne.
    libelle: Option<Range<usize>>,
}

impl Numerotation {
    pub fn nouvelle(base: &Guide, avant: &[String], suite: &Guide, apres: &[String]) -> Self {
        Self {
            ancien_terme: base.terme.clone(),
            terme: suite.terme.clone(),
            etapes: base
                .etapes
                .iter()
                .zip(avant)
                .map(|(e, image)| {
                    let rang = suite.etapes.iter().position(|a| a.id == e.id);
                    (image.clone(), rang.map(|r| (r, apres[r].clone())))
                })
                .collect(),
        }
    }

    fn inchangee(&self, i: usize) -> bool {
        let (image, suite) = &self.etapes[i];
        self.ancien_terme == self.terme
            && suite
                .as_ref()
                .is_some_and(|(r, nom)| *r == i && nom == image)
    }

    /// Ce que chaque numéro est devenu, pour un texte repris en entier à la main.
    pub fn mouvements(&self) -> Vec<Renvoi> {
        (0..self.etapes.len())
            .filter(|&i| !self.inchangee(i))
            .map(|i| Renvoi {
                ecrit: format!("{} {}", self.ancien_terme, i + 1),
                devient: self.etapes[i]
                    .1
                    .as_ref()
                    .map(|(r, _)| format!("{} {}", self.terme, r + 1)),
                suivi: false,
            })
            .collect()
    }

    /// Le texte de l'auteur, ses liens remis sur leur étape. `genere` est ce que
    /// l'application avait écrit au même endroit, `rejoue` la même chose aux nouveaux rangs :
    /// un numéro qui s'y trouve déjà n'est pas de l'auteur, et une ligne qu'il a laissée
    /// telle quelle prend sa nouvelle forme. Les renvois de l'auteur s'ajoutent à `vus`, dans
    /// l'ordre du texte.
    pub fn suivre(&self, texte: &str, genere: &str, rejoue: &str, vus: &mut Vec<Renvoi>) -> String {
        if (0..self.etapes.len()).all(|i| self.inchangee(i)) {
            return texte.to_owned();
        }
        let (lignes, reste) = lignes_rejouees(texte, genere, rejoue);
        let prise = |place: &Range<usize>| {
            lignes
                .iter()
                .any(|(l, _)| l.start < place.end && place.start < l.end)
        };
        // Chaque endroit reconnu, et par quoi le remplacer.
        let mut reperes: Vec<(Range<usize>, Renvoi)> = Vec::new();
        for lien in liens(texte) {
            if prise(&lien.destination) {
                continue;
            }
            let ecrit = &texte[lien.destination.clone()];
            let Some((i, devient)) = self.cible(ecrit) else {
                continue;
            };
            if self.inchangee(i) {
                continue;
            }
            // « [étape 2](#étape-2) » : le libellé dit la même étape que le lien.
            if let (Some(libelle), Some((r, _))) = (&lien.libelle, &self.etapes[i].1) {
                for (place, n) in self.numeros(&texte[libelle.clone()]) {
                    if n == i {
                        let place = libelle.start + place.start..libelle.start + place.end;
                        let ecrit = texte[place.clone()].to_owned();
                        let devient = Some(self.renommer(&ecrit, *r));
                        reperes.push((
                            place,
                            Renvoi {
                                ecrit,
                                devient,
                                suivi: true,
                            },
                        ));
                    }
                }
            }
            reperes.push((
                lien.destination,
                Renvoi {
                    ecrit: ecrit.to_owned(),
                    suivi: devient.is_some(),
                    devient,
                },
            ));
        }
        let mut deja: Vec<String> = self
            .mentions(&reste)
            .map(|(p, _)| reste[p].to_owned())
            .collect();
        let certains = reperes.len();
        for (place, i) in self.mentions(texte) {
            let ecrit = texte[place.clone()].to_owned();
            if prise(&place) {
                continue;
            }
            if reperes[..certains]
                .iter()
                .any(|(r, _)| r.start < place.end && place.start < r.end)
            {
                continue;
            }
            if let Some(p) = deja.iter().position(|d| *d == ecrit) {
                deja.swap_remove(p);
                continue;
            }
            if self.inchangee(i) {
                continue;
            }
            let devient = self.etapes[i].1.as_ref().map(|(r, image)| {
                if ecrit == self.etapes[i].0 {
                    image.clone()
                } else {
                    self.renommer(&ecrit, *r)
                }
            });
            reperes.push((
                place,
                Renvoi {
                    ecrit,
                    devient,
                    suivi: false,
                },
            ));
        }
        reperes.sort_by_key(|(place, _)| place.start);
        let mut echanges: Vec<_> = reperes
            .iter()
            .filter_map(|(place, r)| Some((place, r.devient.as_deref().filter(|_| r.suivi)?)))
            .chain(lignes.iter().map(|(place, ligne)| (place, *ligne)))
            .collect();
        echanges.sort_by_key(|(place, _)| place.start);
        let mut sortie = String::with_capacity(texte.len());
        let mut fin = 0;
        for (place, nouveau) in echanges {
            sortie.push_str(&texte[fin..place.start]);
            sortie.push_str(nouveau);
            fin = place.end;
        }
        vus.extend(reperes.into_iter().map(|(_, r)| r));
        sortie.push_str(&texte[fin..]);
        sortie
    }

    /// « étape 2 » au rang `r`, avec le mot de l'auteur tant que l'application garde le sien.
    fn renommer(&self, ecrit: &str, r: usize) -> String {
        let mot = ecrit.trim_end_matches(|c: char| c.is_ascii_digit());
        if self.ancien_terme == self.terme {
            format!("{mot}{}", r + 1)
        } else {
            format!("{} {}", self.terme, r + 1)
        }
    }

    /// L'étape que vise une destination, et ce qu'elle devient.
    fn cible(&self, destination: &str) -> Option<(usize, Option<String>)> {
        let chemin = destination.strip_prefix("./").unwrap_or(destination);
        let tete = &destination[..destination.len() - chemin.len()];
        if let Some(diese) = chemin.find('#')
            && matches!(&chemin[..diese], "" | crate::TEXTE_DU_MODE_OPERATOIRE)
        {
            let ancre = &chemin[diese + 1..];
            let chiffres = ancre.bytes().rev().take_while(u8::is_ascii_digit).count();
            let (mot, numero) = ancre.split_at(ancre.len() - chiffres);
            let i = numero.parse::<usize>().ok()?.checked_sub(1)?;
            let (_, suite) = self.etapes.get(i)?;
            if normaliser(&decoder(mot)) != normaliser(&ancre_de(&self.ancien_terme)) {
                return None;
            }
            let devient = suite.as_ref().map(|(r, _)| {
                let mot = if self.ancien_terme == self.terme {
                    mot.to_owned()
                } else {
                    ancre_de(&self.terme)
                };
                format!("{tete}{}#{mot}{}", &chemin[..diese], r + 1)
            });
            return Some((i, devient));
        }
        let nom = &chemin[..chemin.find(['?', '#']).unwrap_or(chemin.len())];
        let i = self.etapes.iter().position(|(image, _)| image == nom)?;
        let devient = self.etapes[i]
            .1
            .as_ref()
            .map(|(_, image)| format!("{tete}{image}{}", &chemin[nom.len()..]));
        Some((i, devient))
    }

    /// Les « étape 2 » d'un texte.
    fn numeros(&self, texte: &str) -> Vec<(Range<usize>, usize)> {
        let terme = normaliser(&self.ancien_terme);
        nombres(texte)
            .filter_map(|nombre| {
                let avant = &texte[..nombre.start];
                let mots = avant.trim_end();
                if mots.len() == avant.len() || avant[mots.len()..].contains('\n') {
                    return None;
                }
                let debut = mots
                    .char_indices()
                    .rev()
                    .take_while(|(_, c)| c.is_alphanumeric())
                    .last()?
                    .0;
                let mot = normaliser(&mots[debut..]);
                if mot != terme && mot.strip_suffix('s') != Some(&terme) {
                    return None;
                }
                let i = texte[nombre.clone()]
                    .parse::<usize>()
                    .ok()?
                    .checked_sub(1)?;
                (i < self.etapes.len()).then_some((debut..nombre.end, i))
            })
            .collect()
    }

    /// Les numéros d'étape et les noms d'image, où qu'ils soient écrits.
    fn mentions<'a>(&'a self, texte: &'a str) -> impl Iterator<Item = (Range<usize>, usize)> + 'a {
        let images = nombres(texte).filter_map(|nombre| {
            let i = self.etapes.iter().position(|(image, _)| {
                texte[nombre.start..].starts_with(image.as_str())
                    && !texte[nombre.start + image.len()..]
                        .starts_with(|c: char| c.is_alphanumeric() || c == '_' || c == '-')
            })?;
            let isole = !texte[..nombre.start].ends_with(['/', '\\', '-', '_', '.']);
            isole.then(|| (nombre.start..nombre.start + self.etapes[i].0.len(), i))
        });
        self.numeros(texte).into_iter().chain(images)
    }
}

/// Les lignes de l'application que l'auteur a gardées et dont le numéro change, avec leur
/// nouvelle forme ; puis ce qui reste de son texte à elle.
fn lignes_rejouees<'a>(
    texte: &str,
    genere: &str,
    rejoue: &'a str,
) -> (Vec<(Range<usize>, &'a str)>, String) {
    let mut avant: Vec<&str> = genere.split_inclusive('\n').collect();
    let mut apres: Vec<&str> = rejoue.split_inclusive('\n').collect();
    let mut places = vec![];
    if avant.len() == apres.len() {
        let mut debut = 0;
        for ligne in texte.split_inclusive('\n') {
            let place = debut..debut + ligne.len();
            debut = place.end;
            if let Some(i) = (0..avant.len()).find(|&i| avant[i] == ligne && avant[i] != apres[i]) {
                avant.remove(i);
                places.push((place, apres.remove(i)));
            }
        }
    }
    (places, avant.concat())
}

/// Les suites de chiffres qui ne terminent ni ne commencent un mot.
fn nombres(texte: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut fin = 0;
    std::iter::from_fn(move || {
        loop {
            let debut = fin + texte[fin..].find(|c: char| c.is_ascii_digit())?;
            fin = debut
                + texte[debut..]
                    .find(|c: char| !c.is_ascii_digit())
                    .unwrap_or(texte.len() - debut);
            if !texte[..debut].ends_with(char::is_alphanumeric)
                && !texte[fin..].starts_with(char::is_alphanumeric)
            {
                return Some(debut..fin);
            }
        }
    })
}

/// L'ancre que GitLab et GitHub donnent à « Étape 2 », sans son numéro.
fn ancre_de(terme: &str) -> String {
    let mut ancre: String = terme
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            c if c.is_whitespace() => Some('-'),
            _ => None,
        })
        .collect();
    ancre.push('-');
    ancre
}

/// Les `%C3%A9` d'une adresse. Ce qui n'en est pas reste tel quel.
fn decoder(texte: &str) -> String {
    let octets = texte.as_bytes();
    let mut sortie = Vec::with_capacity(octets.len());
    let mut i = 0;
    while i < octets.len() {
        let code = (octets[i] == b'%')
            .then(|| texte.get(i + 1..i + 3))
            .flatten()
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        sortie.push(code.unwrap_or(octets[i]));
        i += if code.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&sortie).into_owned()
}

fn echappe(texte: &str, place: usize) -> bool {
    texte[..place]
        .bytes()
        .rev()
        .take_while(|c| *c == b'\\')
        .count()
        % 2
        == 1
}

/// Les destinations des liens et des images : en ligne, en définition de référence, ou
/// dans une balise. Une légende ordinaire n'en contient pas, l'application l'échappe.
fn liens(texte: &str) -> Vec<Lien> {
    let mut sortie = Vec::new();
    for (place, _) in texte.match_indices("](") {
        if echappe(texte, place) {
            continue;
        }
        let ouvrant = texte[..place]
            .rmatch_indices('[')
            .map(|(i, _)| i)
            .find(|&i| !echappe(texte, i));
        if let Some(destination) = destination(texte, place + 2) {
            sortie.push(Lien {
                destination,
                libelle: ouvrant.map(|i| i + 1..place),
            });
        }
    }
    let mut debut = 0;
    for ligne in texte.split_inclusive('\n') {
        let definition = ligne.trim_start();
        let retrait = ligne.len() - definition.len();
        if retrait <= 3
            && definition.starts_with('[')
            && let Some(fin) = definition.find("]:")
            && let Some(destination) = destination(texte, debut + retrait + fin + 2)
        {
            sortie.push(Lien {
                destination,
                libelle: None,
            });
        }
        debut += ligne.len();
    }
    for attribut in ["href=", "src="] {
        for (place, _) in texte.match_indices(attribut) {
            let debut = place + attribut.len();
            let Some(guillemet) = texte[debut..].chars().next().filter(|c| "\"'".contains(*c))
            else {
                continue;
            };
            if let Some(n) = texte[debut + 1..].find(guillemet) {
                sortie.push(Lien {
                    destination: debut + 1..debut + 1 + n,
                    libelle: None,
                });
            }
        }
    }
    sortie
}

fn destination(texte: &str, debut: usize) -> Option<Range<usize>> {
    let reste = &texte[debut..];
    let debut = debut + (reste.len() - reste.trim_start_matches([' ', '\t']).len());
    let reste = &texte[debut..];
    let (debut, fin) = if reste.starts_with('<') {
        (debut + 1, debut + reste.find('>')?)
    } else {
        let n = reste
            .find(|c: char| c.is_whitespace() || c == ')')
            .unwrap_or(reste.len());
        (debut, debut + n)
    };
    (fin > debut).then_some(debut..fin)
}
