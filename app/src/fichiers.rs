//! Ouvrir, enregistrer, exporter : ce que l'éditeur lit et écrit sur le disque.
//!
//! Le document se range à côté de son image, sous le même nom en `.json` (ADR 0005). Rien
//! ici n'écrase un fichier que l'éditeur n'a pas ouvert : un `.json` voisin qui annote une
//! autre image est laissé tel quel, et le document prend un autre nom.
//!
//! Une capture de la bibliothèque (ADR 0011) a en plus une image visible, aplatie, que
//! l'enregistrement réécrit — avant le document —, avec le filigrane de l'enregistrement
//! (ADR 0020).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ccraft_coeur::{Document, ImageRvba, OrigineChargee, empreinte_sha256, encoder_png};

use crate::bibliotheque;
use crate::configuration::Tampon;
use crate::langue::tr;
use crate::textes;

/// Une capture ouverte : son document, son image d'origine, et où ils s'enregistrent.
pub struct Ouvert {
    pub document: Document,
    /// Partagée avec le fil de rendu.
    pub origine: Arc<OrigineChargee>,
    /// Les octets du fichier de l'image d'origine.
    pub png: Vec<u8>,
    /// Le fichier du document. `None` pour une image collée, qui n'a encore aucun nom.
    pub chemin: Option<PathBuf>,
    /// Vrai tant que l'image d'origine n'existe pas sur le disque : une image collée.
    pub image_a_ecrire: bool,
    /// L'image aplatie de la bibliothèque, à réécrire à chaque enregistrement. `None` hors
    /// de la bibliothèque.
    pub visible: Option<PathBuf>,
    pub avertissements: Vec<String>,
}

impl Ouvert {
    /// Le nom à montrer : celui de l'image d'origine.
    pub fn nom(&self) -> &str {
        if let Some(nom) = self
            .visible
            .as_deref()
            .and_then(Path::file_name)
            .and_then(|n| n.to_str())
        {
            return nom;
        }
        self.document
            .origine
            .fichier
            .rsplit('/')
            .next()
            .unwrap_or(&self.document.origine.fichier)
    }

    /// Le dossier où proposer d'exporter : celui de l'image visible, pour une capture de
    /// la bibliothèque — pas le dossier caché des originaux.
    pub fn dossier(&self) -> Option<&Path> {
        self.visible
            .as_deref()
            .or(self.chemin.as_deref())
            .and_then(Path::parent)
    }

    /// Le nom proposé pour l'image exportée : `capture-annotee.png` pour `capture.png`.
    pub fn nom_d_export(&self) -> String {
        let nom = self.nom();
        let tronc = nom.strip_suffix(".png").unwrap_or(nom);
        format!("{tronc}-annotee.png")
    }
}

/// Ouvre un fichier : un document `.json`, ou une image PNG.
pub fn ouvrir(chemin: &Path) -> Result<Ouvert, String> {
    let extension = chemin
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    match extension.as_deref() {
        Some("json") => ouvrir_document(chemin),
        // L'image visible d'une capture de la bibliothèque est déjà aplatie : c'est son
        // document qu'on rouvre, pour ne pas annoter par-dessus des annotations figées.
        _ => match bibliotheque::document_de_l_image(chemin) {
            Some(document) => ouvrir_document(&document),
            None => ouvrir_image(chemin),
        },
    }
}

fn lire(chemin: &Path) -> Result<Vec<u8>, String> {
    fs::read(chemin).map_err(|e| textes::deux_points(chemin.display(), e))
}

fn ouvrir_document(chemin: &Path) -> Result<Ouvert, String> {
    let json = fs::read_to_string(chemin).map_err(|e| textes::deux_points(chemin.display(), e))?;
    let document = Document::lire(&json).map_err(|e| textes::deux_points(chemin.display(), e))?;
    let dossier = chemin.parent().unwrap_or(Path::new("."));
    let image = document
        .origine
        .fichier
        .split('/')
        .fold(dossier.to_path_buf(), |c, partie| c.join(partie));
    let png = lire(&image).map_err(|e| (tr().fichiers.image_illisible)(&e))?;
    let origine =
        Arc::new(OrigineChargee::charger(&document.origine, &png).map_err(|e| e.to_string())?);
    Ok(Ouvert {
        avertissements: origine
            .avertissements()
            .iter()
            .map(|a| a.to_string())
            .collect(),
        document,
        origine,
        png,
        chemin: Some(chemin.to_path_buf()),
        image_a_ecrire: false,
        visible: bibliotheque::visible_du_document(chemin),
    })
}

