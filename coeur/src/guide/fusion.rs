//! Fusion à trois voies. N'associe pas une étape sur sa position : le
//! numéro de l'image vient de la version de base et suit l'identifiant.
//! Une structure retouchée au-delà de ce que l'on reconnaît impose un choix.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fusion {
    pub fichier: PathBuf,
    pub empreinte: String,
    pub proposition: String,
    pub blocs: Vec<Bloc>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bloc {
    pub etape: Option<String>,
    pub base: String,
    pub manuel: String,
    pub propose: String,
    pub texte: String,
    pub resolu: bool,
    pub conflit: bool,
}

fn changement<'a>(base: &str, texte: &'a str) -> (usize, usize, &'a str) {
    let debut: usize = base
        .chars()
        .zip(texte.chars())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    let fin: usize = base[debut..]
        .chars()
        .rev()
        .zip(texte[debut..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    (debut, base.len() - fin, &texte[debut..texte.len() - fin])
}

/// Deux changements disjoints, même sur une ligne, sont compatibles.
/// Une intersection, dont deux ajouts au même endroit, exige une décision.
pub fn rapprocher(base: &str, manuel: &str, propose: &str) -> Option<String> {
    if manuel == base || manuel == propose {
        return Some(propose.into());
    }
    if propose == base {
        return Some(manuel.into());
    }
    let mut a = changement(base, manuel);
    let mut b = changement(base, propose);
    if b.0 < a.0 {
        std::mem::swap(&mut a, &mut b);
    }
    if a.0 == b.0 || a.1 > b.0 {
        return None;
    }
    let mut texte = base.to_string();
    texte.replace_range(b.0..b.1, b.2);
    texte.replace_range(a.0..a.1, a.2);
    Some(texte)
}

impl Bloc {
    fn nouveau(id: Option<String>, base: &str, manuel: &str, propose: &str, ambigu: bool) -> Self {
        let fusion = (!ambigu)
            .then(|| rapprocher(base, manuel, propose))
            .flatten();
        let conflit = fusion.is_none();
        Self {
            etape: id,
            base: base.into(),
            manuel: manuel.into(),
            propose: propose.into(),
            texte: fusion.unwrap_or_else(|| propose.into()),
            resolu: !conflit && (manuel == base || manuel == propose),
            conflit,
        }
    }
}

fn decouper<'a>(guide: &Guide, texte: &'a str) -> Option<Vec<&'a str>> {
    let plan = guide.plan_brut();
    let mut debuts = Vec::new();
    for (i, image) in plan.images.iter().enumerate() {
        let titre = format!("## {} {}\n", guide.terme, i + 1);
        let illustration = format!("![{} {}]({image})", guide.terme, i + 1);
        let mut candidats = texte
            .match_indices(&titre)
            .filter(|(pos, _)| *pos == 0 || texte.as_bytes()[pos - 1] == b'\n');
        let (debut, _) = candidats.next()?;
        if candidats.next().is_some()
            || debuts.last().is_some_and(|p| *p >= debut)
            || texte.matches(&illustration).count() != 1
        {
            return None;
        }
        debuts.push(debut);
    }
    // Une étape manuelle ou un bloc de code contenant un titre peut rendre
    // le rapprochement ambigu. Dans ce cas, présenter tout le texte.
    if texte.lines().filter(|l| l.starts_with("## ")).count() != debuts.len() {
        return None;
    }
    debuts.push(texte.len());
    let mut parties = vec![&texte[..debuts[0]]];
    for (i, limites) in debuts.windows(2).enumerate() {
        let bloc = &texte[limites[0]..limites[1]];
        if !bloc.contains(&format!("![{} {}]({})", guide.terme, i + 1, plan.images[i])) {
            return None;
        }
        parties.push(bloc);
    }
    Some(parties)
}

impl Fusion {
    pub fn nouvelle(fichier: PathBuf, contenu: &str, base: &Guide, suite: &Guide) -> Self {
        let a = base.plan();
        let b = suite.plan_brut();
        let manuel = contenu.replace("\r\n", "\n");
        let mut fusion = Self {
            fichier,
            empreinte: empreinte_sha256(contenu.as_bytes()),
            proposition: empreinte_sha256(b.texte.as_bytes()),
            blocs: vec![],
        };
        let assembler = || -> Option<Vec<Bloc>> {
            let avant = decouper(base, &a.texte)?;
            let auteur = decouper(base, &manuel)?;
            let apres = decouper(suite, &b.texte)?;
            let mut blocs = vec![Bloc::nouveau(None, avant[0], auteur[0], apres[0], false)];
            for (i, e) in base.etapes.iter().enumerate() {
                if avant[i + 1] != auteur[i + 1] && !suite.etapes.iter().any(|a| e.id == a.id) {
                    return None;
                }
            }
            for (rang, e) in suite.etapes.iter().enumerate() {
                let id = Some(e.id.clone());
                let nouveau = apres[rang + 1];
                let Some(i) = base.etapes.iter().position(|a| a.id == e.id) else {
                    blocs.push(Bloc::nouveau(id, "", "", nouveau, false));
                    continue;
                };
                let renumeroter = |texte: &str| {
                    let entete = format!("## {} {}\n", base.terme, i + 1);
                    let lien = format!("![{} {}]({})", base.terme, i + 1, a.images[i]);
                    let sortie = texte
                        .replacen(&entete, &format!("## {} {}\n", suite.terme, rang + 1), 1)
                        .replacen(
                            &lien,
                            &format!("![{} {}]({})", suite.terme, rang + 1, b.images[rang]),
                            1,
                        );
                    let fin = if rang + 1 == suite.etapes.len() {
                        "\n"
                    } else {
                        "\n\n"
                    };
                    format!("{}{fin}", sortie.trim_end_matches('\n'))
                };
                let ancien = renumeroter(avant[i + 1]);
                let edite = renumeroter(auteur[i + 1]);
                blocs.push(Bloc::nouveau(id, &ancien, &edite, nouveau, false));
            }
            Some(blocs)
        };
        fusion.blocs = assembler()
            .unwrap_or_else(|| vec![Bloc::nouveau(None, &a.texte, &manuel, &b.texte, true)]);
        fusion
    }
    pub fn texte(&self) -> String {
        self.blocs.iter().map(|b| b.texte.as_str()).collect()
    }
    pub fn prete(&self, proposition: &ModeOperatoire) -> bool {
        !self.blocs.is_empty()
            && self.blocs.iter().all(|b| b.resolu)
            && empreinte_sha256(proposition.texte.as_bytes()) == self.proposition
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deux_retouches_independantes_et_un_conflit() {
        let base = "Choisir Exporter pour obtenir le CSV.";
        let auteur = "Choisir Exporter pour obtenir le CSV.\n\n[Options](#options)";
        let proposition = "Choisir Télécharger pour obtenir le CSV.";
        assert_eq!(
            rapprocher(base, auteur, proposition).unwrap(),
            "Choisir Télécharger pour obtenir le CSV.\n\n[Options](#options)"
        );
        assert!(rapprocher(base, "Choisir Copier pour obtenir le CSV.", proposition).is_none());
        assert!(rapprocher("é", "à", "ê").is_none());
    }
}
