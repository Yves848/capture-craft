//! La bibliothèque sur disque — ADR 0011 : l'écriture des fichiers que le cœur nomme.
//!
//! `Images/Capture-Craft/`, un dossier par mois ; l'image aplatie à la vue, l'image
//! d'origine et son document à l'écart, dans `.originaux/`. La variable d'environnement
//! `CAPTURE_CRAFT_BIBLIOTHEQUE` en déplace la racine — pour les essais.
//!
//! La panne silencieuse gardée ici : **ce qui sort de l'outil est aplati**. La vignette, le
//! presse-papiers et le glisser-déposer ne prennent que ce que rend [`sortie`] : l'image du
//! document rendue par le cœur, et le fichier visible qui la porte — réécrit s'il ne lui
//! correspond plus. Un masque posé dans l'éditeur ne peut pas manquer à ce qui part.

use std::fs;
use std::path::{Path, PathBuf};

use ccraft_coeur::{
    Document, Emplacement, Horodatage, ImageRvba, Provenance, aplatir, encoder_png,
};

use crate::fichiers::ecrire;
use crate::plateforme;

/// La variable qui déplace la racine de la bibliothèque.
pub const VARIABLE: &str = "CAPTURE_CRAFT_BIBLIOTHEQUE";

pub struct Bibliotheque {
    racine: PathBuf,
}

/// Une capture rangée : son image visible et son document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entree {
    pub visible: PathBuf,
    pub document: PathBuf,
}

/// Ce qui sort d'une capture : l'image aplatie, et le fichier visible qui la porte.
pub struct Sortie {
    pub image: ImageRvba,
    pub fichier: PathBuf,
}

fn sous(racine: &Path, parties: &[String]) -> PathBuf {
    parties.iter().fold(racine.to_path_buf(), |c, p| c.join(p))
}

impl Bibliotheque {
    /// La bibliothèque de l'utilisateur : `Images/Capture-Craft`, ou ce que dit la variable.
    pub fn du_systeme() -> Result<Bibliotheque, String> {
        if let Some(racine) = std::env::var_os(VARIABLE).filter(|v| !v.is_empty()) {
            return Ok(Bibliotheque::a(PathBuf::from(racine)));
        }
        let images = dirs::picture_dir()
            .ok_or("le système ne dit pas où est le dossier Images de l'utilisateur")?;
        Ok(Bibliotheque::a(images.join("Capture-Craft")))
    }

    pub fn a(racine: PathBuf) -> Bibliotheque {
        Bibliotheque { racine }
    }

    pub fn racine(&self) -> &Path {
        &self.racine
    }

    /// Range une capture prise à `quand` : l'image d'origine et son document à l'écart,
    /// puis l'image aplatie à la vue — dans cet ordre, pour qu'une image visible ait
    /// toujours son document. Le nom ne remplace jamais un fichier existant.
    pub fn ranger(
        &self,
        image: &ImageRvba,
        quand: Horodatage,
        provenance: Provenance,
    ) -> Result<Entree, String> {
        let png = encoder_png(image).map_err(|e| e.to_string())?;
        let application = provenance.application.clone();
        let emplacement = (1..10_000)
            .map(|rang| Emplacement::nouveau(quand, application.as_deref(), rang))
            .find(|e| {
                ![
                    sous(&self.racine, &e.image_visible()),
                    sous(&self.racine, &e.document()),
                    sous(&self.racine, &e.image_originale()),
                ]
                .iter()
                .any(|c| c.exists())
            })
            .ok_or("dix mille captures sous le même nom : aucun nom libre")?;

        let originale = sous(&self.racine, &emplacement.image_originale());
        let document_ = sous(&self.racine, &emplacement.document());
        let visible = sous(&self.racine, &emplacement.image_visible());
        let originaux = self.racine.join(ccraft_coeur::DOSSIER_DES_ORIGINAUX);
        let cree = !originaux.exists();
        for dossier in [originale.parent(), visible.parent()].into_iter().flatten() {
            fs::create_dir_all(dossier).map_err(|e| format!("{} : {e}", dossier.display()))?;
        }
        if cree {
            // Le point ne cache rien sous Windows. Un échec n'empêche pas de ranger : le
            // dossier reste seulement visible dans l'Explorateur.
            let _ = plateforme::cacher(&originaux);
        }

        let (mut document, _) =
            Document::nouveau(&emplacement.fichier_d_origine(), &png).map_err(|e| e.to_string())?;
        document.provenance = Some(provenance);
        document.valider().map_err(|e| e.to_string())?;
        ecrire(&originale, &png)?;
        ecrire(&document_, document.ecrire().as_bytes())?;
        let aplatie = aplatir(&document, &png).map_err(|e| e.to_string())?.image;
        ecrire(&visible, &encoder_png(&aplatie).map_err(|e| e.to_string())?)?;
        Ok(Entree {
            visible,
            document: document_,
        })
    }
}