fn ouvrir_image(chemin: &Path) -> Result<Ouvert, String> {
    let png = lire(chemin)?;
    let nom = chemin
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| (tr().fichiers.nom_illisible)(&chemin.display().to_string()))?
        .to_owned();
    let dossier = chemin.parent().unwrap_or(Path::new("."));
    let tronc = Path::new(&nom)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(&nom)
        .to_owned();

    // Le document de cette image existe peut-être déjà : on le rouvre plutôt que de
    // repartir de zéro — et plutôt que de l'écraser à l'enregistrement.
    let voisin = dossier.join(format!("{tronc}.json"));
    if let Ok(json) = fs::read_to_string(&voisin)
        && let Ok(document) = Document::lire(&json)
        && document.origine.fichier == nom
        && document.origine.sha256 == empreinte_sha256(&png)
    {
        return ouvrir_document(&voisin);
    }

    let (document, avertissements) =
        Document::nouveau(&nom, &png).map_err(|e| textes::deux_points(chemin.display(), e))?;
    let origine =
        Arc::new(OrigineChargee::charger(&document.origine, &png).map_err(|e| e.to_string())?);
    Ok(Ouvert {
        document,
        origine,
        png,
        chemin: Some(nom_libre(dossier, &tronc)),
        image_a_ecrire: false,
        visible: None,
        avertissements: avertissements.iter().map(|a| a.to_string()).collect(),
    })
}

/// Le premier nom de document libre à côté de l'image : `tronc.json`, `tronc-2.json`…
fn nom_libre(dossier: &Path, tronc: &str) -> PathBuf {
    (1..)
        .map(|n| match n {
            1 => dossier.join(format!("{tronc}.json")),
            n => dossier.join(format!("{tronc}-{n}.json")),
        })
        .find(|c| !c.exists())
        .expect("un nom libre finit par se trouver")
}

/// Une image venue du presse-papiers. Elle n'a ni nom ni dossier : ils se choisissent au
/// premier enregistrement. `horodatage` nomme l'image en attendant.
pub fn depuis_image(image: &ImageRvba, horodatage: &str) -> Result<Ouvert, String> {
    let png = encoder_png(image).map_err(|e| e.to_string())?;
    let nom = format!("capture-{horodatage}.png");
    let (document, _) = Document::nouveau(&nom, &png).map_err(|e| e.to_string())?;
    let origine =
        Arc::new(OrigineChargee::charger(&document.origine, &png).map_err(|e| e.to_string())?);
    Ok(Ouvert {
        document,
        origine,
        png,
        chemin: None,
        image_a_ecrire: true,
        visible: None,
        avertissements: Vec::new(),
    })
}

/// Fixe où s'enregistre une image collée, d'après le nom choisi pour son image.
pub fn placer(ouvert: &mut Ouvert, document: &mut Document, image: &Path) -> Result<(), String> {
    let nom = image
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| (tr().fichiers.nom_illisible)(&image.display().to_string()))?;
    let nom = if nom.to_ascii_lowercase().ends_with(".png") {
        nom.to_owned()
    } else {
        format!("{nom}.png")
    };
    let dossier = image.parent().unwrap_or(Path::new("."));
    let tronc = nom[..nom.len() - 4].to_owned();
    document.origine.fichier = nom.clone();
    ouvert.document.origine.fichier = nom;
    document.valider().map_err(|e| e.to_string())?;
    ouvert.chemin = Some(dossier.join(format!("{tronc}.json")));
    ouvert.image_a_ecrire = true;
    Ok(())
}

