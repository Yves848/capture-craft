//! La garde des sorties : aucune image ne sort sans dire où le profil la contrôle (ADR 0069).
//!
//! Une sortie ajoutée sans contrôle ne casse rien : elle copie, écrit ou épingle, et le profil
//! qui bloque paraît tenir. C'est arrivé à trois gestes d'une carte et au détourage d'un
//! tampon. Cet essai relit les sources, relève chaque fonction qui pose une image au
//! presse-papiers, la glisse, l'épingle ou écrit un fichier, et exige l'une de ces réponses :
//!
//! - la fonction contrôle elle-même ce qu'elle sort ;
//! - [`DECLAREES`] nomme la fonction qui l'a contrôlé avant elle — et qui contrôle encore ;
//! - [`DECLAREES`] dit pourquoi rien n'est à contrôler.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Ce par quoi une image quitte la mémoire de l'application.
const PUITS: &[&str] = &[
    "plateforme::copier_image(",
    "plateforme::copier_image_en_memoire(",
    "glisser_depuis(",
    "fichiers::ecrire(",
    "fichiers::enregistrer(",
    "fichiers::exporter(",
    "disque::ecrire(",
    "fs::write(",
    "fs::copy(",
    "File::create(",
    "File::create_new(",
    "create_new(true)",
    "poser_l_epingle(",
    "atelier::poser(",
    "Epingle::new(",
    "Epingle::de_la_sortie(",
    "Epingle::a_sa_place(",
    ".ranger(&",
    ".ranger_encadree(",
    ".ranger_le_document(",
    "ranger_la_zone(",
];

/// Ce qui contrôle une sortie, ou la refuse.
const CONTROLES: &[&str] = &[
    "verifier_sortie(",
    ".verifier(configuration)",
    "verifier_le_glisser(",
    "_controlee(",
    "::controlee(",
    "controler_la_sortie(",
    "controle_requis(",
    "refuser_un_tampon(",
];