/// Ce qui sort d'une capture rangée : le document rendu sur son image d'origine. Le
/// fichier visible est réécrit s'il ne porte pas exactement cette image — après une
/// modification du document hors de l'éditeur, par exemple.
pub fn sortie(entree: &Entree) -> Result<Sortie, String> {
    let json = fs::read_to_string(&entree.document)
        .map_err(|e| format!("{} : {e}", entree.document.display()))?;
    let document = Document::lire(&json).map_err(|e| e.to_string())?;
    let dossier = entree.document.parent().unwrap_or(Path::new("."));
    let originale = document
        .origine
        .fichier
        .split('/')
        .fold(dossier.to_path_buf(), |c, p| c.join(p));
    let png = fs::read(&originale).map_err(|e| format!("{} : {e}", originale.display()))?;
    let image = aplatir(&document, &png).map_err(|e| e.to_string())?.image;
    let attendu = encoder_png(&image).map_err(|e| e.to_string())?;
    if fs::read(&entree.visible).ok().as_deref() != Some(attendu.as_slice()) {
        ecrire(&entree.visible, &attendu)?;
    }
    Ok(Sortie {
        image,
        fichier: entree.visible.clone(),
    })
}

/// L'image visible d'un document de la bibliothèque — `.originaux/2026-11/nom.json` donne
/// `2026-11/nom.png` —, ou `None` si le document n'est pas rangé ainsi.
pub fn visible_du_document(document: &Path) -> Option<PathBuf> {
    let fichier = document.file_name()?.to_str()?;
    let mois = document.parent()?;
    let originaux = mois.parent()?;
    let racine = originaux.parent()?;
    let emplacement = Emplacement::du_document(
        originaux.file_name()?.to_str()?,
        mois.file_name()?.to_str()?,
        fichier,
    )?;
    Some(sous(racine, &emplacement.image_visible()))
}