/// Enregistre le document — et l'image d'origine, si elle n'existe pas encore. Rend le
/// chemin du document.
///
/// Pour une capture de la bibliothèque, l'image visible est réécrite **d'abord**, avec le
/// filigrane `tampon` : si son écriture échoue, le document reste tel qu'il était, et
/// l'échec se dit. Dans l'ordre inverse, un masque pourrait être enregistré dans le
/// document et manquer au fichier qu'on partage, sans que rien ne le montre. Le document,
/// lui, ne porte jamais le filigrane.
pub fn enregistrer(
    ouvert: &mut Ouvert,
    document: &Document,
    tampon: &Tampon,
) -> Result<PathBuf, String> {
    let chemin = ouvert
        .chemin
        .clone()
        .ok_or(tr().fichiers.aucun_emplacement)?;

    document.valider().map_err(|e| e.to_string())?;
    if let Some(visible) = &ouvert.visible {
        let image = ouvert
            .origine
            .aplatir_avec(document, tampon.filigrane())
            .map_err(|e| e.to_string())?;
        let png = encoder_png(&image).map_err(|e| e.to_string())?;
        if let Some(dossier) = visible.parent() {
            fs::create_dir_all(dossier).map_err(|e| textes::deux_points(dossier.display(), e))?;
        }
        ecrire(visible, &png)?;
    }
    if ouvert.image_a_ecrire {
        let dossier = chemin.parent().unwrap_or(Path::new("."));
        let image = dossier.join(&document.origine.fichier);
        ecrire(&image, &ouvert.png)?;
        ouvert.image_a_ecrire = false;
    }
    ecrire(&chemin, document.ecrire().as_bytes())?;
    Ok(chemin)
}

/// Exporte l'image aplatie en PNG.
pub fn exporter(chemin: &Path, image: &ImageRvba) -> Result<(), String> {
    let png = encoder_png(image).map_err(|e| e.to_string())?;
    ecrire(chemin, &png)
}