enum Raison {
    /// Contrôlée avant, par cette fonction de ce fichier.
    Par(&'static str, &'static str),
    /// Rien à contrôler, et pourquoi.
    Libre(&'static str),
}
use Raison::{Libre, Par};

/// Les sorties qui ne se contrôlent pas elles-mêmes.
const DECLAREES: &[(&str, &str, Raison)] = &[
    ("appli.rs", "copier_l_image", Par("appli.rs", "copier")),
    ("appli.rs", "copier_le_rendu", Par("appli.rs", "copier")),
    ("appli.rs", "ecrire_l_export", Par("appli.rs", "exporter")),
    (
        "appli.rs",
        "ecrire_le_document",
        Libre(
            "le travail en cours s'enregistre, avec ses annotations : une correction se perdrait. Confidentiel le refuse dans enregistrer_puis",
        ),
    ),
    (
        "bibliotheque.rs",
        "copier",
        Par("bibliotheque.rs", "copier_controlee"),
    ),
    (
        "bibliotheque.rs",
        "ranger_encadree",
        Par("chaine.rs", "ranger"),
    ),
    ("chaine.rs", "ranger_la_zone", Par("chaine.rs", "ranger")),
    (
        "copie.rs",
        "ecrire",
        Par("bibliotheque.rs", "copier_controlee"),
    ),
    (
        "diffusion/mod.rs",
        "favori",
        Libre("des noms de dossiers, sans image"),
    ),
    (
        "epingle.rs",
        "a_sa_place",
        Par("appli/sur_l_ecran.rs", "finir"),
    ),
    (
        "enregistrement/rayon.rs",
        "ranger",
        Libre(
            "l'enregistrement achevé prend sa place dans la bibliothèque. Confidentiel refuse d'enregistrer, et rien n'en sort sans rayon::verifier",
        ),
    ),
    (
        "enregistrement/session.rs",
        "enregistrer",
        Libre("le fichier provisoire de la bibliothèque, que rayon::ranger range"),
    ),
    ("epingle.rs", "de_la_sortie", Par("epingle.rs", "controlee")),
    (
        "epingle/atelier.rs",
        "nouvelle",
        Par("recette/bureau.rs", "epingler"),
    ),
    (
        "extraction/mod.rs",
        "fichiers",
        Libre("un modèle d'extraction, sans image"),
    ),
    (
        "extraction/mod.rs",
        "terminer",
        Par("extraction/mod.rs", "suivre"),
    ),
    (
        "gestionnaire/enregistrements.rs",
        "agir",
        Par("enregistrement/rayon.rs", "verifier"),
    ),
    (
        "instant/demo/mod.rs",
        "ecrire",
        Par("instant/demo/rendu.rs", "produire"),
    ),
    (
        "instant/sorties.rs",
        "copier",
        Par("instant/sorties.rs", "rendre"),
    ),
    (
        "instant/sorties.rs",
        "executer",
        Par("instant/sorties.rs", "rendre"),
    ),
    (
        "maquette/fichiers.rs",
        "enregistrer",
        Par("maquette/fichiers.rs", "exporter"),
    ),
    (
        "mesures/regles.rs",
        "ecrire",
        Par("mesures/regles.rs", "traiter"),
    ),
    (
        "mode_operatoire.rs",
        "ecrire_guide",
        Par("bibliotheque.rs", "png_a_exporter"),
    ),
    (
        "mode_operatoire/versions.rs",
        "ecrire",
        Par("mode_operatoire/versions.rs", "sauver"),
    ),
    (
        "montage/disque.rs",
        "copier",
        Par("montage/disque.rs", "preparer"),
    ),
    (
        "montage/disque.rs",
        "creer",
        Par("montage/disque.rs", "preparer"),
    ),
    ("pile.rs", "dessiner", Par("pile.rs", "pour_le_glisser")),
    ("pile.rs", "ecrire_l_image", Par("pile.rs", "a_enregistrer")),
    (
        "selection/multizone/fichiers.rs",
        "ecrire",
        Par("chaine.rs", "capturer"),
    ),
    (
        "selection/multizone/panneau.rs",
        "exporter",
        Par("chaine.rs", "capturer"),
    ),
    (
        "studio/fichiers.rs",
        "enregistrer",
        Libre(
            "le projet et les fichiers ajoutés par l'utilisateur ; les captures n'y sont que citées",
        ),
    ),
    (
        "studio/modeles.rs",
        "fiche",
        Libre(
            "un modèle vidé de ses images, textes et chemins par modele(). Confidentiel n'en écrit aucun",
        ),
    ),
    (
        "synthese/fichiers.rs",
        "copier",
        Par("synthese/fichiers.rs", "image"),
    ),
    (
        "tampons.rs",
        "ranger",
        Par("appli.rs", "suivre_les_tampons"),
    ),
    (
        "volante.rs",
        "ranger",
        Par("volante.rs", "ranger_controlee"),
    ),
];

struct Fonction {
    nom: String,
    ligne: usize,
    corps: String,
}

/// Le nom de la fonction que `ligne` ouvre.
fn ouvre(ligne: &str) -> Option<&str> {
    let mut reste = ligne.trim_start();
    if let Some(suite) = reste.strip_prefix("pub(") {
        reste = suite.split_once(") ")?.1;
    }
    for mot in ["pub ", "const ", "async ", "unsafe "] {
        reste = reste.strip_prefix(mot).unwrap_or(reste);
    }
    let nom = reste.strip_prefix("fn ")?;
    Some(&nom[..nom.find(['(', '<'])?])
}

/// Les fonctions d'une source mise en forme par rustfmt — l'accolade qui ferme est à la marge
/// de celle qui ouvre —, sans les essais ni les commentaires. Une ligne n'appartient qu'à la
/// fonction la plus proche.
fn fonctions(source: &str) -> Vec<Fonction> {
    let marge = |l: &str| l.len() - l.trim_start().len();
    let lignes: Vec<&str> = source.lines().collect();
    let mut faites = Vec::new();
    let mut ouvertes: Vec<(usize, Fonction)> = Vec::new();
    let mut i = 0;
    while i < lignes.len() {
        let l = lignes[i];
        if l.trim() == "#[cfg(test)]" || l.trim().starts_with("#[cfg(all(test") {
            let m = marge(l);
            i += 1;
            while i < lignes.len() {
                let fin = marge(lignes[i]) == m
                    && (lignes[i].trim_start().starts_with('}') || lignes[i].ends_with(';'));
                i += 1;
                if fin {
                    break;
                }
            }
            continue;
        }
        if let Some(nom) = ouvre(l) {
            if !l.ends_with(';') {
                let nom = nom.to_owned();
                let (ligne, corps) = (i + 1, String::new());
                ouvertes.push((marge(l), Fonction { nom, ligne, corps }));
            }
        } else if let Some((m, f)) = ouvertes.last_mut() {
            if !l.trim_start().starts_with("//") {
                f.corps.push_str(l);
                f.corps.push('\n');
            }
            if marge(l) == *m && l.trim_start().starts_with('}') {
                faites.extend(ouvertes.pop().map(|(_, f)| f));
            }
        }
        i += 1;
    }
    faites
}

fn lire(dossier: &Path, racine: &Path, toutes: &mut BTreeMap<String, Vec<Fonction>>) {
    for entree in std::fs::read_dir(dossier).unwrap() {
        let chemin: PathBuf = entree.unwrap().path();
        let nom = chemin.file_name().unwrap().to_string_lossy().into_owned();
        if chemin.is_dir() {
            if nom != "tests" {
                lire(&chemin, racine, toutes);
            }
        } else if nom.ends_with(".rs") && !["tests.rs", "essais.rs", "garde.rs"].contains(&&*nom) {
            let relatif: Vec<_> = (chemin.strip_prefix(racine).unwrap().iter())
                .map(|p| p.to_string_lossy())
                .collect();
            let source = std::fs::read_to_string(&chemin).unwrap();
            toutes.insert(relatif.join("/"), fonctions(&source));
        }
    }
}

fn contient(f: &Fonction, motifs: &[&str]) -> bool {
    motifs.iter().any(|m| f.corps.contains(m))
}

#[test]
fn toute_sortie_dit_ou_le_profil_la_controle() {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut sources = BTreeMap::new();
    lire(&racine, &racine, &mut sources);
    assert!(sources.len() > 50, "les sources se trouvent");
    let controle = |fichier: &str, nom: &str| {
        sources
            .get(fichier)
            .is_some_and(|f| f.iter().any(|f| f.nom == nom && contient(f, CONTROLES)))
    };
    let (mut fautes, mut relevees) = (Vec::new(), 0);
    for (fichier, fonctions) in &sources {
        for f in fonctions.iter().filter(|f| contient(f, PUITS)) {
            relevees += 1;
            if contient(f, CONTROLES) {
                continue;
            }
            let declaree = DECLAREES
                .iter()
                .find(|(chemin, nom, _)| chemin == fichier && *nom == f.nom);
            let faute = match declaree {
                None => "ne contrôle rien, et n'est pas déclarée".to_owned(),
                Some((_, _, Par(ou, qui))) if !controle(ou, qui) => {
                    format!("compte sur {ou} [{qui}], qui ne contrôle plus rien")
                }
                Some(_) => continue,
            };
            fautes.push(format!("{fichier}:{} [{}] {faute}", f.ligne, f.nom));
        }
    }
    assert!(relevees > 30, "les sorties se relèvent : {relevees}");
    assert!(
        fautes.is_empty(),
        "{} sortie(s) sans contrôle du partage. Contrôler avec partage::verifier_sortie, ou \
         dire dans DECLAREES (app/src/appli/partage/garde.rs) qui l'a fait ou pourquoi rien \
         n'est à contrôler :\n{}",
        fautes.len(),
        fautes.join("\n")
    );
    for (_, _, raison) in DECLAREES {
        assert!(!matches!(raison, Libre(r) if r.is_empty()));
    }
}

/// La garde voit une sortie nue, reconnaît celle qui se contrôle, et ne prend ni un essai, ni
/// un commentaire, ni une fonction voisine pour l'une ou l'autre.
#[test]
fn le_releve_distingue_une_sortie_nue_d_une_sortie_controlee() {
    let source = "\
impl Carte {
    pub(crate) fn nue(&self) {
        // partage::verifier_sortie(c, None, &i)
        crate::fichiers::ecrire(&chemin, png)
    }

    fn controlee(&self) {
        partage::verifier_sortie(c, None, &i)?;
        crate::fichiers::ecrire(&chemin, png)
    }
}

#[cfg(test)]
mod tests {
    fn essai() {
        crate::fichiers::ecrire(&chemin, png)
    }
}

fn apres() {
    plateforme::copier_image(ctx, &i)
}
";
    let vues: Vec<_> = fonctions(source)
        .iter()
        .map(|f| (f.nom.clone(), contient(f, PUITS), contient(f, CONTROLES)))
        .collect();
    let attendu = [
        ("nue", true, false),
        ("controlee", true, true),
        ("apres", true, false),
    ];
    assert_eq!(vues, attendu.map(|(n, p, c)| (n.to_owned(), p, c)));
}
