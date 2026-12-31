//! Les enregistrements dans la bibliothèque : où ils vont, comment ils se retrouvent, et la
//! vignette qu'on tire de chacun.
//!
//! Un enregistrement est un seul fichier, à côté des captures de son mois ou de son projet. Il n'a
//! ni document ni original : rien ne s'y annote. Son nom suit celui des captures (ADR 0011).

use super::commandes::duree_ecrite;
use super::{Fini, Format, gif, mp4};
use crate::bibliotheque::{Bibliotheque, Corbeille};
use crate::configuration;
use crate::langue::tr;
use crate::textes::deux_points;
use ccraft_coeur::{DOSSIER_DES_ORIGINAUX, Emplacement, Horodatage, ImageRvba, est_un_mois};
use eframe::egui;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

/// Le début du nom d'un fichier en cours, et sa fin.
const EN_COURS: [&str; 2] = ["en-cours-", ".part"];

/// Un enregistrement rangé.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Range {
    pub fichier: PathBuf,
    pub format: Format,
    /// Sans son extension.
    pub nom: String,
    pub mois: String,
    pub projet: Option<String>,
    pub octets: u64,
}

/// Ce qu'un fichier dit de lui : sa première image, sa taille et sa durée.
#[derive(Clone, Debug)]
pub struct Apercu {
    pub image: ImageRvba,
    pub taille: [u32; 2],
    pub duree: Duration,
}

pub fn format_de(fichier: &Path) -> Option<Format> {
    let extension = fichier.extension()?.to_str()?;
    [Format::Gif, Format::Mp4]
        .into_iter()
        .find(|f| extension.eq_ignore_ascii_case(f.extension()))
}

/// Le nom sous lequel un enregistrement s'écrit : à l'écart, sur le même disque que sa place.
pub fn provisoire(bibliotheque: &Bibliotheque) -> Result<PathBuf, String> {
    static SUIVANT: AtomicU32 = AtomicU32::new(0);
    let dossier = bibliotheque.racine().join(DOSSIER_DES_ORIGINAUX);
    let cree = !dossier.exists();
    fs::create_dir_all(&dossier).map_err(|e| deux_points(dossier.display(), e))?;
    if cree {
        let _ = crate::plateforme::cacher(&dossier);
    }
    let [debut, fin] = EN_COURS;
    let n = SUIVANT.fetch_add(1, Ordering::Relaxed);
    Ok(dossier.join(format!("{debut}{}-{n}{fin}", std::process::id())))
}

/// Donne sa place au fichier complet `provisoire`, sous le nom d'une capture de `application`
/// prise à `quand`. Aucun fichier existant n'est remplacé.
pub fn ranger(
    bibliotheque: &Bibliotheque,
    provisoire: &Path,
    quand: Horodatage,
    application: Option<&str>,
    format: Format,
) -> Result<PathBuf, String> {
    let fichier = (1..10_000)
        .map(|rang| {
            let e = Emplacement::nouveau(quand, application, rang);
            let mut place = bibliotheque.racine().to_path_buf();
            place.extend(bibliotheque.projet());
            place.push(e.mois());
            place.push(format!("{}.{}", e.nom(), format.extension()));
            place
        })
        .find(|place| !place.exists())
        .ok_or(tr().bibliotheque.aucun_nom_libre)?;
    let dossier = fichier.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(dossier).map_err(|e| deux_points(dossier.display(), e))?;
    // Un projet peut être un lien vers un autre disque : le fichier s'y copie alors, sous un nom
    // provisoire lui aussi.
    if fs::rename(provisoire, &fichier).is_err() {
        let copie = fichier.with_extension("part");
        let copier = fs::copy(provisoire, &copie).and_then(|_| {
            File::open(&copie)?.sync_all()?;
            fs::rename(&copie, &fichier)
        });
        if let Err(e) = copier {
            let _ = fs::remove_file(&copie);
            return Err(deux_points(fichier.display(), e));
        }
    }
    Ok(fichier)
}

/// Efface ce qu'un arrêt brutal a laissé : un fichier en cours que plus personne n'écrit. Celui
/// d'un enregistrement vivant est verrouillé.
pub fn balayer(bibliotheque: &Bibliotheque) {
    let dossier = bibliotheque.racine().join(DOSSIER_DES_ORIGINAUX);
    let [debut, fin] = EN_COURS;
    for entree in fs::read_dir(dossier).into_iter().flatten().flatten() {
        let nom = entree.file_name();
        let nom = nom.to_string_lossy();
        if nom.starts_with(debut)
            && nom.ends_with(fin)
            && File::open(entree.path()).is_ok_and(|f| f.try_lock().is_ok())
        {
            let _ = fs::remove_file(entree.path());
        }
    }
}

