//! Les modèles d'un projet sur le disque, à côté du registre de la bibliothèque (ADR 0082) :
//! `.classement/modeles/<projet>/[<catégorie>/]<nom>.json`, au format `capture-craft/studio`.
//!
//! Le nom et la catégorie sont ceux du fichier et de son dossier : renommer ou classer ne
//! touche pas au contenu, et un fichier que cette version ne lit pas garde un nom à l'écran.
//!
//! Les pannes gardées ici :
//!
//! - **l'écrasement** : deux modèles d'un projet ne portent jamais le même nom, casse et
//!   catégorie mises à part. Une production ne retient que ce nom et la révision ;
//! - **la modification perdue** : une écriture compare le fichier à ce que la fenêtre en
//!   avait lu, sous un verrou commun à toutes les instances ;
//! - **la fuite** : tout ce qui entre et tout ce qui se lit passe par [`Composition::modele`],
//!   qui retire captures, textes, adresses, chemins et historique ;
//! - **la sortie du dossier** : les noms sont des identifiants que Windows ne réserve pas, et
//!   un lien symbolique n'est pas suivi.
use super::*;
use crate::{
    bibliotheque::{Signature, signature},
    catalogue,
};
use ccraft_coeur::empreinte_sha256;
use std::{fs, io};

const DOSSIER: &str = "modeles";
/// Dans `.classement`, et pas dans `modeles` : rien n'y prend la place d'un projet.
const VERROU: &str = "modeles.ecriture";
/// Ce que [`Projet::lire`] accepte au plus : inutile de lire davantage.
const POIDS: u64 = 32 * 1024 * 1024;

