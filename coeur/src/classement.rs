//! Catalogue privé. Aucune lecture du disque, aucun texte de résultat.
//! Les requêtes s'exécutent sur des champs séparés, sans fabriquer d'extrait.
use crate::{Annotation, Document, ImageRvba, Provenance, empreinte_sha256};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Infos {
    pub titre: String,
    pub note: String,
    pub favori: bool,
    pub etiquettes: BTreeSet<String>,
    pub manuel: bool,
    pub ignorer: bool,
}
impl Infos {
    pub fn porte(&self, nom: &str) -> bool {
        self.etiquettes
            .iter()
            .any(|e| normaliser(e) == normaliser(nom.trim()))
    }
    pub fn ajouter(&mut self, nom: &str) {
        let s = nom.trim();
        if !s.is_empty() && !self.porte(s) {
            self.etiquettes.insert(s.into());
        }
    }
    pub fn retirer(&mut self, nom: &str) {
        let n = normaliser(nom.trim());
        self.etiquettes.retain(|e| normaliser(e) != n);
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lecture {
    #[default]
    Indisponible,
    Attente,
    Perimee,
    Echec,
    Lue(String),
}
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Releve {
    pub provenance: Option<Provenance>,
    pub origine: Option<String>,
    pub version: String,
    pub masques: String,
    pub dimensions: Option<(u32, u32)>,
    pub types: Vec<String>,
    pub annotations: String,
    pub texte: Lecture,
    pub aspect: Option<Aspect>,
    pub erreur: bool,
    pub identite: String,
}
impl Releve {
    pub fn indexer(&mut self, nom: &str, projet: &str, mois: &str) {
        let p = self.provenance.as_ref();
        self.identite = normaliser(
            &[
                nom,
                projet,
                mois,
                mois_en_lettres(mois),
                p.and_then(|p| p.application.as_deref()).unwrap_or(""),
                p.and_then(|p| p.fenetre.as_deref()).unwrap_or(""),
            ]
            .join("\n"),
        );
    }
    pub fn document(d: &Document) -> Self {
        let z = d.zone_gardee();
        let mut r = Self {
            provenance: d.provenance.clone(),
            origine: Some(d.origine.sha256.clone()),
            version: crate::guide::identite(d),
            dimensions: Some((z.largeur, z.hauteur)),
            texte: Lecture::Attente,
            ..Self::default()
        };
        let mut masques = vec![];
        for a in &d.annotations {
            r.types.push(a.nom().into());
            if a.est_un_masque() {
                masques.push(a);
            }
            if let Annotation::Texte {
                position, texte, ..
            } = a
                && crate::illustration::dans(z, *position)
                && !crate::illustration::masques(d).any(|m| crate::illustration::dans(m, *position))
            {
                r.annotations.push_str(&normaliser(texte));
                r.annotations.push('\n');
            }
        }
        r.masques = empreinte_sha256(
            &serde_json::to_vec(&(z, masques, &d.illustration)).unwrap_or_default(),
        );
        r
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Criteres {
    pub texte: String,
    pub du: String,
    pub au: String,
    pub application: String,
    pub fenetre: String,
    pub projet: Option<String>,
    pub largeur: Option<u32>,
    pub hauteur: Option<u32>,
    pub favoris: bool,
    pub etiquettes: Vec<String>,
    pub couleur: String,
    pub annotee: Option<bool>,
    pub annotation: String,
    pub a_revoir: bool,
    pub champs: Champs,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Champs {
    pub identite: bool,
    pub ocr: bool,
    pub annotations: bool,
    pub notes: bool,
}
impl Default for Champs {
    fn default() -> Self {
        Self {
            identite: true,
            ocr: true,
            annotations: true,
            notes: false,
        }
    }
}
pub struct Recherche {
    pub criteres: Criteres,
    mots: Vec<String>,
}
impl Criteres {
    pub fn preparer(&self) -> Recherche {
        let mut c = self.clone();
        for v in [
            &mut c.application,
            &mut c.fenetre,
            &mut c.annotation,
            &mut c.couleur,
        ] {
            *v = normaliser(v.trim());
        }
        Recherche {
            criteres: c,
            mots: normaliser(&self.texte)
                .split_whitespace()
                .map(str::to_string)
                .collect(),
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resultat {
    pub retenu: bool,
    pub incomplet: bool,
}
impl Recherche {
    pub fn examiner(
        &self,
        nom: &str,
        projet: &str,
        mois: &str,
        r: &Releve,
        infos: &Infos,
        revoir: bool,
    ) -> Resultat {
        let c = &self.criteres;
        let p = r.provenance.as_ref();
        let date = p
            .and_then(|p| p.date.get(..10))
            .or_else(|| nom.get(..10))
            .unwrap_or("");
        let app = p
            .and_then(|p| p.application.as_deref())
            .or_else(|| nom.get(20..))
            .unwrap_or("");
        let titre = p.and_then(|p| p.fenetre.as_deref()).unwrap_or("");
        let dimensions = r.dimensions.unwrap_or_default();
        let mut resultat = Resultat {
            retenu: false,
            incomplet: r.erreur,
        };
        if c.favoris && !infos.favori
            || c.a_revoir && !revoir
            || c.projet.as_deref().is_some_and(|s| projet != s)
            || !c.du.is_empty() && date < c.du.as_str()
            || !c.au.is_empty() && date > c.au.as_str()
            || !c.application.is_empty() && !normaliser(app).contains(&c.application)
            || !c.fenetre.is_empty() && !normaliser(titre).contains(&c.fenetre)
            || c.annotee.is_some_and(|a| a == r.types.is_empty())
            || !c.annotation.is_empty() && !r.types.contains(&c.annotation)
            || !c.etiquettes.iter().all(|e| infos.porte(e))
        {
            return resultat;
        }
        if (c.largeur.is_some() || c.hauteur.is_some()) && r.dimensions.is_none() {
            resultat.incomplet = true;
        }
        if c.largeur.is_some_and(|l| l != dimensions.0)
            || c.hauteur.is_some_and(|h| h != dimensions.1)
        {
            return resultat;
        }
        if !c.couleur.is_empty() {
            let Some(a) = &r.aspect else {
                resultat.incomplet = true;
                return resultat;
            };
            if !a
                .couleur
                .eq_ignore_ascii_case(c.couleur.trim_start_matches('#'))
            {
                return resultat;
            }
        }
        if self.mots.is_empty() {
            resultat.retenu = true;
            return resultat;
        }
        let mut nom_complet = std::borrow::Cow::Borrowed("");
        if c.champs.identite {
            nom_complet = if r.identite.is_empty() {
                std::borrow::Cow::Owned(normaliser(
                    &[nom, projet, mois, mois_en_lettres(mois), app, titre].join("\n"),
                ))
            } else {
                std::borrow::Cow::Borrowed(&r.identite)
            };
            for e in infos
                .etiquettes
                .iter()
                .chain([&infos.titre])
                .filter(|e| !e.is_empty())
            {
                nom_complet.to_mut().push('\n');
                nom_complet.to_mut().push_str(&normaliser(e));
            }
        }
        let notes = if c.champs.notes {
            normaliser(&infos.note)
        } else {
            String::new()
        };
        let lu = match &r.texte {
            Lecture::Lue(s) if c.champs.ocr => s.as_str(),
            _ => "",
        };
        resultat.retenu = self.mots.iter().all(|m| {
            nom_complet.contains(m)
                || notes.contains(m)
                || lu.contains(m)
                || c.champs.annotations && r.annotations.contains(m)
        });
        resultat.incomplet |=
            !resultat.retenu && c.champs.ocr && !matches!(r.texte, Lecture::Lue(_));
        resultat
    }
}
fn mois_en_lettres(mois: &str) -> &'static str {
    match mois.get(5..) {
        Some("01") => "janvier january",
        Some("02") => "fevrier february",
        Some("03") => "mars march",
        Some("04") => "avril april",
        Some("05") => "mai may",
        Some("06") => "juin june",
        Some("07") => "juillet july",
        Some("08") => "aout august",
        Some("09") => "septembre september",
        Some("10") => "octobre october",
        Some("11") => "novembre november",
        Some("12") => "decembre december",
        _ => "",
    }
}
pub fn normaliser(texte: &str) -> String {
    let mut sortie = String::with_capacity(texte.len());
    for c in texte.chars().flat_map(char::to_lowercase) {
        match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => sortie.push('a'),
            'ç' | 'ć' | 'č' => sortie.push('c'),
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => sortie.push('e'),
            'ì' | 'í' | 'î' | 'ï' | 'ī' | 'į' => sortie.push('i'),
            'ñ' | 'ń' | 'ň' => sortie.push('n'),
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => sortie.push('o'),
            'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => sortie.push('u'),
            'ý' | 'ÿ' => sortie.push('y'),
            'œ' => sortie.push_str("oe"),
            'æ' => sortie.push_str("ae"),
            'ß' => sortie.push_str("ss"),
            c if (0x300..=0x36f).contains(&(c as u32)) => (),
            c => sortie.push(c),
        }
    }
    sortie
}

/// Seule une image aplatie protégée entre ici. Les résumés servent à
/// présélectionner des candidats. L'égalité est toujours vérifiée séparément.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Aspect {
    pub couleur: String,
    pub largeur: u32,
    pub hauteur: u32,
    pub pixels: String,
    pub png: String,
    pub miniature: Vec<u8>,
    pub lignes: u16,
}
impl Aspect {
    pub fn nouveau(i: &ImageRvba, png: &[u8]) -> Self {
        let (l, h) = (i.largeur(), i.hauteur());
        let mut couleurs = [0u32; 4096];
        let mut lignes = 0;
        let mut grille = [[0u64; 4]; 64];
        let pas = (u64::from(l) * u64::from(h) / 65536).max(1) as usize;
        let mut prec = None;
        for (n, p) in i
            .octets()
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .step_by(pas)
        {
            let x = (n % l as usize) * 8 / l as usize;
            let y = (n / l as usize) * 8 / h as usize;
            let cellule = &mut grille[y * 8 + x];
            let mut k = 0;
            for c in 0..3 {
                let v = 255 - (255 - u64::from(p[c])) * u64::from(p[3]) / 255;
                cellule[c] += v;
                k = k * 16 + (v >> 4) as usize;
            }
            cellule[3] += 1;
            couleurs[k] += 1;
            if prec.is_some_and(|v| v != k) {
                lignes = u16::saturating_add(lignes, 1)
            }
            prec = Some(k);
        }
        let k = couleurs
            .iter()
            .enumerate()
            .max_by_key(|(_, n)| *n)
            .unwrap()
            .0;
        let couleur = format!(
            "{:02x}{:02x}{:02x}",
            (k >> 8) * 17,
            ((k >> 4) & 15) * 17,
            (k & 15) * 17
        );
        let miniature = grille
            .into_iter()
            .flat_map(|g| [0, 1, 2].map(|n| (g[n] / g[3].max(1)) as u8))
            .collect();
        Self {
            couleur,
            largeur: l,
            hauteur: h,
            pixels: empreinte_sha256(i.octets()),
            png: empreinte_sha256(png),
            miniature,
            lignes,
        }
    }
    pub fn distance(&self, b: &Self) -> u32 {
        if self.miniature.len() != 192 || b.miniature.len() != 192 {
            return u32::MAX;
        }
        let a = u64::from(self.largeur) * u64::from(b.hauteur);
        let z = u64::from(self.hauteur) * u64::from(b.largeur);
        let ecart = (a.abs_diff(z).saturating_mul(1000) / a.max(z).max(1)) as u32;
        ecart
            + self
                .miniature
                .iter()
                .zip(&b.miniature)
                .map(|(x, y)| u32::from(x.abs_diff(*y)))
                .sum::<u32>()
                * 1000
                / (192 * 255)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Proximite {
    Octets,
    Pixels,
    Similaire,
    Rafale,
}
pub fn comparer(a: (&[u8], &ImageRvba), b: (&[u8], &ImageRvba)) -> Proximite {
    if a.1.largeur() == b.1.largeur()
        && a.1.hauteur() == b.1.hauteur()
        && a.1.octets() == b.1.octets()
    {
        if !a.0.is_empty() && a.0 == b.0 {
            Proximite::Octets
        } else {
            Proximite::Pixels
        }
    } else {
        Proximite::Similaire
    }
}
/// Les catégories sont un vocabulaire fermé. Aucun mot de la fenêtre,
/// de l'OCR ou du chemin n'est réinjecté dans une suggestion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Indice {
    Terminal,
    Formulaire,
    Annotee,
    Paysage,
    Portrait,
}
pub fn indice(r: &Releve) -> Option<Indice> {
    let app = r
        .provenance
        .as_ref()
        .and_then(|p| p.application.as_deref())
        .unwrap_or_default();
    if matches!(
        normaliser(app).as_str(),
        "terminal"
            | "console"
            | "iterm2"
            | "konsole"
            | "windows terminal"
            | "powershell"
            | "alacritty"
            | "xterm"
            | "wezterm"
    ) {
        return Some(Indice::Terminal);
    }
    if r.types.iter().any(|t| t != "masque") {
        return Some(Indice::Annotee);
    }
    r.aspect.as_ref().map(|a| {
        if a.lignes > 400 && matches!(a.couleur.as_str(), "ffffff" | "eeeeee") {
            Indice::Formulaire
        } else if a.largeur >= a.hauteur {
            Indice::Paysage
        } else {
            Indice::Portrait
        }
    })
}
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Modification {
    pub favori: Option<bool>,
    pub ajouter: Vec<String>,
    pub retirer: Vec<String>,
    pub note: Option<String>,
    pub titre: Option<String>,
    pub ignorer: Option<bool>,
    pub projet: Option<String>,
}
impl Modification {
    pub fn appliquer(&self, i: &mut Infos, manuel: bool) {
        if let Some(v) = self.favori {
            i.favori = v
        }
        if let Some(v) = &self.note {
            i.note.clone_from(v)
        }
        if let Some(v) = &self.titre {
            i.titre.clone_from(v)
        }
        if let Some(v) = self.ignorer {
            i.ignorer = v
        }
        for e in &self.retirer {
            i.retirer(e);
        }
        for e in &self.ajouter {
            i.ajouter(e);
        }
        i.manuel |= manuel;
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regle {
    pub nom: String,
    pub test: Criteres,
    pub faire: Modification,
    pub active: bool,
}
pub fn simulation<'a>(
    regles: &'a [Regle],
    nom: &str,
    projet: &str,
    mois: &str,
    r: &Releve,
    i: &Infos,
) -> Result<Option<&'a Modification>, Vec<usize>> {
    if i.manuel {
        return Ok(None);
    }
    let mut conflits = vec![];
    let mut retenue = None;
    let mut differente = false;
    for (n, g) in regles.iter().enumerate() {
        if !g.active
            || !g
                .test
                .preparer()
                .examiner(nom, projet, mois, r, i, false)
                .retenu
        {
            continue;
        }
        conflits.push(n + 1);
        differente |= retenue.is_some_and(|m| m != &g.faire);
        retenue = Some(&g.faire);
    }
    if differente {
        Err(conflits)
    } else {
        Ok(retenue)
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Version {
    pub id: String,
    pub parent: Option<String>,
    pub date: u64,
    pub origine: Option<String>,
    pub masques: String,
    pub types: Vec<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lien {
    Guide,
    Studio,
    Export,
    Ticket,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Usage {
    pub document: std::path::PathBuf,
    pub lieu: String,
    pub genre: Lien,
    pub version: String,
    pub approuve: Option<String>,
}
impl Usage {
    pub fn revoir(&self, actuelle: &str) -> bool {
        self.version != actuelle && self.approuve.as_deref() != Some(actuelle)
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Suivi {
    pub id: String,
    pub infos: Infos,
    pub versions: Vec<Version>,
    pub usages: Vec<Usage>,
    pub avant: Option<Infos>,
}
impl Suivi {
    pub fn relever(&mut self, r: &Releve, date: u64) {
        if r.erreur
            || r.version.is_empty()
            || self.versions.last().is_some_and(|v| v.id == r.version)
        {
            return;
        }
        self.versions.push(Version {
            id: r.version.clone(),
            parent: self.versions.last().map(|v| v.id.clone()),
            date,
            origine: r.origine.clone(),
            masques: r.masques.clone(),
            types: r.types.clone(),
        });
    }
    pub fn revoir(&self, r: &Releve) -> bool {
        self.usages.iter().any(|u| u.revoir(&r.version))
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Registre {
    pub fiches: BTreeMap<String, Suivi>,
    pub collections: BTreeMap<String, Criteres>,
    pub recentes: Vec<Criteres>,
    pub historique: bool,
    pub regles: Vec<Regle>,
    pub piles: Vec<Vec<String>>,
    pub exclusions: BTreeSet<[String; 2]>,
    pub deplacements: BTreeMap<String, String>,
}
pub fn paire(a: &str, b: &str) -> [String; 2] {
    let mut p = [a.to_owned(), b.to_owned()];
    p.sort();
    p
}
impl Registre {
    pub fn identite(&self, cle: &str) -> String {
        self.fiches
            .get(cle)
            .map(|s| s.id.clone())
            .unwrap_or_else(|| {
                let mut id = empreinte_sha256(cle.as_bytes())[..24].to_owned();
                // Réutiliser un nom libéré ne rattache pas le nouveau fichier à l'ancien.
                if self.deplacements.contains_key(cle) {
                    let mut n = 1;
                    while self.fiches.values().any(|s| s.id == id) {
                        id = empreinte_sha256(format!("{cle}#{n}").as_bytes())[..24].to_owned();
                        n += 1;
                    }
                }
                id
            })
    }
    pub fn suivi(&mut self, cle: &str) -> &mut Suivi {
        let id = self.identite(cle);
        self.fiches.entry(cle.to_owned()).or_insert_with(|| Suivi {
            id,
            ..Default::default()
        })
    }
    pub fn separer(&mut self, id: &str) {
        for p in &mut self.piles {
            p.retain(|i| i != id);
        }
        self.piles.retain(|p| p.len() > 1);
    }
    pub fn empiler(&mut self, ids: &[String]) {
        let mut vus = BTreeSet::new();
        let membres: Vec<_> = ids
            .iter()
            .filter(|i| vus.insert(i.as_str()))
            .cloned()
            .collect();
        if membres.len() < 2 {
            return;
        }
        for id in &membres {
            self.separer(id);
        }
        self.piles.push(membres);
    }
    pub fn retenir(&mut self, c: &Criteres) {
        if self.historique && *c != Criteres::default() {
            self.recentes.retain(|v| v != c);
            self.recentes.insert(0, c.clone());
            self.recentes.truncate(12);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn releve() -> Releve {
        let mut r = Releve {
            provenance: Some(Provenance {
                date: "2026-03-06T15:02:11+01:00".into(),
                application: Some("Terminal".into()),
                fenetre: Some("Ne jamais recopier".into()),
            }),
            texte: Lecture::Lue("commande secret".into()),
            types: vec!["texte".into()],
            annotations: "echoue".into(),
            dimensions: Some((1500, 1000)),
            ..Default::default()
        };
        r.indexer("Prise", "Support", "2026-03");
        r
    }
    #[test]
    fn criteres_accents_limites_et_champs_prives() {
        let r = releve();
        let mut i = Infos {
            note: "mot très privé".into(),
            ..Default::default()
        };
        i.ajouter("ÉTÉ");
        i.ajouter("e\u{301}te");
        assert_eq!(i.etiquettes.len(), 1);
        let mut c = Criteres {
            texte: "MARS commande échoué".into(),
            du: "2026-03-06".into(),
            au: "2026-03-06".into(),
            application: "ter".into(),
            fenetre: "JAMAIS".into(),
            projet: Some("Support".into()),
            largeur: Some(1500),
            etiquettes: vec!["Été".into()],
            annotation: "texte".into(),
            ..Default::default()
        };
        let test = |c: &Criteres| {
            c.preparer()
                .examiner("Prise", "Support", "2026-03", &r, &i, false)
        };
        assert!(test(&c).retenu);
        c.au = "2026-03-05".into();
        assert!(!test(&c).retenu);
        c.au.clear();
        c.texte = "secret".into();
        assert!(test(&c).retenu);
        c.champs.ocr = false;
        assert!(!test(&c).retenu);
        c.texte = "prive".into();
        assert!(!test(&c).retenu);
        c.champs.notes = true;
        assert!(test(&c).retenu);
        c.texte.clear();
        c.couleur = "ffffff".into();
        assert!(test(&c).incomplet);
        assert_eq!(indice(&r), Some(Indice::Terminal));
    }
    #[test]
    fn regles_concurrentes_et_correction() {
        let r = releve();
        let mut i = Infos::default();
        let g = Regle {
            nom: "A".into(),
            test: Criteres {
                application: "Terminal".into(),
                ..Default::default()
            },
            faire: Modification {
                ajouter: vec!["Incident".into()],
                ..Default::default()
            },
            active: true,
        };
        let mut autre = g.clone();
        autre.faire.favori = Some(false);
        let liste = [g.clone(), autre];
        assert_eq!(
            simulation(&liste, "", "Support", "", &r, &i),
            Err(vec![1, 2])
        );
        g.faire.appliquer(&mut i, true);
        assert!(i.porte("incident"));
        assert_eq!(simulation(&liste, "", "Support", "", &r, &i), Ok(None));
        let mut reg = Registre::default();
        reg.retenir(&g.test);
        assert!(reg.recentes.is_empty());
        reg.historique = true;
        reg.retenir(&g.test);
        reg.retenir(&g.test);
        assert_eq!(reg.recentes.len(), 1);
    }
    #[test]
    fn piles_independantes_des_identites_et_des_liens() {
        let mut r = Registre::default();
        let a = r.suivi("a").id.clone();
        let b = r.suivi("b").id.clone();
        r.empiler(&[b.clone(), a.clone(), b.clone()]);
        assert_eq!(r.piles[0].len(), 2);
        r.exclusions.insert(paire(&a, &b));
        r.separer(&a);
        assert!(r.piles.is_empty());
        let mut s = r.fiches.remove("a").unwrap();
        s.usages.push(Usage {
            document: "guide.json".into(),
            lieu: "3".into(),
            genre: Lien::Guide,
            version: "avant".into(),
            approuve: None,
        });
        let mut v = releve();
        v.version = "avant".into();
        s.relever(&v, 1);
        assert!(!s.revoir(&v));
        v.version = "apres".into();
        s.relever(&v, 2);
        assert!(s.revoir(&v));
        assert_eq!(s.versions[1].parent.as_deref(), Some("avant"));
        s.usages[0].approuve = Some(v.version.clone());
        assert!(!s.revoir(&v));
        assert_eq!(&s.usages[0].version, "avant");
        r.fiches.insert("c".into(), s);
        r.deplacements.insert("a".into(), "c".into());
        assert_eq!(r.identite("c"), a);
        assert_ne!(r.identite("a"), a);
        let r: Registre = serde_json::from_slice(&serde_json::to_vec(&r).unwrap()).unwrap();
        assert!(r.exclusions.contains(&paire(&b, &a)));
    }
    #[test]
    fn deux_densites_un_pixel_et_deux_encodages() {
        let image = |n: u32| {
            ImageRvba::new(n, n, [230, 30, 30, 255].repeat(n as usize * n as usize)).unwrap()
        };
        let a = image(32);
        let b = image(64);
        let v = Aspect::nouveau(&a, b"png-a");
        assert_eq!(v.distance(&Aspect::nouveau(&b, b"png-b")), 0);
        assert_eq!(comparer((b"1", &a), (b"1", &a)), Proximite::Octets);
        assert_eq!(comparer((b"1", &a), (b"2", &a)), Proximite::Pixels);
        assert_eq!(comparer((b"1", &a), (b"2", &b)), Proximite::Similaire);
        let mut pixels = a.octets().to_owned();
        pixels[0] = 0;
        let c = ImageRvba::new(32, 32, pixels).unwrap();
        assert_eq!(comparer((b"1", &a), (b"3", &c)), Proximite::Similaire);
        assert_eq!(comparer((b"1", &a), (b"1", &c)), Proximite::Similaire);
    }
}