/// Tous les enregistrements, du plus récent au plus ancien. Ce qui ne se lit pas est passé.
pub fn lister(bibliotheque: &Bibliotheque) -> Vec<Range> {
    let racine = bibliotheque.racine();
    let mut tous = Vec::new();
    let lieux = std::iter::once(None).chain(bibliotheque.projets().into_iter().map(Some));
    for projet in lieux {
        let lieu = projet
            .as_ref()
            .map_or(racine.to_path_buf(), |p| racine.join(p));
        for mois in fs::read_dir(lieu).into_iter().flatten().flatten() {
            let nom_du_mois = mois.file_name().to_string_lossy().into_owned();
            if !est_un_mois(&nom_du_mois) {
                continue;
            }
            for entree in fs::read_dir(mois.path()).into_iter().flatten().flatten() {
                let fichier = entree.path();
                let (Some(format), Some(nom), Ok(m)) = (
                    format_de(&fichier),
                    fichier
                        .file_stem()
                        .map(|n| n.to_string_lossy().into_owned()),
                    entree.metadata(),
                ) else {
                    continue;
                };
                if m.is_file() && !nom.starts_with('.') {
                    tous.push(Range {
                        format,
                        nom,
                        mois: nom_du_mois.clone(),
                        projet: projet.clone(),
                        octets: m.len(),
                        fichier,
                    });
                }
            }
        }
    }
    tous.sort_by(|a, b| (&b.mois, &b.nom).cmp(&(&a.mois, &a.nom)));
    tous
}

/// La première image de `fichier`, sa taille et sa durée. Seul le début du fichier et sa table se
/// lisent.
pub fn apercu(fichier: &Path) -> Result<Apercu, String> {
    // N'importe quel fichier peut porter ce nom : ce qui fait paniquer un lecteur est illisible.
    std::panic::catch_unwind(|| match format_de(fichier) {
        Some(Format::Gif) => gif::apercu(fichier),
        Some(Format::Mp4) => mp4::apercu(fichier),
        None => Err(tr().enregistrement.illisible.into()),
    })
    .unwrap_or_else(|_| Err(tr().enregistrement.illisible.into()))
    .map_err(|e| deux_points(fichier.display(), e))
}

/// Un enregistrement de la bibliothèque, relu du disque.
pub fn relire(fichier: &Path) -> Result<Fini, String> {
    let lu = apercu(fichier)?;
    Ok(Fini {
        fichier: fichier.to_path_buf(),
        format: format_de(fichier).unwrap_or_default(),
        duree: lu.duree,
        octets: fs::metadata(fichier).map_or(0, |m| m.len()),
        taille: lu.taille,
        affiche: lu.image,
        a_dire: None,
    })
}

/// `GIF · 800 × 600 · 0:05 · 1,2 Mo`.
pub fn legende(fini: &Fini) -> String {
    let s = &tr().selection;
    let nom = match fini.format {
        Format::Gif => s.gif,
        Format::Mp4 => s.video,
    };
    let [l, h] = fini.taille;
    let duree = duree_ecrite(fini.duree);
    let poids = (tr().enregistrement.poids)(fini.octets);
    format!("{nom} · {l} × {h} · {duree} · {poids}")
}

/// Un enregistrement peut-il sortir de la bibliothèque par nous ? Un profil qui exige de
/// contrôler ce qu'on partage ne sait pas contrôler un film (ADR 0086).
pub fn verifier(configuration: &configuration::Partage) -> Result<(), String> {
    if configuration.profils().controle_requis() {
        return Err(tr().enregistrement.sans_controle.into());
    }
    Ok(())
}

/// Copie le fichier : il se colle dans un message, un dossier, une page.
pub fn copier(
    ctx: &egui::Context,
    fichier: &Path,
    configuration: &configuration::Partage,
) -> Result<String, String> {
    verifier(configuration)?;
    let absolu = fs::canonicalize(fichier).map_err(|e| deux_points(fichier.display(), e))?;
    crate::plateforme::copier_le_fichier(ctx, &absolu)?;
    Ok(tr().enregistrement.fichier_copie.into())
}

/// Met un enregistrement à la corbeille.
pub fn jeter(range: &Range, corbeille: &dyn Corbeille) -> Result<(), String> {
    corbeille.jeter(&range.fichier)
}

/// Des enregistrements pour les essais des autres modules.
#[cfg(test)]
pub mod essai {
    use super::super::images::{Ordre, Trame};
    use super::*;
    use std::io::BufWriter;

