//! La capture faite pour le presse-papiers seulement (issue #73, ADR 0053) : ⌃ sous macOS,
//! Ctrl ailleurs, tenue au moment où la sélection la prend. Elle ne se range pas : elle vit
//! en mémoire — son image d'origine et son document, avec sa provenance et le cadre posé
//! d'office —, le temps de sa carte et de l'éditeur. Son image aplatie va au presse-papiers ;
//! elle n'entre dans la bibliothèque que si on le demande.
//!
//! La panne silencieuse gardée ici : **un fichier écrit qu'on ne voulait pas** — ou, à
//! l'inverse, une capture qu'on croit rangée et qui ne l'est pas. Rien ici n'écrit sur le
//! disque : ni la bibliothèque, ni un dossier temporaire qu'il faudrait vider. Seule la copie
//! pose, comme toute copie, le fichier qui la porte pour les destinations qui ne prennent
//! qu'un fichier (ADR 0029). Ranger passe par la bibliothèque, et seulement sur demande.

use std::path::Path;
use std::sync::Arc;

use ccraft_coeur::{Cadre, Document, Horodatage, ImageRvba, Provenance, SortieDeLImage};

use crate::bibliotheque::{self, Bibliotheque, Entree, Sortie};
use crate::configuration::{Partage, Tampon};

/// Une capture que rien n'a écrite.
#[derive(Debug, PartialEq)]
pub struct Volante {
    /// Son document : sa provenance, son cadre. Son image d'origine porte le nom qu'elle
    /// aurait dans la bibliothèque, que celle-ci change s'il est pris.
    pub document: Document,
    /// Son image d'origine, en PNG : la découpe de l'écran figé.
    pub png: Arc<Vec<u8>>,
    /// L'instant de la capture, qui la nommera si on la range.
    pub quand: Horodatage,
}

impl Volante {
    /// La capture de `image`, prise à `quand` : son document porte `provenance`, et le cadre
    /// que `cadre` tire de lui — comme celui d'une capture rangée.
    pub fn nouvelle(
        image: &ImageRvba,
        quand: Horodatage,
        provenance: Provenance,
        cadre: impl FnOnce(&Document) -> Option<Cadre>,
    ) -> Result<Volante, String> {
        let (png, document) = bibliotheque::document_de_capture(image, quand, provenance, cadre)?;
        Ok(Volante {
            document,
            png: Arc::new(png),
            quand,
        })
    }

    /// Le nom de son image : celui que montre une destination qui reçoit le fichier de la
    /// copie, et que propose *Enregistrer sous…*.
    pub fn nom(&self) -> &str {
        &self.document.origine.fichier
    }

    /// Ce qui en sort, avec le filigrane `tampon` : l'image aplatie, rendue en mémoire.
    pub fn sortie(&self, tampon: &Tampon) -> Result<Sortie, String> {
        bibliotheque::sortie_en_memoire(&self.document, &self.png, tampon, Path::new(self.nom()))
    }

    /// La range dans `bibliotheque`, telle qu'elle est — son image visible avec le filigrane
    /// de l'enregistrement, `tampon` : elle devient une capture comme les autres.
    pub fn ranger(&self, bibliotheque: &Bibliotheque, tampon: &Tampon) -> Result<Entree, String> {
        bibliotheque.ranger_le_document(&self.png, self.document.clone(), self.quand, tampon)
    }

    /// La range depuis sa carte, où aucun aperçu ne l'a montrée : le profil contrôle d'abord
    /// l'image qui s'écrirait à la vue (ADR 0069). Rend aussi le filigrane qu'elle porte.
    pub fn ranger_controlee(
        &self,
        bibliotheque: &Bibliotheque,
        configuration: &Partage,
    ) -> Result<(Entree, Tampon), String> {
        let tampon = configuration.tampon(SortieDeLImage::Enregistrement);
        self.sortie(&tampon)?.verifier(configuration)?;
        Ok((self.ranger(bibliotheque, &tampon)?, tampon))
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use ccraft_coeur::{Cadre, Document, Horodatage, ImageRvba, Provenance};

    use super::Volante;
    use crate::bibliotheque::Bibliotheque;
    use crate::configuration::{Partage, Tampon};

    fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "capture-craft-volante-{}-{nom}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&d);
        d
    }