/// Écrit d'un coup : dans un fichier voisin, renommé ensuite. Une écriture interrompue ne
/// laisse pas un document à moitié écrit à la place du bon.
pub(crate) fn ecrire(chemin: &Path, octets: &[u8]) -> Result<(), String> {
    let nom = chemin
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| (tr().fichiers.nom_illisible)(&chemin.display().to_string()))?;
    let provisoire = chemin.with_file_name(format!(".{nom}.{}.provisoire", std::process::id()));
    fs::write(&provisoire, octets)
        .and_then(|()| fs::rename(&provisoire, chemin))
        .map_err(|e| {
            let _ = fs::remove_file(&provisoire);
            textes::deux_points(chemin.display(), e)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::{Annotation, Couleur, Point, Trace};

    /// Un dossier vide, propre à chaque test.
    fn dossier(nom: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("capture-craft-essai-{}-{nom}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn image(teinte: u8) -> ImageRvba {
        ImageRvba::new(8, 6, [teinte, 10, 20, 255].repeat(48)).unwrap()
    }

    fn ligne() -> Annotation {
        Annotation::Ligne {
            de: Point::new(1.0, 1.0),
            vers: Point::new(6.0, 4.0),
            trace: Trace {
                couleur: Couleur::opaque(255, 0, 0),
                epaisseur: 1.0,
            },
        }
    }

    #[test]
    fn une_image_s_ouvre_s_annote_s_enregistre_et_se_rouvre() {
        let d = dossier("aller-retour");
        let png = d.join("capture.png");
        fs::write(&png, encoder_png(&image(1)).unwrap()).unwrap();

        let mut ouvert = ouvrir(&png).unwrap();
        assert_eq!(
            ouvert.chemin.as_deref(),
            Some(d.join("capture.json").as_path())
        );
        assert_eq!(ouvert.nom_d_export(), "capture-annotee.png");
        let mut document = ouvert.document.clone();
        document.annotations.push(ligne());
        assert_eq!(
            enregistrer(&mut ouvert, &document, &Tampon::Aucun).unwrap(),
            d.join("capture.json")
        );

        // Rouvrir l'image rouvre son document, annotations comprises.
        let rouvert = ouvrir(&png).unwrap();
        assert_eq!(rouvert.document, document);
        let rouvert = ouvrir(&d.join("capture.json")).unwrap();
        assert_eq!(rouvert.document, document);
        let restes: Vec<_> = fs::read_dir(&d)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(
            restes.len(),
            2,
            "aucun fichier provisoire ne reste : {restes:?}"
        );
    }

    #[test]
    fn un_document_voisin_d_une_autre_image_n_est_ni_rouvert_ni_ecrase() {
        let d = dossier("voisin");
        let png = d.join("capture.png");
        fs::write(&png, encoder_png(&image(1)).unwrap()).unwrap();
        let mut premier = ouvrir(&png).unwrap();
        let mut document = premier.document.clone();
        document.annotations.push(ligne());
        enregistrer(&mut premier, &document, &Tampon::Aucun).unwrap();
        let json_avant = fs::read_to_string(d.join("capture.json")).unwrap();

        // L'image a changé sous le même nom : son ancien document ne la décrit plus.
        fs::write(&png, encoder_png(&image(2)).unwrap()).unwrap();
        let mut second = ouvrir(&png).unwrap();
        assert!(second.document.annotations.is_empty());
        assert_eq!(
            second.chemin.as_deref(),
            Some(d.join("capture-2.json").as_path())
        );
        let document = second.document.clone();
        enregistrer(&mut second, &document, &Tampon::Aucun).unwrap();
        assert_eq!(
            fs::read_to_string(d.join("capture.json")).unwrap(),
            json_avant
        );
    }

    #[test]
    fn un_document_dont_l_image_a_change_ne_s_ouvre_pas() {
        let d = dossier("image-changee");
        let png = d.join("capture.png");
        fs::write(&png, encoder_png(&image(1)).unwrap()).unwrap();
        let mut ouvert = ouvrir(&png).unwrap();
        let document = ouvert.document.clone();
        enregistrer(&mut ouvert, &document, &Tampon::Aucun).unwrap();
        fs::write(&png, encoder_png(&image(2)).unwrap()).unwrap();
        let erreur = ouvrir(&d.join("capture.json")).err().expect("un refus");
        assert!(
            erreur.contains("n'est pas l'image que ce document annote"),
            "{erreur}"
        );
    }

    #[test]
    fn une_image_collee_s_enregistre_avec_son_document_au_nom_choisi() {
        let d = dossier("collee");
        let mut ouvert = depuis_image(&image(3), "20261118-221500").unwrap();
        assert_eq!(ouvert.nom(), "capture-20261118-221500.png");
        let mut document = ouvert.document.clone();
        assert!(
            enregistrer(&mut ouvert, &document, &Tampon::Aucun).is_err(),
            "sans emplacement"
        );
        placer(&mut ouvert, &mut document, &d.join("erreur 404")).unwrap();
        document.annotations.push(ligne());
        assert_eq!(
            enregistrer(&mut ouvert, &document, &Tampon::Aucun).unwrap(),
            d.join("erreur 404.json")
        );
        let rouvert = ouvrir(&d.join("erreur 404.json")).unwrap();
        assert_eq!(rouvert.document, document);
        assert_eq!(rouvert.document.origine.fichier, "erreur 404.png");
        assert!(!ouvert.image_a_ecrire);
    }

    #[test]
    fn exporter_ecrit_l_image_aplatie() {
        let d = dossier("export");
        let png = d.join("capture.png");
        fs::write(&png, encoder_png(&image(1)).unwrap()).unwrap();
        let ouvert = ouvrir(&png).unwrap();
        let mut document = ouvert.document.clone();
        document.annotations.push(ligne());
        let aplatie = ouvert.origine.aplatir(&document).unwrap();
        exporter(&d.join("sortie.png"), &aplatie).unwrap();
        let relue = ccraft_coeur::decoder_png(&fs::read(d.join("sortie.png")).unwrap()).unwrap();
        assert_eq!(relue.image, aplatie);
        assert_ne!(aplatie, image(1));
    }
}