    /// Un fichier du format demandé : deux tiers de seconde de rouge, puis du bleu, une seconde
    /// et demie en tout.
    pub fn ecrire(fichier: &Path, format: Format) {
        let unie = |p: [u8; 4]| Trame::nouvelle([40, 20], Ordre::Rvb, p.repeat(800)).unwrap();
        let (rouge, bleu) = (unie([200, 30, 40, 255]), unie([20, 40, 220, 255]));
        let sortie = BufWriter::new(File::create(fichier).unwrap());
        match format {
            Format::Gif => {
                let mut e = gif::Ecrivain::nouveau(sortie, [40, 20]).unwrap();
                assert!(e.ajouter(rouge, 0).unwrap());
                assert!(e.ajouter(bleu, 700).unwrap());
                e.finir(1500).unwrap();
            }
            Format::Mp4 => {
                let mut e = mp4::Ecrivain::nouveau(sortie, [40, 20], 30, false).unwrap();
                e.image(&rouge, 0, true).unwrap();
                e.image(&bleu, 700, false).unwrap();
                e.finir(1500).unwrap();
            }
        }
    }

    /// Le même, rangé dans `bibliotheque`, pris à 14 h `minute`.
    pub fn range(b: &Bibliotheque, minute: u8, application: &str, format: Format) -> PathBuf {
        let provisoire = provisoire(b).unwrap();
        ecrire(&provisoire, format);
        let quand = Horodatage::new(2026, 12, 31, 14, minute, 0).unwrap();
        ranger(b, &provisoire, quand, Some(application), format).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::essai::ecrire;
    use super::*;

    fn banc(nom: &str) -> Bibliotheque {
        let racine = std::env::temp_dir().join(format!("cc-rayon-{nom}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&racine);
        Bibliotheque::a(racine)
    }

    fn quand() -> Horodatage {
        Horodatage::new(2026, 12, 31, 14, 2, 11).unwrap()
    }

    #[test]
    fn un_enregistrement_se_range_se_retrouve_et_montre_sa_premiere_image() {
        for format in [Format::Gif, Format::Mp4] {
            let b = banc(format.extension());
            fs::create_dir_all(b.racine().join("Client A")).unwrap();
            let mut attendus = Vec::new();
            for lieu in [b.clone(), b.dans_le_projet(Some("Client A"))] {
                // Deux dans la même seconde : le second prend un autre nom.
                for suite in ["", " 2"] {
                    let provisoire = provisoire(&lieu).unwrap();
                    ecrire(&provisoire, format);
                    let range = ranger(&lieu, &provisoire, quand(), Some("Safari"), format);
                    let nom = format!("2026-12-31 14.02.11 Safari{suite}");
                    assert!(!provisoire.exists());
                    attendus.push((lieu.projet().map(str::to_owned), nom, range.unwrap()));
                }
            }
            let mut lus: Vec<_> = lister(&b)
                .into_iter()
                .inspect(|r| assert_eq!((r.format, r.mois.as_str()), (format, "2026-12")))
                .map(|r| (r.projet, r.nom, r.fichier))
                .collect();
            lus.sort();
            assert_eq!(lus, attendus);
            let a = apercu(&attendus[0].2).unwrap();
            assert_eq!((a.taille, a.duree.as_millis()), ([40, 20], 1500));
            let proche = |a: u8, b: u8| a.abs_diff(b) <= 4;
            let p = a.image.pixel(20, 10);
            assert!(
                proche(p[0], 200) && proche(p[1], 30) && proche(p[2], 40),
                "{format:?} {p:?}"
            );
            // La bibliothèque des captures n'y voit rien à elle.
            assert_eq!(b.inventaire().captures.len(), 0);
            assert_eq!(b.inventaire().orphelines.len(), 0);
            fs::remove_dir_all(b.racine()).unwrap();
        }
    }

    #[test]
    fn un_reste_s_efface_et_un_enregistrement_vivant_non() {
        let b = banc("restes");
        let (reste, vivant) = (provisoire(&b).unwrap(), provisoire(&b).unwrap());
        fs::write(&reste, "x").unwrap();
        let tenu = File::create(&vivant).unwrap();
        tenu.try_lock().unwrap();
        let autre = b.racine().join(DOSSIER_DES_ORIGINAUX).join("autre.part");
        fs::write(&autre, "x").unwrap();
        balayer(&b);
        assert!(!reste.exists() && vivant.exists() && autre.exists());
        drop(tenu);
        fs::remove_dir_all(b.racine()).unwrap();
    }

    #[test]
    fn un_fichier_abime_se_dit_sans_rien_casser() {
        let b = banc("abime");
        fs::create_dir_all(b.racine()).unwrap();
        for nom in ["a.gif", "a.mp4"] {
            let fichier = b.racine().join(nom);
            for contenu in [
                &b""[..],
                b"GIF89a",
                b"\0\0\0\x18ftypisom\0\0\0\0",
                &[0xff; 300],
            ] {
                fs::write(&fichier, contenu).unwrap();
                assert!(apercu(&fichier).is_err(), "{nom} {contenu:?}");
            }
        }
        fs::remove_dir_all(b.racine()).unwrap();
    }
}