/// Pourquoi un modèle ne s'est pas rangé, ou ne se lit pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refus {
    /// Le profil Confidentiel n'écrit rien.
    Prive,
    Bibliotheque,
    Projet,
    Nom,
    Pris,
    Change,
    Occupe,
    Disque,
}
impl From<io::Error> for Refus {
    fn from(_: io::Error) -> Self {
        Self::Disque
    }
}
/// Un modèle tel que la fenêtre l'a lu.
#[derive(Clone)]
pub(super) struct Modele {
    pub chemin: PathBuf,
    pub nom: String,
    pub categorie: Option<String>,
    /// Celle des octets lus : une autre fenêtre qui réécrit le fichier la change.
    pub empreinte: String,
    /// `None` quand cette version ne lit pas le fichier. Il se montre, et rien ne l'écrit.
    pub composition: Option<Composition>,
}
impl Modele {
    fn lire(chemin: PathBuf, categorie: Option<String>) -> Self {
        let nom = chemin.file_stem().unwrap_or_default();
        let nom = nom.to_string_lossy().into_owned();
        let octets = fs::symlink_metadata(&chemin)
            .ok()
            .filter(|m| m.is_file() && m.len() <= POIDS)
            .and_then(|_| fs::read(&chemin).ok());
        let composition = octets.as_deref().and_then(|o| {
            let p = Projet::lire(std::str::from_utf8(o).ok()?)?;
            // Un fichier posé là à la main peut être une composition entière.
            let mut c = p.actuel.modele().actuel;
            c.modele = nom.clone();
            c.valide().then_some(c)
        });
        Self {
            chemin,
            nom,
            categorie,
            empreinte: octets.as_deref().map(empreinte_sha256).unwrap_or_default(),
            composition,
        }
    }
    pub fn revision(&self) -> u32 {
        self.composition.as_ref().map_or(0, |c| c.revision_modele)
    }
    /// Ce que ce modèle deviendrait avec la mise en page de `c`, à la même révision.
    fn repris(&self, c: &Composition) -> Composition {
        let mut neuf = c.modele().actuel;
        neuf.modele = self.nom.clone();
        neuf.revision_modele = self.revision();
        neuf
    }
    /// La mise en page de `c` s'écarte-t-elle de ce modèle ?
    pub fn differe(&self, c: &Composition) -> bool {
        self.composition.as_ref() != Some(&self.repris(c))
    }
}
/// Le dossier `nom` de `parent`, comme il s'écrit déjà. macOS et Windows ignorent la casse, et
/// une bibliothèque passe d'un système à l'autre : `Acme` et `acme` sont partout le même.
fn trouver(parent: &Path, nom: &str) -> io::Result<Option<PathBuf>> {
    let entrees = match fs::read_dir(parent) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        entrees => entrees?,
    };
    let mut trouves = vec![];
    for e in entrees {
        let e = e?;
        let n = e.file_name();
        if n.to_str().is_some_and(|n| n.eq_ignore_ascii_case(nom)) {
            trouves.push((n != nom, e));
        }
    }
    trouves.sort_by_key(|(autre, _)| *autre);
    match trouves.first() {
        // Un lien mènerait l'écriture hors de la bibliothèque.
        Some((_, e)) if !e.file_type()?.is_dir() => Err(io::ErrorKind::InvalidData.into()),
        trouve => Ok(trouve.map(|(_, e)| e.path())),
    }
}
/// Le même, créé s'il manque, lisible de son seul propriétaire.
fn creer(parent: &Path, nom: &str) -> io::Result<PathBuf> {
    if let Some(d) = trouver(parent, nom)? {
        return Ok(d);
    }
    let mut b = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        b.mode(0o700);
    }
    let d = parent.join(nom);
    b.create(&d)?;
    Ok(d)
}
/// Les modèles d'un dossier, chacun avec sa catégorie : un étage de sous-dossiers, pas plus.
fn fichiers(dossier: &Path) -> io::Result<Vec<(PathBuf, Option<String>)>> {
    let mut trouves = vec![];
    let mut a_lire = vec![(dossier.to_owned(), None)];
    while let Some((d, categorie)) = a_lire.pop() {
        for e in fs::read_dir(d)? {
            let e = e?;
            let chemin = e.path();
            let nom = e.file_name().to_string_lossy().into_owned();
            // `._annonce.json` : macOS en sème sur un volume réseau.
            if nom.starts_with('.') {
                continue;
            }
            if e.file_type()?.is_dir() {
                if categorie.is_none() {
                    a_lire.push((chemin, Some(nom)));
                }
            } else if chemin
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("json"))
            {
                trouves.push((chemin, categorie.clone()));
            }
        }
    }
    trouves.sort_by_cached_key(|(chemin, categorie)| {
        let minuscules = |s: &str| s.to_lowercase();
        let nom = chemin.file_stem().unwrap_or_default().to_string_lossy();
        (
            categorie.as_deref().map(minuscules),
            minuscules(&nom),
            chemin.clone(),
        )
    });
    Ok(trouves)
}
fn noms(nom: &str, categorie: &str) -> Result<(), Refus> {
    let admis = nom_rangeable(nom) && (categorie.is_empty() || nom_rangeable(categorie));
    admis.then_some(()).ok_or(Refus::Nom)
}
/// Le nom est-il libre dans tout le projet ? `sauf` est le modèle qu'on renomme.
fn libre(dossier: &Path, nom: &str, sauf: Option<&Path>) -> Result<(), Refus> {
    let pris = fichiers(dossier)?.into_iter().any(|(f, _)| {
        let n = f.file_stem().and_then(|n| n.to_str());
        n.is_some_and(|n| n.eq_ignore_ascii_case(nom)) && Some(f.as_path()) != sauf
    });
    if pris { Err(Refus::Pris) } else { Ok(()) }
}
fn place(dossier: &Path, nom: &str, categorie: &str) -> Result<PathBuf, Refus> {
    let dossier = if categorie.is_empty() {
        dossier.to_owned()
    } else {
        creer(dossier, categorie)?
    };
    Ok(dossier.join(format!("{nom}.json")))
}
fn deposer(chemin: &Path, c: &Composition, nom: &str, revision: u32) -> Result<(), Refus> {
    let mut p = c.modele();
    p.actuel.modele = nom.to_owned();
    p.actuel.revision_modele = revision;
    let texte = serde_json::to_string_pretty(&p).map_err(|_| Refus::Disque)?;
    if Projet::lire(&texte).is_none() {
        return Err(Refus::Disque);
    }
    Ok(catalogue::deposer(chemin, texte.as_bytes())?)
}
/// Ce qu'une fenêtre a lu, si le disque le porte encore.
fn inchange(m: &Modele) -> Result<Composition, Refus> {
    let relu = Modele::lire(m.chemin.clone(), m.categorie.clone());
    match relu.composition {
        Some(c) if relu.empreinte == m.empreinte => Ok(c),
        _ => Err(Refus::Change),
    }
}