    /// Une capture de Notes, à 15 h 02, avec un filet de 6 pixels posé d'office.
    fn volante() -> Volante {
        let image = ImageRvba::new(30, 20, [40u8, 120, 200, 255].repeat(30 * 20)).unwrap();
        Volante::nouvelle(
            &image,
            Horodatage::new(2026, 12, 8, 15, 2, 0).unwrap(),
            Provenance {
                date: "2026-12-08T15:02:00+01:00".into(),
                application: Some("Notes".into()),
                fenetre: Some("Courses".into()),
            },
            |_| {
                Some(Cadre {
                    marge: 6,
                    ..Cadre::default()
                })
            },
        )
        .unwrap()
    }

    /// Faite, elle n'écrit rien, et sa sortie se rend en mémoire, cadre compris ; rangée, elle
    /// devient une capture comme une autre — son nom, sa provenance, son cadre, ses trois
    /// fichiers —, et la ranger encore prend un autre nom plutôt que d'écraser la première.
    #[test]
    fn la_capture_du_presse_papiers_ne_s_ecrit_que_rangee() {
        let racine = dossier("rangee");
        let volante = volante();
        assert_eq!(volante.nom(), "2026-12-08 15.02.00 Notes.png");
        let sortie = volante.sortie(&Tampon::AUCUN).unwrap();
        assert_eq!(
            (sortie.image.largeur(), sortie.image.hauteur()),
            (42, 32),
            "le cadre de 6 pixels"
        );
        assert!(!sortie.fichier.exists());
        assert!(!racine.exists(), "rien n'est écrit");

        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = volante.ranger(&bibliotheque, &Tampon::AUCUN).unwrap();
        assert_eq!(
            entree.visible,
            racine.join("2026-12/2026-12-08 15.02.00 Notes.png")
        );
        assert!(entree.visible.is_file());
        assert!(
            racine
                .join(".originaux/2026-12/2026-12-08 15.02.00 Notes.png")
                .is_file()
        );
        let document = Document::lire(&fs::read_to_string(&entree.document).unwrap()).unwrap();
        assert_eq!(document.origine.fichier, "2026-12-08 15.02.00 Notes.png");
        assert_eq!(document.provenance, volante.document.provenance);
        assert_eq!(document.cadre.map(|c| c.marge), Some(6));

        let autre = volante.ranger(&bibliotheque, &Tampon::AUCUN).unwrap();
        assert_ne!(autre.visible, entree.visible);
        assert!(autre.visible.is_file() && entree.visible.is_file());
        let autre_document = Document::lire(&fs::read_to_string(&autre.document).unwrap()).unwrap();
        assert_ne!(autre_document.origine.fichier, document.origine.fichier);
        let _ = fs::remove_dir_all(&racine);
    }

    /// Depuis sa carte, elle ne se range pas à l'insu du profil : bloquée, ou confidentielle,
    /// pas un fichier ni un dossier ne paraît (ADR 0069).
    #[test]
    fn la_ranger_depuis_sa_carte_attend_le_controle_du_profil() {
        let racine = dossier("controlee");
        let ordinaire = ccraft_coeur::Configuration::default();
        let mut bloquant = ordinaire.clone();
        bloquant.profils.liste[bloquant.profils.actif]
            .partage
            .lecture = true;
        let mut confidentiel = ordinaire.clone();
        confidentiel.profils.actif = ccraft_coeur::CONFIDENTIEL;
        for (reglages, permis) in [(bloquant, false), (confidentiel, false), (ordinaire, true)] {
            let configuration = Partage::depuis(Err("pas de fichier".into()));
            configuration.appliquer(reglages).unwrap();
            let rangee =
                volante().ranger_controlee(&Bibliotheque::a(racine.clone()), &configuration);
            assert_eq!(rangee.is_ok(), permis);
            assert_eq!(racine.exists(), permis);
        }
        let _ = fs::remove_dir_all(&racine);
    }
}