/// Le document d'une image visible de la bibliothèque, s'il existe.
pub fn document_de_l_image(image: &Path) -> Option<PathBuf> {
    let fichier = image.file_name()?.to_str()?;
    let mois = image.parent()?;
    let racine = mois.parent()?;
    let emplacement = Emplacement::de_l_image_visible(mois.file_name()?.to_str()?, fichier)?;
    let document = sous(racine, &emplacement.document());
    document.is_file().then_some(document)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fichiers;
    use ccraft_coeur::{Annotation, Couleur, GenreMasque, RectPx, decoder_png};

    fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "capture-craft-bibliotheque-{}-{nom}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&d);
        d
    }

    /// Une image où chaque pixel dit où il est.
    fn capture() -> ImageRvba {
        let mut octets = Vec::new();
        for y in 0..20u8 {
            for x in 0..30u8 {
                octets.extend_from_slice(&[x * 8, y * 12, 200, 255]);
            }
        }
        ImageRvba::new(30, 20, octets).unwrap()
    }

    fn provenance() -> Provenance {
        Provenance {
            date: "2026-11-19T14:02:11+01:00".into(),
            application: Some("Safari".into()),
            fenetre: Some("Relevé de compte".into()),
        }
    }

    fn quand() -> Horodatage {
        Horodatage::new(2026, 11, 19, 14, 2, 11).unwrap()
    }

    fn masque() -> Annotation {
        Annotation::Masque {
            zone: RectPx {
                x: 2,
                y: 2,
                largeur: 10,
                hauteur: 6,
            },
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        }
    }

    #[test]
    fn une_capture_se_range_avec_sa_provenance_et_son_original_a_l_ecart() {
        let racine = dossier("ranger");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance())
            .unwrap();
        assert_eq!(
            entree.visible,
            racine.join("2026-11/2026-11-19 14.02.11 Safari.png")
        );
        assert_eq!(
            entree.document,
            racine.join(".originaux/2026-11/2026-11-19 14.02.11 Safari.json")
        );
        assert!(
            racine
                .join(".originaux/2026-11/2026-11-19 14.02.11 Safari.png")
                .is_file()
        );
        let document = Document::lire(&fs::read_to_string(&entree.document).unwrap()).unwrap();
        assert_eq!(document.provenance, Some(provenance()));
        assert_eq!(document.origine.fichier, "2026-11-19 14.02.11 Safari.png");
        // L'image visible ne porte que des pixels : ni la provenance, ni rien d'autre.
        let visible = fs::read(&entree.visible).unwrap();
        assert_eq!(decoder_png(&visible).unwrap().image, capture());
        assert!(!String::from_utf8_lossy(&visible).contains("Safari"));
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn deux_captures_de_la_meme_seconde_ne_s_ecrasent_pas() {
        let racine = dossier("collision");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let a = bibliotheque
            .ranger(&capture(), quand(), provenance())
            .unwrap();
        let b = bibliotheque
            .ranger(&capture(), quand(), provenance())
            .unwrap();
        assert_ne!(a.visible, b.visible);
        assert!(b.visible.ends_with("2026-11-19 14.02.11 Safari 2.png"));
        assert!(a.visible.is_file() && b.visible.is_file());
        let _ = fs::remove_dir_all(&racine);
    }

    /// La garde de ce qui sort. Un masque enregistré dans le document doit se retrouver
    /// dans l'image que la vignette montre, copie et glisse — et dans le fichier glissé,
    /// même si celui-ci n'a pas été réécrit.
    #[test]
    fn ce_qui_sort_est_l_image_aplatie_jamais_l_original() {
        let racine = dossier("sortie");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance())
            .unwrap();

        // Un masque ajouté au document seul : le fichier visible montre encore l'original.
        let mut document = Document::lire(&fs::read_to_string(&entree.document).unwrap()).unwrap();
        document.annotations.push(masque());
        fs::write(&entree.document, document.ecrire()).unwrap();

        let sortie = sortie(&entree).unwrap();
        let originale =
            fs::read(racine.join(".originaux/2026-11/2026-11-19 14.02.11 Safari.png")).unwrap();
        let attendue = aplatir(&document, &originale).unwrap().image;
        assert_eq!(sortie.image, attendue);
        assert_ne!(sortie.image, capture(), "l'original est sorti");
        assert_eq!(sortie.image.pixel(5, 5), [0, 0, 0, 255]);
        assert_eq!(sortie.fichier, entree.visible);
        let glisse = decoder_png(&fs::read(&sortie.fichier).unwrap())
            .unwrap()
            .image;
        assert_eq!(
            glisse, attendue,
            "le fichier glissé n'est pas l'image aplatie"
        );
        let _ = fs::remove_dir_all(&racine);
    }

    /// L'éditeur ouvert sur une capture de la bibliothèque : enregistrer met à jour
    /// l'image visible avant le document.
    #[test]
    fn enregistrer_dans_l_editeur_met_a_jour_l_image_visible() {
        let racine = dossier("editeur");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance())
            .unwrap();

        // Ouvrir l'image visible rouvre son document, pas une image quelconque.
        let mut ouvert = fichiers::ouvrir(&entree.visible).unwrap();
        assert_eq!(ouvert.chemin.as_deref(), Some(entree.document.as_path()));
        assert_eq!(ouvert.visible.as_deref(), Some(entree.visible.as_path()));
        assert_eq!(ouvert.document.provenance, Some(provenance()));

        let mut document = ouvert.document.clone();
        document.annotations.push(masque());
        fichiers::enregistrer(&mut ouvert, &document).unwrap();
        let visible = decoder_png(&fs::read(&entree.visible).unwrap())
            .unwrap()
            .image;
        assert_eq!(
            visible.pixel(5, 5),
            [0, 0, 0, 255],
            "le masque manque à l'image visible"
        );
        let relu = Document::lire(&fs::read_to_string(&entree.document).unwrap()).unwrap();
        assert_eq!(relu.annotations, vec![masque()]);
        // La provenance survit à l'enregistrement.
        assert_eq!(relu.provenance, Some(provenance()));

        // Le document ouvert directement retrouve aussi son image visible.
        let ouvert = fichiers::ouvrir(&entree.document).unwrap();
        assert_eq!(ouvert.visible.as_deref(), Some(entree.visible.as_path()));
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn hors_de_la_bibliotheque_rien_n_est_reconnu() {
        assert_eq!(visible_du_document(Path::new("/tmp/a/b.json")), None);
        assert_eq!(
            document_de_l_image(Path::new("/tmp/2026-11/absent.png")),
            None
        );
    }
}