/// Les modèles d'un projet du Studio, dans la bibliothèque `racine`.
pub(super) struct Rayon {
    pub racine: PathBuf,
    pub projet: String,
}
impl Rayon {
    /// Le dossier du projet, s'il existe. Lire ne crée rien.
    fn dossier(&self) -> Result<Option<PathBuf>, Refus> {
        if !nom_rangeable(&self.projet) {
            return Err(Refus::Projet);
        }
        // Un partage réseau débranché n'est pas un projet sans modèle.
        if !self.racine.is_dir() {
            return Err(Refus::Bibliotheque);
        }
        let Some(modeles) = trouver(&catalogue::dossier(&self.racine)?, DOSSIER)? else {
            return Ok(None);
        };
        Ok(trouver(&modeles, &self.projet)?)
    }
    fn fichiers(&self) -> Result<Vec<(PathBuf, Option<String>)>, Refus> {
        let dossier = self.dossier()?;
        Ok(dossier.map_or_else(|| Ok(vec![]), |d| fichiers(&d))?)
    }
    /// Ce qui change quand un modèle est écrit, renommé ou retiré, ici ou ailleurs.
    pub fn marques(&self) -> Result<Vec<(PathBuf, Option<Signature>)>, Refus> {
        let fichiers = self.fichiers()?.into_iter();
        Ok(fichiers.map(|(f, _)| (f.clone(), signature(&f))).collect())
    }
    pub fn lire(&self) -> Result<Vec<Modele>, Refus> {
        let fichiers = self.fichiers()?.into_iter();
        Ok(fichiers.map(|(f, c)| Modele::lire(f, c)).collect())
    }
    /// Un seul écrit à la fois, toutes instances comprises.
    fn ecrire<T>(&self, geste: impl FnOnce(&Path) -> Result<T, Refus>) -> Result<T, Refus> {
        self.dossier()?;
        let prive = catalogue::preparer(&self.racine)?;
        let _verrou = catalogue::verrou(&prive, VERROU).map_err(|e| match e.kind() {
            io::ErrorKind::AlreadyExists => Refus::Occupe,
            _ => Refus::Disque,
        })?;
        geste(&creer(&creer(&prive, DOSSIER)?, &self.projet)?)
    }
    /// Range `c`, vidée de son contenu, sous un nom que le projet n'emploie pas encore.
    pub fn ranger(&self, c: &Composition, nom: &str, categorie: &str) -> Result<(), Refus> {
        noms(nom, categorie)?;
        self.ecrire(|d| {
            libre(d, nom, None)?;
            deposer(&place(d, nom, categorie)?, c, nom, 1)
        })
    }
    /// Écrit une nouvelle révision de `m`, que la fenêtre a ouvert pour le modifier. Rien ne
    /// s'écrit si la mise en page est restée la même.
    pub fn reviser(&self, m: &Modele, c: &Composition) -> Result<Modele, Refus> {
        self.ecrire(|_| {
            inchange(m)?;
            if m.differe(c) {
                deposer(&m.chemin, c, &m.nom, m.revision().saturating_add(1))?;
            }
            Ok(Modele::lire(m.chemin.clone(), m.categorie.clone()))
        })
    }
    /// Une copie à part, sous le premier nom libre : `annonce-2`. Elle repart à la révision 1.
    pub fn dupliquer(&self, m: &Modele) -> Result<(), Refus> {
        self.ecrire(|d| {
            let c = inchange(m)?;
            let nom = (2u32..)
                .map(|n| {
                    let suffixe = format!("-{n}");
                    let mut nom = m.nom.clone();
                    nom.truncate(56 - suffixe.len());
                    nom + &suffixe
                })
                .find(|n| libre(d, n, None) != Err(Refus::Pris))
                .ok_or(Refus::Pris)?;
            deposer(
                &place(d, &nom, m.categorie.as_deref().unwrap_or_default())?,
                &c,
                &nom,
                1,
            )
        })
    }
    /// Change le nom ou la catégorie : le fichier se déplace, son contenu reste.
    pub fn classer(&self, m: &Modele, nom: &str, categorie: &str) -> Result<Modele, Refus> {
        noms(nom, categorie)?;
        self.ecrire(|d| {
            inchange(m)?;
            libre(d, nom, Some(&m.chemin))?;
            let arrivee = place(d, nom, categorie)?;
            if arrivee != m.chemin {
                crate::disque::renommer(&m.chemin, &arrivee)?;
                // Une catégorie vide ne se voit pas : son dossier ne reste pas non plus.
                if let Some(ancien) = m.chemin.parent().filter(|p| *p != d) {
                    let _ = fs::remove_dir(ancien);
                }
            }
            let categorie = (!categorie.is_empty()).then(|| categorie.to_owned());
            Ok(Modele::lire(arrivee, categorie))
        })
    }
}
