//! La bibliothèque sur disque — ADR 0011 : l'écriture des fichiers que le cœur nomme.
//!
//! `Images/Capture-Craft/`, un dossier par mois ; l'image aplatie à la vue, l'image
//! d'origine, son document et le texte qu'on y a lu à l'écart, dans `.originaux/` (ADR 0048).
//! Un projet est un dossier de la racine qui a ses propres mois ; ce qu'il garde à l'écart
//! reste sous le `.originaux` de la racine (ADR 0045). La variable d'environnement
//! `CAPTURE_CRAFT_BIBLIOTHEQUE` en déplace la racine — pour les essais.
//!
//! La panne silencieuse gardée ici : **ce qui sort de l'outil est aplati**. La vignette, le
//! presse-papiers et le glisser-déposer ne prennent que ce que rend [`sortie`] : l'image du
//! document rendue par le cœur, et le fichier visible qui la porte — réécrit s'il ne lui
//! correspond plus. Un masque posé dans l'éditeur ne peut pas manquer à ce qui part.
//!
//! Le filigrane (ADR 0020) suit la même voie : l'image visible est l'aplatie **plus le
//! filigrane de l'enregistrement**, et la copie part de l'aplatie, avec celui de la copie.
//! Ni l'une ni l'autre ne repart d'une image qui en porte déjà un : il ne s'empile pas.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ccraft_coeur::classement::{Modification, Registre, Regle, simulation};
use ccraft_coeur::{
    DOSSIER_DES_ORIGINAUX, Document, Emplacement, Horodatage, ImageRvba, OrigineChargee,
    Provenance, TexteDeCapture, decoder_png, encoder_png, est_un_mois, est_un_projet,
    nom_de_projet,
};

use crate::catalogue::Fichiers;
use crate::configuration::{self, Tampon};
use crate::disque;
use crate::fichiers::ecrire;
#[cfg(test)]
use crate::langue::Langue;
use crate::langue::tr;
use crate::plateforme;
use crate::textes::{self, Textes};

/// La variable qui déplace la racine de la bibliothèque.
pub const VARIABLE: &str = "CAPTURE_CRAFT_BIBLIOTHEQUE";

#[derive(Clone, Debug)]
pub struct Bibliotheque {
    racine: PathBuf,
    /// Le projet où [`Bibliotheque::ranger_encadree`] range une capture ; `None`, sans
    /// projet.
    projet: Option<String>,
}

/// Une capture rangée : son image visible et son document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entree {
    pub visible: PathBuf,
    pub document: PathBuf,
}

/// La place d'une capture qu'on va ranger : ses trois fichiers, qui n'existent pas encore,
/// leurs dossiers créés, et le nom que son document donne à son image d'origine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reservee {
    pub visible: PathBuf,
    pub document: PathBuf,
    pub originale: PathBuf,
    /// Le nom de l'image d'origine, tel que l'écrit le document : relatif à son dossier.
    pub fichier_d_origine: String,
}

/// Ce qui sort d'une capture : d'où elle se rend, l'image visible — le document rendu avec
/// le filigrane de l'enregistrement —, le fichier qui la porte, et les octets de ce fichier —
/// le PNG que reçoit le presse-papiers (issue #19), sans encoder l'image une seconde fois.
pub struct Sortie {
    /// D'où part une copie qui porte un autre filigrane que l'image visible.
    source: Source,
    pub image: ImageRvba,
    /// Le filigrane que porte `image`.
    pub tampon: Tampon,
    /// Le fichier qui porte `image`. Pour un document rendu hors de la bibliothèque — une
    /// épingle —, rien n'est écrit : le chemin n'existe pas, et ne fait que nommer une copie.
    pub fichier: PathBuf,
    pub png: Vec<u8>,
}

/// D'où se rend une capture.
enum Source {
    /// Son document, sur son original déjà lu : la copie le rend avec son propre
    /// filigrane, posé sur la capture, sous le cadre. Partie de l'image visible, elle en
    /// porterait deux.
    Document(Box<(OrigineChargee, Document)>),
    /// Une image sans document, telle qu'elle est.
    Image(ImageRvba),
}

impl Sortie {
    fn document(&self) -> Option<&Document> {
        match &self.source {
            Source::Document(d) => Some(&d.1),
            Source::Image(_) => None,
        }
    }

    /// Contrôle l'image telle qu'elle s'écrirait ailleurs, se rangerait ou s'épinglerait : ces
    /// gestes n'ont pas d'aperçu où demander un accord. Un profil qui en exige un renvoie vers
    /// l'éditeur (ADR 0069), et une illustration à revoir ne sort sous aucun.
    pub fn verifier(&self, configuration: &configuration::Partage) -> Result<(), String> {
        crate::appli::partage::verifier_sortie(configuration, self.document(), &self.image)
    }

    pub fn verifier_le_glisser(
        &self,
        configuration: &configuration::Partage,
    ) -> Result<(), String> {
        if configuration.profils().controle_requis() {
            // Le fichier de la bibliothèque peut avoir changé depuis l'aperçu.
            let octets = std::fs::read(&self.fichier).map_err(|e| e.to_string())?;
            if self.png != octets {
                return Err(tr().partage.verification_requise.into());
            }
        }
        self.verifier(configuration)
    }

    pub fn copier_controlee(
        &self,
        ctx: &eframe::egui::Context,
        configuration: &configuration::Partage,
    ) -> Result<String, String> {
        let copie = configuration.tampon(ccraft_coeur::SortieDeLImage::Copie);
        if configuration.profils().controle_requis() {
            let (image, _) = self.pour_la_copie(&copie)?;
            crate::appli::partage::verifier_sortie(configuration, self.document(), &image)?;
        } else {
            self.verifier(configuration)?;
        }
        self.copier(ctx, &copie)
    }

    /// L'image à copier dans le presse-papiers, avec le filigrane `copie`, et ses octets PNG
    /// quand ce sont ceux du fichier visible.
    pub fn pour_la_copie(&self, copie: &Tampon) -> Result<(ImageRvba, Option<&[u8]>), String> {
        if copie.meme_image(&self.tampon) {
            return Ok((self.image.clone(), Some(&self.png)));
        }
        let image = match &self.source {
            Source::Document(rendu) => {
                let (origine, document) = &**rendu;
                copie
                    .aplatir(origine, document)
                    .map_err(|e| e.to_string())?
            }
            Source::Image(image) => copie.poser(image)?,
        };
        Ok((image, None))
    }

    /// Copie l'image dans le presse-papiers, avec le filigrane `copie` ; rend le message à
    /// montrer. Privée : au-dehors, une copie passe par le contrôle.
    fn copier(&self, interface: &eframe::egui::Context, copie: &Tampon) -> Result<String, String> {
        let (image, png) = self.pour_la_copie(copie)?;
        let nom = self
            .fichier
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        plateforme::copier_image(interface, &image, png, &nom)?;
        Ok(configuration::avec_note(
            tr().vignette.copiee,
            copie,
            tr().editeur.colle_la,
        ))
    }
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
        let images = dirs::picture_dir().ok_or(tr().bibliotheque.dossier_images_inconnu)?;
        Ok(Bibliotheque::a(images.join("Capture-Craft")))
    }

    pub fn a(racine: PathBuf) -> Bibliotheque {
        Bibliotheque {
            racine,
            projet: None,
        }
    }

    /// La même bibliothèque, qui range les nouvelles captures dans `projet` — le projet en
    /// cours de la configuration (ADR 0045). Un nom qui n'est pas celui d'un projet range
    /// sans projet : la configuration n'en laisse passer aucun.
    pub fn dans_le_projet(&self, projet: Option<&str>) -> Bibliotheque {
        Bibliotheque {
            racine: self.racine.clone(),
            projet: projet.filter(|p| est_un_projet(p)).map(str::to_owned),
        }
    }

    pub fn racine(&self) -> &Path {
        &self.racine
    }

    /// Le projet où se rangent les nouvelles captures.
    pub fn projet(&self) -> Option<&str> {
        self.projet.as_deref()
    }

    /// Crée les dossiers de la capture `e` : celui de son image visible, et celui de son
    /// original sous `.originaux`, caché s'il vient d'être créé.
    fn preparer_les_dossiers(&self, e: &Emplacement) -> Result<(), String> {
        let originaux = self.racine.join(DOSSIER_DES_ORIGINAUX);
        let cree = !originaux.exists();
        let visible = sous(&self.racine, &e.image_visible());
        let originale = sous(&self.racine, &e.image_originale());
        for dossier in [originale.parent(), visible.parent()].into_iter().flatten() {
            fs::create_dir_all(dossier).map_err(|e| textes::deux_points(dossier.display(), e))?;
        }
        if cree {
            // Le point ne cache rien sous Windows. Un échec n'empêche pas de ranger : le
            // dossier reste seulement visible dans l'Explorateur.
            let _ = plateforme::cacher(&originaux);
        }
        Ok(())
    }

    /// Range une capture prise à `quand` : l'image d'origine et son document à l'écart,
    /// puis l'image aplatie à la vue — dans cet ordre, pour qu'une image visible ait
    /// toujours son document. Le nom ne remplace jamais un fichier existant.
    ///
    /// L'image visible porte le filigrane `tampon` — celui de l'enregistrement.
    #[cfg(test)]
    pub fn ranger(
        &self,
        image: &ImageRvba,
        quand: Horodatage,
        provenance: Provenance,
        tampon: &Tampon,
    ) -> Result<Entree, String> {
        self.ranger_encadree(image, quand, provenance, tampon, |_| None)
    }

    /// Comme [`Bibliotheque::ranger`], le document portant d'emblée le cadre que `cadre` tire
    /// de lui — d'une déchirure, sa graine : l'image visible le montre, l'original ne le
    /// connaît pas (issues #41 et #42).
    pub fn ranger_encadree(
        &self,
        image: &ImageRvba,
        quand: Horodatage,
        provenance: Provenance,
        tampon: &Tampon,
        cadre: impl FnOnce(&Document) -> Option<ccraft_coeur::Cadre>,
    ) -> Result<Entree, String> {
        let (png, document) = document_de_capture(image, quand, provenance, cadre)?;
        self.ranger_le_document(&png, document, quand, tampon)
    }

    /// Trouve la place d'une capture prise à `quand` dans `application` — un nom qu'aucun de
    /// ses trois fichiers ne porte encore —, et crée ses dossiers. Le nom ne remplace jamais
    /// un fichier existant.
    pub fn reserver(
        &self,
        quand: Horodatage,
        application: Option<&str>,
    ) -> Result<Reservee, String> {
        let emplacement = (1..10_000)
            .map(|rang| {
                Emplacement::nouveau(quand, application, rang)
                    .dans_le_projet(self.projet.as_deref())
            })
            .find(|e| {
                ![
                    sous(&self.racine, &e.image_visible()),
                    sous(&self.racine, &e.document()),
                    sous(&self.racine, &e.image_originale()),
                ]
                .iter()
                .any(|c| c.exists())
            })
            .ok_or(tr().bibliotheque.aucun_nom_libre)?;
        // Le dossier du projet en cours a pu disparaître — supprimé, renommé dans le
        // Finder : il se recrée, la capture ne se perd pas (ADR 0045).
        self.preparer_les_dossiers(&emplacement)?;
        Ok(Reservee {
            visible: sous(&self.racine, &emplacement.image_visible()),
            document: sous(&self.racine, &emplacement.document()),
            originale: sous(&self.racine, &emplacement.image_originale()),
            fichier_d_origine: emplacement.fichier_d_origine(),
        })
    }

    /// Range `document`, fait sur l'image `png`, sous le nom d'une capture prise à `quand` :
    /// l'image d'origine et le document à l'écart, puis l'image aplatie à la vue — dans cet
    /// ordre, pour qu'une image visible ait toujours son document. Le document prend le nom
    /// que la place lui donne ; il garde sa provenance, son cadre et ses annotations. C'est
    /// ainsi qu'une capture faite pour le presse-papiers entre dans la bibliothèque, quand on
    /// le demande (issue #73).
    pub fn ranger_le_document(
        &self,
        png: &[u8],
        mut document: Document,
        quand: Horodatage,
        tampon: &Tampon,
    ) -> Result<Entree, String> {
        let application = document
            .provenance
            .as_ref()
            .and_then(|p| p.application.clone());
        let place = self.reserver(quand, application.as_deref())?;
        document.origine.fichier = place.fichier_d_origine.clone();
        document.valider().map_err(|e| e.to_string())?;
        let origine = OrigineChargee::charger(&document.origine, png).map_err(|e| e.to_string())?;
        ecrire(&place.originale, png)?;
        ecrire(&place.document, document.ecrire().as_bytes())?;
        let montree = tampon
            .aplatir(&origine, &document)
            .map_err(|e| e.to_string())?;
        ecrire(
            &place.visible,
            &encoder_png(&montree).map_err(|e| e.to_string())?,
        )?;
        let entree = Entree {
            visible: place.visible,
            document: place.document,
        };
        // Une seule évaluation, sur la prise initiale. Un déplacement ne
        // déclenche jamais une seconde règle sur la nouvelle destination.
        Ok(self.regles_initiales(&entree).unwrap_or(entree))
    }
    fn regles_initiales(&self, e: &Entree) -> Option<Entree> {
        use crate::catalogue as cat;
        let r = &self.racine;
        let (reg, f, decision) = self.decision_des_regles(e)?;
        let plan = cat::plan(r, &reg, &f, &decision.ok()?, false).ok()?;
        let visible = cat::appliquer(r, &plan).ok()?;
        let document = plan
            .destination
            .map_or_else(|| e.document.clone(), |d| d.chemins[2].clone());
        Some(Entree { visible, document })
    }
    /// Ce que les règles actives décident pour `e`, ou le rang de celles qui se contredisent.
    /// `None` quand aucune ne la concerne.
    fn decision_des_regles(&self, e: &Entree) -> Option<(Registre, Fichiers, Decision)> {
        let reg = crate::catalogue::lire(&self.racine).ok()?;
        if !reg.regles.iter().any(|g| g.active) {
            return None;
        }
        let f = Fichiers::de(&self.racine, &e.visible).ok()?;
        let releve = crate::catalogue::Index::default()
            .mettre_a_jour(&f, reg.regles.iter().any(|g| !g.test.couleur.is_empty()));
        if releve.erreur {
            return None;
        }
        let infos = reg
            .fiches
            .get(&f.cle)
            .map(|s| s.infos.clone())
            .unwrap_or_default();
        let decision = match simulation(&reg.regles, &f.nom, &f.projet, &f.mois, &releve, &infos) {
            Ok(m) => Ok(m?.clone()),
            Err(rangs) => Err(rangs),
        };
        Some((reg, f, decision))
    }
    /// Ce que les règles n'ont pas pu faire de `e`, qui vient d'être rangée : sans cela, une
    /// prise resterait à sa place sans qu'on sache pourquoi. Une règle appliquée laisse une
    /// fiche au registre ; sans fiche, la même décision se relit telle quelle.
    pub fn regles_sans_effet(&self, e: &Entree) -> Option<String> {
        let (reg, f, decision) = self.decision_des_regles(e)?;
        if reg.fiches.contains_key(&f.cle) {
            return None;
        }
        Some(match decision {
            Err(rangs) => dire_le_conflit(&reg.regles, &rangs),
            Ok(_) => tr().classement.regle_sans_effet.to_owned(),
        })
    }
}

type Decision = Result<Modification, Vec<usize>>;

/// Les règles qui se contredisent, chacune par son rang et son nom.
pub fn dire_le_conflit(regles: &[Regle], rangs: &[usize]) -> String {
    let noms: Vec<_> = rangs
        .iter()
        .filter_map(|n| Some(format!("{n}. {}", regles.get(n - 1)?.nom)))
        .collect();
    (tr().classement.regles_en_conflit)(&noms.join(", "))
}

/// Le nom que porterait, dans la bibliothèque, une capture prise à `quand` si c'était la
/// première de cet instant.
pub fn nom_de_la_capture(quand: Horodatage, provenance: &Provenance) -> String {
    Emplacement::nouveau(quand, provenance.application.as_deref(), 1).fichier_d_origine()
}

/// Le document d'une capture qu'on vient de prendre à `quand`, et l'image `image` en PNG :
/// sa provenance, et le cadre que `cadre` tire de lui. Son image d'origine porte le nom
/// qu'elle aurait dans la bibliothèque si c'était la première capture de cet instant ; la
/// bibliothèque le change s'il est pris.
pub fn document_de_capture(
    image: &ImageRvba,
    quand: Horodatage,
    provenance: Provenance,
    cadre: impl FnOnce(&Document) -> Option<ccraft_coeur::Cadre>,
) -> Result<(Vec<u8>, Document), String> {
    let png = encoder_png(image).map_err(|e| e.to_string())?;
    let nom = nom_de_la_capture(quand, &provenance);
    let (mut document, _) = Document::nouveau(&nom, &png).map_err(|e| e.to_string())?;
    document.provenance = Some(provenance);
    document.cadre = cadre(&document);
    document.valider().map_err(|e| e.to_string())?;
    Ok((png, document))
}

/// Ce qui sort d'une capture rangée : le document rendu sur son image d'origine, avec le
/// filigrane `tampon` — celui de l'enregistrement — sur la capture. Le fichier visible est
/// réécrit s'il ne porte pas exactement cette image — après une modification du document
/// hors de l'éditeur, par exemple, ou un changement du filigrane.
pub fn sortie(entree: &Entree, tampon: &Tampon) -> Result<Sortie, String> {
    let sortie = rendre(&entree.document, &entree.visible, tampon)?;
    if fs::read(&entree.visible).ok().as_deref() != Some(sortie.png.as_slice()) {
        ecrire(&entree.visible, &sortie.png)?;
    }
    Ok(sortie)
}

/// Ce qui sort d'une capture que rien n'a écrite — faite pour le presse-papiers seulement
/// (issue #73) : `document` rendu sur l'image `png`, avec le filigrane `tampon`, sans rien
/// écrire. Comme pour une épingle, `fichier` ne fait que nommer une copie.
pub fn sortie_en_memoire(
    document: &Document,
    png: &[u8],
    tampon: &Tampon,
    fichier: &Path,
) -> Result<Sortie, String> {
    document.valider().map_err(|e| e.to_string())?;
    let origine = OrigineChargee::charger(&document.origine, png).map_err(|e| e.to_string())?;
    let image = tampon
        .aplatir(&origine, document)
        .map_err(|e| e.to_string())?;
    let png = encoder_png(&image).map_err(|e| e.to_string())?;
    Ok(Sortie {
        source: Source::Document(Box::new((origine, document.clone()))),
        image,
        tampon: tampon.clone(),
        fichier: fichier.to_path_buf(),
        png,
    })
}

/// Le fichier d'origine que désigne `document`, lu dans `chemin`.
fn origine_du_document(chemin: &Path, document: &Document) -> PathBuf {
    let dossier = chemin.parent().unwrap_or(Path::new("."));
    document
        .origine
        .fichier
        .split('/')
        .fold(dossier.to_path_buf(), |c, p| c.join(p))
}

/// Le document de `chemin` rendu sur son origine, avec le filigrane `tampon`, sans rien
/// écrire. `fichier` : le fichier qui porte l'image, ou qui la porterait.
fn rendre(chemin: &Path, fichier: &Path, tampon: &Tampon) -> Result<Sortie, String> {
    let json = fs::read_to_string(chemin).map_err(|e| textes::deux_points(chemin.display(), e))?;
    let document = Document::lire(&json).map_err(|e| e.to_string())?;
    let originale = origine_du_document(chemin, &document);
    let d_origine =
        fs::read(&originale).map_err(|e| textes::deux_points(originale.display(), e))?;
    document.valider().map_err(|e| e.to_string())?;
    let origine =
        OrigineChargee::charger(&document.origine, &d_origine).map_err(|e| e.to_string())?;
    let image = tampon
        .aplatir(&origine, &document)
        .map_err(|e| e.to_string())?;
    let png = encoder_png(&image).map_err(|e| e.to_string())?;
    Ok(Sortie {
        source: Source::Document(Box::new((origine, document))),
        image,
        tampon: tampon.clone(),
        fichier: fichier.to_path_buf(),
        png,
    })
}

/// Ce qu'une épingle montre d'un fichier (issue #36) — jamais une image d'origine : ce que
/// les masques cachent ne paraît pas plus à l'écran qu'il ne sort de l'outil (exigence 2).
///
/// - une image visible de la bibliothèque : l'image que rend son document ([`sortie`]) ;
/// - un document, rangé ou non : l'image qu'il rend ;
/// - une image PNG qu'un document posé à côté d'elle, du même nom, désigne comme son
///   origine — l'original d'une capture rangée, celui d'un document enregistré ailleurs :
///   l'image que rend ce document ;
/// - toute autre image PNG, telle qu'elle est.
///
/// Rend aussi ce qu'*Annoter* ouvre : le document, ou l'image PNG qui n'en a pas.
pub fn a_epingler(chemin: &Path, tampon: &Tampon) -> Result<(Sortie, Option<PathBuf>), String> {
    let extension = chemin
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase);
    let document = match extension.as_deref() {
        Some("json") => Some(chemin.to_path_buf()),
        Some("png") => document_de_l_image(chemin).or_else(|| document_d_origine(chemin)),
        _ => {
            let nom = chemin.file_name().unwrap_or_default().to_string_lossy();
            return Err((tr().epingle.ni_png_ni_document)(&nom));
        }
    };
    let Some(document) = document else {
        let png = fs::read(chemin).map_err(|e| textes::deux_points(chemin.display(), e))?;
        let image = decoder_png(&png).map_err(|e| e.to_string())?.image;
        return Ok((
            Sortie {
                source: Source::Image(image.clone()),
                image,
                tampon: Tampon::AUCUN,
                fichier: chemin.to_path_buf(),
                png,
            },
            Some(chemin.to_path_buf()),
        ));
    };
    let sortie = match visible_du_document(&document) {
        Some(visible) => sortie(
            &Entree {
                visible,
                document: document.clone(),
            },
            tampon,
        )?,
        // Hors de la bibliothèque, l'image rendue n'est écrite nulle part : son fichier ne
        // fait que nommer une copie — `plan` pour `plan.json`. Jamais `plan.png`, souvent
        // l'original : rien ne doit pouvoir le prendre pour l'image aplatie.
        None => rendre(&document, &document.with_extension(""), tampon)?,
    };
    Ok((sortie, Some(document)))
}

/// Le document posé à côté de l'image `image`, du même nom, qui la désigne comme son origine.
pub(crate) fn document_d_origine(image: &Path) -> Option<PathBuf> {
    let chemin = image.with_extension("json");
    let document = Document::lire(&fs::read_to_string(&chemin).ok()?).ok()?;
    let origine = origine_du_document(&chemin, &document);
    let meme = |a: &Path, b: &Path| match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    };
    meme(&origine, image).then_some(chemin)
}

/// Les `n` derniers éléments de `chemin`, dans l'ordre, et le dossier qui les contient.
fn derniers(chemin: &Path, n: usize) -> Option<(&Path, Vec<&str>)> {
    let mut parties = Vec::with_capacity(n);
    let mut ici = chemin;
    for _ in 0..n {
        parties.push(ici.file_name()?.to_str()?);
        ici = ici.parent()?;
    }
    parties.reverse();
    Some((ici, parties))
}

/// L'image visible d'un document de la bibliothèque — `.originaux/2026-11/nom.json` donne
/// `2026-11/nom.png`, `.originaux/Client A/2026-11/nom.json` donne `Client A/2026-11/nom.png`
/// —, ou `None` si le document n'est pas rangé ainsi.
pub fn visible_du_document(document: &Path) -> Option<PathBuf> {
    // Les deux formes s'excluent : sous `.originaux`, un projet ne commence pas par un point.
    [4, 3].into_iter().find_map(|n| {
        let (racine, parties) = derniers(document, n)?;
        let emplacement = Emplacement::du_document(&parties)?;
        Some(sous(racine, &emplacement.image_visible()))
    })
}

/// Les documents que pourrait avoir l'image `image`, à la fin de son chemin : sans projet,
/// `mois/fichier`, puis dans un projet, `projet/mois/fichier`. Seul le disque les départage :
/// le dossier qui contient un mois peut être la racine, ou un projet.
pub(crate) fn documents_possibles(image: &Path) -> Vec<PathBuf> {
    [2, 3]
        .into_iter()
        .filter_map(|n| {
            let (racine, parties) = derniers(image, n)?;
            let emplacement = Emplacement::de_l_image_visible(&parties)?;
            Some(sous(racine, &emplacement.document()))
        })
        .collect()
}

/// Le document d'une image visible de la bibliothèque, s'il existe.
pub fn document_de_l_image(image: &Path) -> Option<PathBuf> {
    documents_possibles(image).into_iter().find(|d| d.is_file())
}

/// Une association n'est automatique que lorsqu'une seule racine possède le document.
pub fn localiser(source: &Path) -> Option<(PathBuf, crate::catalogue::Fichiers)> {
    let visible = visible_du_document(source).unwrap_or_else(|| source.to_path_buf());
    let mut candidats = [2, 3].into_iter().filter_map(|n| {
        let (r, _) = derniers(&visible, n)?;
        let f = crate::catalogue::Fichiers::de(r, &visible).ok()?;
        (f.chemins[2].is_file() || f.chemins[0].is_file()).then(|| (r.to_owned(), f))
    });
    let unique = candidats.next()?;
    candidats.next().is_none().then_some(unique)
}
// --- Le gestionnaire de bibliothèque (issue #10) : lire, chercher, jeter ---------------------
//
// Les noms de l'ADR 0011 et les fichiers OCR de l'ADR 0048 restent les sources.
// L'index de l'ADR 0077 évite de relire les documents inchangés.

/// Ce qui change quand un fichier est réécrit : sa taille et sa date. L'aperçu d'une image
/// visible se recharge quand elle change — après un enregistrement de l'éditeur.
pub type Signature = (u64, Option<SystemTime>);

pub fn signature(chemin: &Path) -> Option<Signature> {
    let meta = fs::metadata(chemin).ok()?;
    Some((meta.len(), meta.modified().ok()))
}

/// Une capture telle que la bibliothèque la trouve sur le disque. Les quatre chemins sont
/// ceux des ADR 0011 et 0048, que le fichier existe ou non : une suppression ou une
/// restauration les reprend par le nom, pas d'après ce que la lecture a trouvé.
#[derive(Clone, Debug, PartialEq)]
pub struct Fiche {
    pub cle: String,
    pub id: String,
    pub releve: ccraft_coeur::classement::Releve,
    /// `Client A` ; `None` sans projet (ADR 0045).
    pub projet: Option<String>,
    /// `2026-11`.
    pub mois: String,
    /// `2026-11-19 14.02.11 Safari`.
    pub nom: String,
    pub visible: PathBuf,
    pub document: PathBuf,
    pub originale: PathBuf,
    /// Le texte lu dans l'image d'origine (ADR 0048).
    pub texte: PathBuf,
    /// Ce que la lecture a trouvé de l'image visible : sa signature, `None` si elle manque.
    pub signature: Option<Signature>,
    pub avec_document: bool,
    pub avec_originale: bool,
    pub avec_texte: bool,
    /// Ce que dit le document, s'il a pu être lu.
    pub provenance: Option<Provenance>,
    pub annotations: usize,
    pub dimensions: Option<(u32, u32)>,
    /// L'empreinte de l'image d'origine que désigne le document, s'il a pu être lu.
    pub empreinte: Option<String>,
    /// Ce que la bibliothèque sait du texte de son image d'origine.
    pub texte_lu: TexteLu,
    /// Le document existe mais ne se lit pas : un échec se voit.
    pub probleme: Option<String>,
}

/// Ce que la bibliothèque sait du texte lu dans l'image d'origine d'une capture (ADR 0048).
#[derive(Clone, Debug, PartialEq)]
pub enum TexteLu {
    /// Rien n'en dit : pas encore lu, ou une capture sans document.
    Aucun,
    /// Lu sur l'image d'origine que désigne le document : le texte tel que la recherche le
    /// compare, déjà passé par [`normaliser`].
    Lu(String),
    /// Lu sur une autre image d'origine — celle d'avant un assemblage. Il dirait ce que la
    /// capture ne montre plus : la recherche l'ignore, et il se relit.
    Perime,
    /// Un fichier que cette version ne lit pas — un autre format, une autre version, un
    /// fichier abîmé à la main : ni cherché, ni remplacé.
    Illisible,
}

impl Fiche {
    /// L'entrée qui sert à [`sortie`] : l'image visible et son document.
    pub fn entree(&self) -> Entree {
        Entree {
            visible: self.visible.clone(),
            document: self.document.clone(),
        }
    }

    /// Le texte de son image d'origine est à lire : la capture a son image visible, son
    /// document et son original, et rien de lisible ne dit ce que montre cet original.
    pub fn texte_a_lire(&self) -> bool {
        self.signature.is_some()
            && self.avec_document
            && self.avec_originale
            && self.empreinte.is_some()
            && matches!(self.texte_lu, TexteLu::Aucun | TexteLu::Perime)
    }

    /// L'application d'où vient la capture : celle de sa provenance, sinon la fin de son
    /// nom, après la date.
    pub fn application(&self) -> Option<String> {
        if let Some(application) = self.provenance.as_ref().and_then(|p| p.application.clone()) {
            return Some(application);
        }
        application_du_nom(&self.nom)
    }

    /// Son emplacement, tel que le cœur le nomme.
    fn emplacement(&self) -> Option<Emplacement> {
        let mut parties: Vec<&str> = self.projet.iter().map(String::as_str).collect();
        let fichier = format!("{}.png", self.nom);
        parties.extend([self.mois.as_str(), fichier.as_str()]);
        Emplacement::de_l_image_visible(&parties)
    }
}

/// L'application qu'un nom de capture porte après sa date : `Safari` pour
/// `2026-11-19 14.02.11 Safari`. `None` sans date en tête, ou rien après.
pub fn application_du_nom(nom: &str) -> Option<String> {
    let reste = nom.get(INSTANT.len()..)?.trim();
    (instant_du_nom(nom).is_some() && !reste.is_empty()).then(|| reste.to_owned())
}

/// `2026-11-19 14.02.11` : la date et l'heure en tête du nom d'une capture.
const INSTANT: &str = "AAAA-MM-JJ HH.MM.SS";

/// La date et l'heure qu'un nom de capture porte en tête : `[année, mois, jour, heure,
/// minute, seconde]`. `None` pour un nom qui ne commence pas ainsi — une image renommée.
pub fn instant_du_nom(nom: &str) -> Option<[u16; 6]> {
    let tete = nom.get(..INSTANT.len())?;
    let o = tete.as_bytes();
    let separateurs = [(4, b'-'), (7, b'-'), (10, b' '), (13, b'.'), (16, b'.')];
    if separateurs.iter().any(|&(i, c)| o[i] != c) {
        return None;
    }
    let nombre = |de: usize, a: usize| -> Option<u16> {
        let texte = tete.get(de..a)?;
        texte
            .bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| texte.parse().ok())?
    };
    let instant = [
        nombre(0, 4)?,
        nombre(5, 7)?,
        nombre(8, 10)?,
        nombre(11, 13)?,
        nombre(14, 16)?,
        nombre(17, 19)?,
    ];
    let suite = nom[INSTANT.len()..].chars().next();
    matches!(suite, None | Some(' ')).then_some(instant)
}

/// L'ordre de la bibliothèque, du plus récent au plus ancien : le mois, puis le nom, qui
/// commence par l'instant. Une image renommée à la main n'en dit rien : elle va au bout de
/// son mois.
fn du_plus_recent(
    (mois_a, nom_a): &(String, String),
    (mois_b, nom_b): &(String, String),
) -> std::cmp::Ordering {
    let date = |nom: &str| instant_du_nom(nom).is_some();
    (mois_b, date(nom_b), nom_b).cmp(&(mois_a, date(nom_a), nom_a))
}

/// L'ordre des projets, tel qu'on les lit : sans tenir compte de la casse ni des accents,
/// comme le Finder.
pub fn ordre_des_projets(a: &str, b: &str) -> std::cmp::Ordering {
    (normaliser(a), a).cmp(&(normaliser(b), b))
}

/// Une capture récente, telle que le menu de l'icône la montre : son nom, et son image
/// visible.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recente {
    /// `2026-11-19 14.02.11 Safari`.
    pub nom: String,
    pub visible: PathBuf,
}

/// Un dossier de mois : `2026-11`, son projet, son chemin.
type DossierDeMois = (String, Option<String>, PathBuf);

/// Les images visibles d'un dossier de mois, sans ordre : le nom de chaque capture et son chemin.
/// Ce qui ne se lit pas est passé.
fn images_du_mois(
    (mois, projet, dossier): &DossierDeMois,
) -> impl Iterator<Item = (String, PathBuf)> {
    let contenu = fs::read_dir(dossier).ok().into_iter().flatten().flatten();
    contenu.filter_map(move |entree| {
        let fichier = entree.file_name();
        let mut parties: Vec<&str> = projet.iter().map(String::as_str).collect();
        parties.extend([mois.as_str(), fichier.to_str()?]);
        let image = Emplacement::de_l_image_visible(&parties)?;
        let est_un_fichier = entree.file_type().is_ok_and(|t| t.is_file());
        est_un_fichier.then(|| (image.nom().to_owned(), entree.path()))
    })
}

/// Ce que la lecture de la bibliothèque a trouvé.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Inventaire {
    pub registre: ccraft_coeur::classement::Registre,
    pub registre_illisible: bool,
    pub actualisees: usize,
    pub par_projet: BTreeMap<Option<String>, usize>,
    pub en_attente: usize,
    /// Les captures qui ont leur image visible, de la plus récente à la plus ancienne.
    pub captures: Vec<Fiche>,
    /// Les captures dont il ne reste que l'original ou le document : l'image visible a été
    /// effacée hors de l'outil, ou n'a jamais été écrite. Ce qu'elles cachent reste sur le
    /// disque sans qu'on le voie — ADR 0014. Celles d'un projet renommé ou supprimé dans le
    /// Finder en sont : leurs originaux sont restés sous l'ancien nom (ADR 0045).
    pub orphelines: Vec<Fiche>,
    /// Les projets : les dossiers de la racine qui ne sont pas des mois (ADR 0045), même
    /// vides, dans l'ordre de [`ordre_des_projets`].
    pub projets: Vec<String>,
    /// Les dossiers ou fichiers qui n'ont pas pu être lus.
    pub echecs: Vec<String>,
}

/// Ce que la lecture trouve d'une capture sous `.originaux`, avant d'en lire le document.
#[derive(Default)]
struct Trouve {
    document: bool,
    originale: bool,
    texte: bool,
}

/// Une capture : son projet, son mois, son nom.
type Cle = (Option<String>, String, String);

impl Bibliotheque {
    /// Les projets de la bibliothèque : les dossiers de sa racine qui ne sont ni des mois ni
    /// cachés (ADR 0045), dans l'ordre de [`ordre_des_projets`]. Le menu de l'icône les relit
    /// souvent : rien d'autre ne se lit.
    pub fn projets(&self) -> Vec<String> {
        projets_sous(&self.racine, &mut Vec::new())
    }

    /// Crée le projet `brut`, nettoyé comme le nom d'un dossier doit l'être partout
    /// (ADR 0045) ; rend son nom. Un projet qui existe déjà sous ce nom, à la casse près,
    /// est repris tel qu'il s'écrit : sous macOS et Windows, ce serait le même dossier.
    pub fn creer_projet(&self, brut: &str) -> Result<String, String> {
        let nom = nom_de_projet(brut)
            .ok_or_else(|| (tr().bibliotheque.nom_de_projet_refuse)(brut.trim()))?;
        if let Some(existant) = self
            .projets()
            .into_iter()
            .find(|p| p.to_lowercase() == nom.to_lowercase())
        {
            return Ok(existant);
        }
        let dossier = self.racine.join(&nom);
        fs::create_dir_all(&dossier).map_err(|e| textes::deux_points(dossier.display(), e))?;
        Ok(nom)
    }

    /// Lit la bibliothèque sur le disque. Une racine qui n'existe pas encore est une
    /// bibliothèque vide.
    ///
    /// Une image visible a son document s'il est **sur le disque** à son chemin, et un
    /// original n'est orphelin que si son image visible **n'y est pas** : sous macOS et
    /// Windows, un projet dont on n'a changé que la casse dans le Finder reste le même
    /// dossier, et ses captures, entières.
    pub fn inventaire(&self) -> Inventaire {
        self.parcourir(None, false, false, |_, _| {})
    }

    pub fn parcourir(
        &self,
        mut index: Option<crate::catalogue::Index>,
        persister: bool,
        aspect: bool,
        mut progression: impl FnMut(usize, usize),
    ) -> Inventaire {
        use ccraft_coeur::classement::Lecture;
        let mut inventaire = Inventaire::default();
        match crate::catalogue::lire(&self.racine) {
            Ok(registre) => inventaire.registre = registre,
            Err(_) => {
                inventaire.registre_illisible = true;
                inventaire.echecs.push(tr().classement.endommage.into());
            }
        }
        if !self.racine.exists() {
            return inventaire;
        }
        inventaire.projets = projets_sous(&self.racine, &mut inventaire.echecs);

        // Les images visibles : sans projet, puis dans chaque projet.
        let mut visibles: BTreeMap<Cle, PathBuf> = BTreeMap::new();
        let lieux = std::iter::once((None, self.racine.clone())).chain(
            inventaire
                .projets
                .iter()
                .map(|p| (Some(p.clone()), self.racine.join(p))),
        );
        for (projet, dossier) in lieux {
            for (mois, fichier, chemin) in lister_les_mois(&dossier, &mut inventaire.echecs) {
                let mut parties: Vec<&str> = projet.iter().map(String::as_str).collect();
                parties.extend([mois.as_str(), fichier.as_str()]);
                if let Some(e) = Emplacement::de_l_image_visible(&parties) {
                    visibles.insert((projet.clone(), mois, e.nom().to_owned()), chemin);
                }
            }
        }

        // Ce qui est à l'écart : sans projet, puis sous chaque projet de `.originaux` — un
        // projet supprimé ou renommé dans le Finder y est encore.
        let mut a_l_ecart: BTreeMap<Cle, Trouve> = BTreeMap::new();
        let originaux = self.racine.join(DOSSIER_DES_ORIGINAUX);
        if originaux.is_dir() {
            let projets = projets_sous(&originaux, &mut inventaire.echecs);
            let lieux = std::iter::once((None, originaux.clone())).chain(
                projets
                    .into_iter()
                    .map(|p| (Some(p.clone()), originaux.join(&p))),
            );
            for (projet, dossier) in lieux {
                for (mois, fichier, _) in lister_les_mois(&dossier, &mut inventaire.echecs) {
                    let mut parties = vec![DOSSIER_DES_ORIGINAUX];
                    parties.extend(projet.as_deref());
                    parties.extend([mois.as_str(), fichier.as_str()]);
                    // Le document, le texte lu (ADR 0048) ou l'original.
                    let (e, quoi): (_, fn(&mut Trouve)) =
                        if let Some(e) = Emplacement::du_document(&parties) {
                            (e, |t| t.document = true)
                        } else if let Some(e) = Emplacement::du_texte(&parties) {
                            (e, |t| t.texte = true)
                        } else if let Some(e) = Emplacement::de_l_image_originale(&parties) {
                            (e, |t| t.originale = true)
                        } else {
                            continue;
                        };
                    quoi(
                        a_l_ecart
                            .entry((projet.clone(), mois, e.nom().to_owned()))
                            .or_default(),
                    );
                }
            }
        }

        let mut fiches: Vec<Fiche> = Vec::new();
        for ((projet, mois, nom), visible) in visibles.iter() {
            let mut fiche = self.fiche(projet.clone(), mois.clone(), nom.clone());
            if index.is_none() {
                fiche.signature = signature(visible);
            }
            // Le fichier trouvé, tel qu'il s'écrit — `.PNG` compris.
            fiche.visible = visible.clone();
            if index.is_none() {
                fiche.avec_document = fiche.document.is_file();
                fiche.avec_originale = fiche.originale.is_file();
                fiche.avec_texte = fiche.texte.is_file();
            }
            fiches.push(fiche);
        }
        for (cle, trouve) in a_l_ecart {
            if visibles.contains_key(&cle) {
                continue;
            }
            let (projet, mois, nom) = cle;
            let fiche = self.fiche(projet, mois, nom);
            if fiche.visible.exists() {
                continue;
            }
            fiches.push(Fiche {
                avec_document: trouve.document,
                avec_originale: trouve.originale,
                avec_texte: trouve.texte,
                ..fiche
            });
        }
        fiches.sort_by(|a, b| {
            b.mois
                .cmp(&a.mois)
                .then_with(|| {
                    instant_du_nom(&b.nom)
                        .is_some()
                        .cmp(&instant_du_nom(&a.nom).is_some())
                })
                .then_with(|| b.nom.cmp(&a.nom))
                .then_with(|| a.projet.cmp(&b.projet))
        });
        let total = fiches.len();
        for (n, mut fiche) in fiches.into_iter().enumerate() {
            if n % 128 == 0 {
                progression(n, total);
            }
            if index.is_some()
                && let Ok(f) = crate::catalogue::Fichiers::de(&self.racine, &fiche.visible)
            {
                fiche.cle = f.cle.clone();
                fiche.id = inventaire.registre.identite(&fiche.cle);
                if let Some(i) = index.as_mut() {
                    let r = i.mettre_a_jour(&f, aspect);
                    if let Some(s) = i.marques(&f.cle) {
                        fiche.signature = s.0[3].map(|(taille, s, ns)| {
                            (
                                taille,
                                std::time::UNIX_EPOCH.checked_add(std::time::Duration::new(s, ns)),
                            )
                        });
                        fiche.avec_originale = s.0[0].is_some();
                        fiche.avec_texte = s.0[1].is_some();
                        fiche.avec_document = s.0[2].is_some();
                    } else {
                        fiche.signature = signature(&fiche.visible);
                        fiche.avec_originale = fiche.originale.is_file();
                        fiche.avec_texte = fiche.texte.is_file();
                        fiche.avec_document = fiche.document.is_file();
                    }
                    fiche.annotations = r.types.len();
                    fiche.dimensions = r.dimensions;
                    fiche.provenance = r.provenance.clone();
                    fiche.empreinte = r.origine.clone();
                    fiche.texte_lu = match &r.texte {
                        Lecture::Lue(s) => TexteLu::Lu(s.clone()),
                        Lecture::Perimee => TexteLu::Perime,
                        Lecture::Echec => TexteLu::Illisible,
                        _ => TexteLu::Aucun,
                    };
                    if r.erreur && fiche.avec_document && r.origine.is_none() {
                        fiche.probleme = Some(tr().bibliotheque.document_illisible.to_owned());
                    }
                    fiche.releve = r;
                } else {
                    self.lire_la_fiche(&mut fiche);
                }
            } else {
                self.lire_la_fiche(&mut fiche);
            }
            if fiche.signature.is_some() {
                *inventaire
                    .par_projet
                    .entry(fiche.projet.clone())
                    .or_default() += 1;
                inventaire.en_attente += usize::from(fiche.texte_a_lire());
                inventaire.captures.push(fiche);
            } else {
                inventaire.orphelines.push(fiche);
            }
        }
        progression(total, total);
        if let Some(i) = index {
            inventaire.actualisees = i.changements;
            if persister && let Err(e) = i.enregistrer(&self.racine) {
                inventaire.echecs.push(e.to_string());
            }
        }
        inventaire
    }

    /// Les `n` captures les plus récentes qui ont leur image visible, dans l'ordre de
    /// [`Bibliotheque::inventaire`] — celles que montre le menu de l'icône (issue #61). Le
    /// menu la relit souvent : ni les documents, ni les mois plus anciens qu'il ne faut ne
    /// se lisent. Ce qui ne se lit pas est passé, comme un mois vide.
    pub fn dernieres(&self, n: usize) -> Vec<Recente> {
        let mois = self.dossiers_de_mois();
        let mut recentes = Vec::new();
        let mut i = 0;
        while i < mois.len() && recentes.len() < n {
            let ce_mois = mois[i].0.clone();
            let mut du_mois: Vec<((String, String), PathBuf)> = Vec::new();
            while i < mois.len() && mois[i].0 == ce_mois {
                let images = images_du_mois(&mois[i]);
                du_mois.extend(images.map(|(nom, chemin)| ((ce_mois.clone(), nom), chemin)));
                i += 1;
            }
            du_mois.sort_by(|(a, _), (b, _)| du_plus_recent(a, b));
            recentes.extend(
                du_mois
                    .into_iter()
                    .map(|((_, nom), visible)| Recente { nom, visible }),
            );
        }
        recentes.truncate(n);
        recentes
    }

    /// Combien de captures ont leur image visible, sans en lire aucune.
    pub fn nombre(&self) -> usize {
        let mois = self.dossiers_de_mois();
        mois.iter().map(|m| images_du_mois(m).count()).sum()
    }

    /// Les dossiers de mois de la racine et de chaque projet, du plus récent au plus ancien.
    fn dossiers_de_mois(&self) -> Vec<DossierDeMois> {
        let mut lieux = vec![(None, self.racine.clone())];
        lieux.extend(
            self.projets()
                .into_iter()
                .map(|p| (Some(p.clone()), self.racine.join(&p))),
        );
        let mut mois: Vec<DossierDeMois> = Vec::new();
        for (projet, dossier) in lieux {
            let Ok(contenu) = fs::read_dir(&dossier) else {
                continue;
            };
            for d in contenu.flatten() {
                if let Some(nom) = d.file_name().to_str()
                    && est_un_mois(nom)
                    && d.file_type().is_ok_and(|t| t.is_dir())
                {
                    mois.push((nom.to_owned(), projet.clone(), d.path()));
                }
            }
        }
        mois.sort_by(|a, b| b.0.cmp(&a.0));
        mois
    }

    /// La fiche d'une capture, d'après son nom : ses trois chemins, et rien de lu.
    fn fiche(&self, projet: Option<String>, mois: String, nom: String) -> Fiche {
        let mut fiche = Fiche {
            cle: String::new(),
            id: String::new(),
            releve: Default::default(),
            projet,
            mois,
            nom,
            visible: PathBuf::new(),
            document: PathBuf::new(),
            originale: PathBuf::new(),
            texte: PathBuf::new(),
            signature: None,
            avec_document: false,
            avec_originale: false,
            avec_texte: false,
            provenance: None,
            annotations: 0,
            dimensions: None,
            empreinte: None,
            texte_lu: TexteLu::Aucun,
            probleme: None,
        };
        let e = fiche
            .emplacement()
            .expect("un nom trouvé dans la bibliothèque s'y reconnaît");
        fiche.visible = sous(&self.racine, &e.image_visible());
        fiche.document = sous(&self.racine, &e.document());
        fiche.originale = sous(&self.racine, &e.image_originale());
        fiche.texte = sous(&self.racine, &e.texte());
        fiche
    }

    /// Ce que dit le document de la fiche, s'il est là, et le texte lu sur l'original qu'il
    /// désigne (ADR 0048).
    fn lire_la_fiche(&self, fiche: &mut Fiche) {
        if !fiche.avec_document {
            return;
        }
        let lu = fs::read_to_string(&fiche.document)
            .map_err(|e| e.to_string())
            .and_then(|json| Document::lire(&json).map_err(|e| e.to_string()));
        match lu {
            Ok(document) => {
                fiche.annotations = document.annotations.len();
                // Celles de ce qu'on voit : un rognage en ôte (ADR 0059).
                let gardee = document.zone_gardee();
                fiche.dimensions = Some((gardee.largeur, gardee.hauteur));
                fiche.provenance = document.provenance;
                if fiche.avec_texte {
                    fiche.texte_lu = texte_lu(&fiche.texte, &document.origine.sha256);
                }
                fiche.empreinte = Some(document.origine.sha256);
            }
            // L'erreur de lecture se présente déjà : « document illisible : … ».
            Err(e) => fiche.probleme = Some(e),
        }
    }

    /// Range la capture de `fiche` dans le projet `vers` — ou sans projet — en y déplaçant
    /// ses fichiers, sans changer leur nom (ADR 0045) ; rend sa nouvelle entrée.
    ///
    /// La panne gardée ici : **une capture coupée en deux**. L'original, le texte lu et le
    /// document partent d'abord, l'image visible en dernier — comme pour la corbeille (ADR 0014) :
    /// tant qu'elle n'a pas bougé, la capture est là où on la voit. Un échec remet en place
    /// ce qui a déjà bougé ; un nom déjà pris à l'arrivée refuse tout, avant de rien
    /// déplacer : le document désigne son original par son seul nom.
    pub fn deplacer(&self, fiche: &Fiche, vers: Option<&str>) -> Result<Entree, String> {
        let r = &self.racine;
        if r.join(".classement").is_dir() {
            let operation = || -> std::io::Result<Entree> {
                let f = crate::catalogue::Fichiers::de(r, &fiche.visible)?;
                let action = ccraft_coeur::classement::Modification {
                    projet: Some(vers.unwrap_or_default().into()),
                    ..Default::default()
                };
                let p = crate::catalogue::plan(r, &crate::catalogue::lire(r)?, &f, &action, true)?;
                let visible = crate::catalogue::appliquer(r, &p)?;
                Ok(Entree {
                    visible,
                    document: p
                        .destination
                        .map_or_else(|| fiche.document.clone(), |f| f.chemins[2].clone()),
                })
            };
            return operation().map_err(|_| tr().classement.conflit.to_owned());
        }
        self.deplacer_par(fiche, vers, &disque::renommer)
    }

    fn deplacer_par(
        &self,
        fiche: &Fiche,
        vers: Option<&str>,
        renommer: &dyn Fn(&Path, &Path) -> std::io::Result<()>,
    ) -> Result<Entree, String> {
        let b = &tr().bibliotheque;
        if vers.is_some_and(|p| !est_un_projet(p)) {
            return Err((b.nom_de_projet_refuse)(vers.unwrap_or_default()));
        }
        let arrivee = fiche
            .emplacement()
            .ok_or_else(|| (b.ne_se_deplace_pas)(&fiche.nom))?
            .dans_le_projet(vers);
        let a = |parties: Vec<String>| sous(&self.racine, &parties);
        let trajets = [
            (&fiche.originale, a(arrivee.image_originale())),
            // Le texte lu dit ce que les masques cachent (ADR 0048) : laissé derrière, il
            // resterait orphelin à l'ancienne place.
            (&fiche.texte, a(arrivee.texte())),
            (&fiche.document, a(arrivee.document())),
            // Le fichier trouvé, tel qu'il s'écrit — `.PNG` compris —, sous son nom.
            (
                &fiche.visible,
                a(arrivee.image_visible())
                    .with_file_name(fiche.visible.file_name().unwrap_or_default()),
            ),
        ];
        if trajets.iter().all(|(de, a)| *de == a) {
            return Ok(fiche.entree());
        }
        if let Some((_, pris)) = trajets
            .iter()
            .find(|(_, a)| fs::symlink_metadata(a).is_ok())
        {
            return Err((b.nom_deja_pris)(&pris.display().to_string()));
        }
        self.preparer_les_dossiers(&arrivee)?;
        let mut faits: Vec<(&Path, &Path)> = Vec::new();
        for (de, a) in &trajets {
            if fs::symlink_metadata(de).is_err() {
                continue;
            }
            if let Err(e) = renommer(de, a) {
                let echec = textes::deux_points(de.display(), e);
                // Ce qui a bougé revient, dans l'ordre inverse.
                let restes: Vec<String> = faits
                    .iter()
                    .rev()
                    .filter_map(|(de, a)| {
                        renommer(a, de)
                            .err()
                            .map(|e| textes::deux_points(a.display(), e))
                    })
                    .collect();
                return Err(if restes.is_empty() {
                    (b.deplacement_annule)(&echec)
                } else {
                    (b.deplacement_interrompu)(&echec, &restes.join(" ; "))
                });
            }
            faits.push((de.as_path(), a.as_path()));
        }
        Ok(Entree {
            visible: trajets[3].1.clone(),
            document: trajets[2].1.clone(),
        })
    }
}

/// Les projets sous `racine` : ses dossiers qui ne sont ni des mois ni cachés, dans l'ordre
/// de [`ordre_des_projets`]. Une racine qui ne se lit pas est notée dans `echecs`.
fn projets_sous(racine: &Path, echecs: &mut Vec<String>) -> Vec<String> {
    let dossiers = match fs::read_dir(racine) {
        Ok(d) => d,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(e) => {
            echecs.push(textes::deux_points(racine.display(), e));
            return Vec::new();
        }
    };
    let mut projets: Vec<String> = dossiers
        .flatten()
        .filter(|d| d.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|d| d.file_name().to_str().map(str::to_owned))
        .filter(|nom| est_un_projet(nom))
        .collect();
    projets.sort_by(|a, b| ordre_des_projets(a, b));
    projets
}

/// Ce que dit le fichier de texte `chemin` pour l'image d'origine d'empreinte `empreinte`.
/// Un fichier qui ne se lit pas est [`TexteLu::Illisible`] comme un fichier d'un autre
/// format : il ne fait rien trouver, et la lecture en tâche de fond ne le remplace pas.
fn texte_lu(chemin: &Path, empreinte: &str) -> TexteLu {
    match fs::read_to_string(chemin)
        .ok()
        .as_deref()
        .and_then(TexteDeCapture::lire)
    {
        Some(texte) if texte.vaut_pour(empreinte) => TexteLu::Lu(normaliser(texte.texte())),
        Some(_) => TexteLu::Perime,
        None => TexteLu::Illisible,
    }
}

// --- Le texte des captures (issue #63, ADR 0048) ----------------------------------------------

impl Bibliotheque {
    /// Les captures dont le texte est à lire ([`Fiche::texte_a_lire`]), de la plus récente à
    /// la plus ancienne : celle qu'on vient de prendre d'abord.
    pub fn a_lire(&self) -> Vec<Fiche> {
        self.inventaire()
            .captures
            .into_iter()
            .filter(Fiche::texte_a_lire)
            .collect()
    }
}

/// Lit par `moteur` le texte de l'image d'origine de `fiche`, et l'écrit à côté de son
/// document. Rend `false` quand la capture a changé pendant la lecture — un assemblage
/// enregistré, une mise à la corbeille : rien n'est écrit, et la passe suivante la reprend
/// telle qu'elle est devenue.
///
/// Les pannes gardées ici :
///
/// - **le texte d'une autre image** : seul l'original que désigne le document se lit, et le
///   texte dit l'empreinte des octets lus. Il ne s'écrit que si le document les désigne
///   encore une fois la lecture finie ;
/// - **un texte qui survit à sa capture** : il dit ce que les masques cachent. Une capture
///   jetée pendant la lecture a déjà perdu son original — la corbeille le prend d'abord
///   (ADR 0014) — : sans original, rien ne s'écrit.
pub fn lire_le_texte(
    fiche: &Fiche,
    moteur: &mut dyn FnMut(&ImageRvba) -> Result<ccraft_coeur::TexteReconnu, String>,
) -> Result<bool, String> {
    let document = lire_le_document(&fiche.document)?;
    let png = fs::read(&fiche.originale)
        .map_err(|e| textes::deux_points(fiche.originale.display(), e))?;
    document.origine.verifier(&png).map_err(|e| e.to_string())?;
    let image = decoder_png(&png).map_err(|e| e.to_string())?.image;
    let texte = TexteDeCapture::new(&document.origine.sha256, &moteur(&image)?)
        .expect("une empreinte vérifiée sur les octets de l'original en est une");
    let encore = fiche.originale.is_file()
        && lire_le_document(&fiche.document)
            .is_ok_and(|document| texte.vaut_pour(&document.origine.sha256));
    if !encore {
        return Ok(false);
    }
    ecrire(&fiche.texte, texte.ecrire().as_bytes())?;
    Ok(true)
}

fn lire_le_document(chemin: &Path) -> Result<Document, String> {
    let json = fs::read_to_string(chemin).map_err(|e| textes::deux_points(chemin.display(), e))?;
    Document::lire(&json).map_err(|e| e.to_string())
}

/// Les fichiers des dossiers de mois sous `racine` : `(mois, fichier, chemin)`. Ce qui
/// n'est ni un dossier de mois ni un fichier au nom lisible est ignoré ; un dossier qui ne
/// se lit pas est noté dans `echecs`.
fn lister_les_mois(racine: &Path, echecs: &mut Vec<String>) -> Vec<(String, String, PathBuf)> {
    let mut fichiers = Vec::new();
    let dossiers = match fs::read_dir(racine) {
        Ok(d) => d,
        Err(e) => {
            echecs.push(textes::deux_points(racine.display(), e));
            return fichiers;
        }
    };
    for dossier in dossiers.flatten() {
        let Some(mois) = dossier.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        if !est_un_mois(&mois) || !dossier.file_type().is_ok_and(|t| t.is_dir()) {
            continue;
        }
        match fs::read_dir(dossier.path()) {
            Ok(contenu) => {
                for entree in contenu.flatten() {
                    if let Some(fichier) = entree.file_name().to_str()
                        && entree.file_type().is_ok_and(|t| t.is_file())
                    {
                        fichiers.push((mois.clone(), fichier.to_owned(), entree.path()));
                    }
                }
            }
            Err(e) => echecs.push(format!("{} : {e}", dossier.path().display())),
        }
    }
    fichiers
}

/// Le mois d'un dossier, en toutes lettres dans la langue de l'interface : `2026-11` donne
/// `novembre 2026`.
pub fn mois_en_lettres(mois: &str) -> String {
    mois_en_lettres_en(mois, tr())
}

/// Le mois d'un dossier, en toutes lettres dans la langue de ces textes.
fn mois_en_lettres_en(mois: &str, textes: &Textes) -> String {
    match (
        mois.get(..4),
        mois.get(5..).and_then(|m| m.parse::<usize>().ok()),
    ) {
        (Some(annee), Some(m @ 1..=12)) => (textes.commun.mois_et_annee)(m, annee),
        _ => mois.to_owned(),
    }
}

/// Le texte d'une recherche, ou de ce qu'on y cherche : en minuscules, sans accents —
/// « ecran » trouve « Écran », « releve » trouve « Relevé ».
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
            c => sortie.push(c),
        }
    }
    sortie
}

/// Une capture répond à une recherche si chacun de ses mots se trouve dans son nom — date,
/// heure, application —, son projet, son mois en lettres, sa provenance — application,
/// titre de la fenêtre —, ou le texte lu dans son image d'origine (spécification, § 4.1 ;
/// ADR 0048). Ce texte comprend ce que les masques cachent : la recherche trouve une capture
/// par un mot masqué, et ne le montre pas.
///
/// Le mois s'y écrit dans toutes les langues de l'application, pas seulement celle de
/// l'interface : « novembre » trouve encore la capture après qu'on est passé à l'anglais.
#[cfg(test)]
pub fn correspond(fiche: &Fiche, recherche: &str) -> bool {
    let mots: Vec<String> = normaliser(recherche)
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    if mots.is_empty() {
        return true;
    }
    let mut botte = vec![fiche.nom.clone()];
    botte.extend(fiche.projet.clone());
    botte.extend(
        Langue::TOUTES
            .iter()
            .map(|l| mois_en_lettres_en(&fiche.mois, l.textes())),
    );
    if let Some(p) = &fiche.provenance {
        botte.extend(p.application.clone());
        botte.extend(p.fenetre.clone());
    }
    let botte = normaliser(&botte.join("\n"));
    let texte = match &fiche.texte_lu {
        TexteLu::Lu(texte) => texte.as_str(),
        TexteLu::Aucun | TexteLu::Perime | TexteLu::Illisible => "",
    };
    mots.iter()
        .all(|mot| botte.contains(mot.as_str()) || texte.contains(mot.as_str()))
}

/// Où va un fichier qu'on jette.
pub trait Corbeille {
    fn jeter(&self, chemin: &Path) -> Result<(), String>;
}

/// La corbeille du système : celle du Finder, de l'Explorateur, ou celle de freedesktop.org
/// sous Linux. Sous macOS, par `NSFileManager` plutôt qu'en pilotant le Finder : sans
/// autorisation de plus à demander — ADR 0014.
pub struct CorbeilleDuSysteme;

impl Corbeille for CorbeilleDuSysteme {
    fn jeter(&self, chemin: &Path) -> Result<(), String> {
        #[allow(unused_mut)]
        let mut contexte = trash::TrashContext::default();
        #[cfg(target_os = "macos")]
        {
            use trash::macos::{DeleteMethod, TrashContextExtMacos};
            contexte.set_delete_method(DeleteMethod::NsFileManager);
        }
        contexte
            .delete(chemin)
            .map_err(|e| textes::deux_points(chemin.display(), e))
    }
}

/// Met une capture à la corbeille — ADR 0014 : l'image d'origine, puis le texte qu'on y a
/// lu (ADR 0048), puis le document, puis l'image visible, chacun repris par son nom, et l'on
/// s'arrête au premier échec.
///
/// La panne gardée ici : **un original qui reste sans qu'on le voie**. L'image visible part
/// en dernier : tant qu'elle est là, la capture reste dans la bibliothèque, et une
/// suppression interrompue se voit et se reprend. Dans l'ordre inverse, un échec laisserait
/// dans le dossier caché ce que les masques cachent, et plus rien ne le montrerait. Le texte
/// le dit aussi, en lettres : il part avec l'original, avant le document.
pub fn jeter(fiche: &Fiche, corbeille: &dyn Corbeille) -> Result<(), String> {
    for chemin in [
        &fiche.originale,
        &fiche.texte,
        &fiche.document,
        &fiche.visible,
    ] {
        if fs::symlink_metadata(chemin).is_ok() {
            corbeille.jeter(chemin)?;
        }
    }
    Ok(())
}

/// Récrit l'image visible d'une capture qui l'a perdue : le document rendu sur son
/// original — la même image que [`sortie`] —, ou, sans document, l'original tel quel, qui
/// n'a alors aucune annotation à porter.
///
/// Elle porte le filigrane `tampon` — celui de l'enregistrement —, comme toute image visible.
pub fn restaurer(fiche: &Fiche, tampon: &Tampon) -> Result<(), String> {
    if fiche.visible.exists() {
        return Ok(());
    }
    if let Some(dossier) = fiche.visible.parent() {
        fs::create_dir_all(dossier).map_err(|e| textes::deux_points(dossier.display(), e))?;
    }
    if fiche.document.is_file() {
        sortie(&fiche.entree(), tampon).map(|_| ())
    } else if fiche.originale.is_file() {
        let png = fs::read(&fiche.originale)
            .map_err(|e| textes::deux_points(fiche.originale.display(), e))?;
        let png = if tampon.change_l_image() {
            let originale = decoder_png(&png).map_err(|e| e.to_string())?.image;
            encoder_png(&tampon.poser(&originale)?).map_err(|e| e.to_string())?
        } else {
            png
        };
        ecrire(&fiche.visible, &png)
    } else {
        Err(textes::deux_points(
            &fiche.nom,
            tr().bibliotheque.ni_document_ni_original,
        ))
    }
}

/// Ce qui sort d'une capture de la bibliothèque : avec son document, l'image qu'il rend
/// ([`sortie`]) ; sans document — une image renommée, ou rangée par d'autres —, l'image
/// visible telle qu'elle est, puisqu'il n'existe rien d'autre qu'elle. Elle n'est alors pas
/// réécrite, et rien ne dit si elle porte déjà un filigrane : la copie pose le sien
/// par-dessus, comme sur toute image.
pub fn sortie_de(fiche: &Fiche, tampon: &Tampon) -> Result<Sortie, String> {
    sortie_de_l_entree(&fiche.entree(), tampon)
}

/// [`sortie_de`], pour une capture connue par son entrée : une capture récente du menu de
/// l'icône, une capture qui vient d'être rangée.
pub fn sortie_de_l_entree(entree: &Entree, tampon: &Tampon) -> Result<Sortie, String> {
    if entree.document.is_file() {
        return sortie(entree, tampon);
    }
    let png =
        fs::read(&entree.visible).map_err(|e| textes::deux_points(entree.visible.display(), e))?;
    let image = decoder_png(&png).map_err(|e| e.to_string())?.image;
    Ok(Sortie {
        source: Source::Image(image.clone()),
        image,
        tampon: Tampon::AUCUN,
        fichier: entree.visible.clone(),
        png,
    })
}

/// Le PNG qu'un mode opératoire exporte d'une capture (issue #67) : l'image que montre la
/// bibliothèque — son document rendu, avec le filigrane `tampon`, celui de l'enregistrement ;
/// sans document, l'image visible telle qu'elle est. Jamais l'image d'origine, et rien n'est
/// réécrit dans la bibliothèque : l'export se fait hors du fil de l'interface, qui peut
/// réécrire l'image visible au même moment.
pub fn png_a_exporter(
    entree: &Entree,
    tampon: &Tampon,
    configuration: Option<&configuration::Partage>,
) -> Result<Vec<u8>, String> {
    if entree.document.is_file() {
        let sortie = rendre(&entree.document, &entree.visible, tampon)?;
        if let Some(c) = configuration {
            crate::appli::partage::verifier_sortie(c, sortie.document(), &sortie.image)?;
        }
        return Ok(sortie.png);
    }
    let png =
        fs::read(&entree.visible).map_err(|e| textes::deux_points(entree.visible.display(), e))?;
    if let Some(c) = configuration
        && c.profils().controle_requis()
    {
        let image = decoder_png(&png).map_err(|e| e.to_string())?.image;
        crate::appli::partage::verifier_sortie(c, None, &image)?;
    }
    Ok(png)
}

/// L'entrée d'une image visible de la bibliothèque : elle, et le document qui lui revient,
/// qu'il existe ou non. Une image rangée ailleurs n'a pas de document.
pub fn entree_de_l_image(visible: &Path) -> Entree {
    let possibles = documents_possibles(visible);
    let document = possibles
        .iter()
        .find(|d| d.is_file())
        .or(possibles.first())
        .cloned();
    Entree {
        visible: visible.to_path_buf(),
        document: document.unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fichiers;
    use crate::textes::{en, fr};
    use ccraft_coeur::{
        Annotation, Couleur, GenreMasque, RectPx, ZoneMasque, aplatir, decoder_png,
    };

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
            zone: ZoneMasque::Rectangle(RectPx {
                x: 2,
                y: 2,
                largeur: 10,
                hauteur: 6,
            }),
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        }
    }

    /// Une illustration dont les formes n'ont pas été relues peut encore montrer la donnée
    /// qu'elle devait remplacer. L'éditeur la retient sous tous les profils ; une carte aussi.
    #[test]
    fn une_illustration_a_revoir_ne_sort_d_aucune_carte() {
        let racine = dossier("illustration-a-revoir");
        let entree = Bibliotheque::a(racine.clone())
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        let mut document =
            Document::lire(&fs::read_to_string(&entree.document).unwrap()).unwrap();
        document.illustration = Some(ccraft_coeur::illustration::Illustration::default());
        fs::write(&entree.document, document.ecrire()).unwrap();
        let partage = configuration::Partage::depuis(Ok(racine.join("reglages.json")));
        assert!(!partage.profils().controle_requis());
        let sortie = sortie(&entree, &Tampon::AUCUN).unwrap();
        let revoir = Err(tr().illustration.revoir.to_owned());
        assert_eq!(sortie.verifier(&partage), revoir);
        assert_eq!(sortie.verifier_le_glisser(&partage), revoir);
        let ctx = eframe::egui::Context::default();
        assert_eq!(sortie.copier_controlee(&ctx, &partage).map(drop), revoir);
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn une_capture_se_range_avec_sa_provenance_et_son_original_a_l_ecart() {
        let racine = dossier("ranger");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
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
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        let b = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        assert_ne!(a.visible, b.visible);
        assert!(b.visible.ends_with("2026-11-19 14.02.11 Safari 2.png"));
        assert!(a.visible.is_file() && b.visible.is_file());
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn un_controle_obligatoire_couvre_la_copie_le_glisser_et_le_guide() {
        let racine = dossier("controle-obligatoire");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        let sortie = sortie(&entree, &Tampon::AUCUN).unwrap();
        let c = configuration::Partage::depuis(Ok(racine.join("reglages.json")));
        let mut reglage = ccraft_coeur::Configuration::default();
        reglage.profils.liste[2].partage.lecture = true;
        c.appliquer(reglage.clone()).unwrap();
        assert!(sortie.verifier_le_glisser(&c).is_err());
        assert!(sortie.verifier(&c).is_err());
        assert!(
            sortie
                .copier_controlee(&eframe::egui::Context::default(), &c)
                .is_err()
        );
        assert!(png_a_exporter(&entree, &Tampon::AUCUN, Some(&c)).is_err());
        reglage.profils.actif = 0;
        c.appliquer(reglage).unwrap();
        assert!(sortie.verifier_le_glisser(&c).is_ok());
        assert_eq!(
            png_a_exporter(&entree, &Tampon::AUCUN, Some(&c)).unwrap(),
            sortie.png
        );
        std::fs::remove_dir_all(&racine).unwrap();
    }

    /// La garde de ce qui sort. Un masque enregistré dans le document doit se retrouver
    /// dans l'image que la vignette montre, copie et glisse — et dans le fichier glissé,
    /// même si celui-ci n'a pas été réécrit.
    #[test]
    fn ce_qui_sort_est_l_image_aplatie_jamais_l_original() {
        let racine = dossier("sortie");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();

        // Un masque ajouté au document seul : le fichier visible montre encore l'original.
        let mut document = Document::lire(&fs::read_to_string(&entree.document).unwrap()).unwrap();
        document.annotations.push(masque());
        fs::write(&entree.document, document.ecrire()).unwrap();

        let sortie = sortie(&entree, &Tampon::AUCUN).unwrap();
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
        assert_eq!(
            decoder_png(&sortie.png).unwrap().image,
            attendue,
            "le PNG copié n'est pas l'image aplatie"
        );
        let _ = fs::remove_dir_all(&racine);
    }

    /// La garde de l'épingle (issue #36, exigence 2) : quel que soit le fichier qu'on
    /// épingle — l'image visible, le document, ou l'original rangé à l'écart —, l'épingle
    /// montre l'image aplatie, masque compris. Hors de la bibliothèque, un original posé à
    /// côté de son document ne se montre pas davantage, et rien ne prend l'original pour le
    /// fichier de l'image rendue.
    #[test]
    fn une_epingle_ne_montre_jamais_l_original() {
        let racine = dossier("epingle");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        ajouter_un_masque(&entree);
        let originale = racine.join(".originaux/2026-11/2026-11-19 14.02.11 Safari.png");
        let document = Document::lire(&fs::read_to_string(&entree.document).unwrap()).unwrap();
        let attendue = aplatir(&document, &fs::read(&originale).unwrap())
            .unwrap()
            .image;
        assert_eq!(attendue.pixel(5, 5), [0, 0, 0, 255]);
        for chemin in [&originale, &entree.visible, &entree.document] {
            let (sortie, annote) = a_epingler(chemin, &Tampon::AUCUN).unwrap();
            assert_eq!(
                sortie.image,
                attendue,
                "{} montre l'original",
                chemin.display()
            );
            assert_eq!(annote.as_ref(), Some(&entree.document));
        }

        // Ailleurs : `plan.png` et le document `plan.json` qui le désigne.
        let ailleurs = racine.join("ailleurs");
        fs::create_dir_all(&ailleurs).unwrap();
        let png = encoder_png(&capture()).unwrap();
        fs::write(ailleurs.join("plan.png"), &png).unwrap();
        let (mut plan, _) = Document::nouveau("plan.png", &png).unwrap();
        plan.annotations.push(masque());
        fs::write(ailleurs.join("plan.json"), plan.ecrire()).unwrap();
        for nom in ["plan.png", "plan.json"] {
            let (sortie, annote) = a_epingler(&ailleurs.join(nom), &Tampon::AUCUN).unwrap();
            assert_eq!(sortie.image, attendue, "{nom} montre l'original");
            assert_eq!(annote, Some(ailleurs.join("plan.json")));
            assert_ne!(sortie.fichier, ailleurs.join("plan.png"));
            assert!(!sortie.fichier.exists(), "{}", sortie.fichier.display());
        }
        assert!(!ailleurs.join("plan.png.png").exists(), "rien ne s'écrit");

        // Une image qu'aucun document ne désigne se montre telle qu'elle est.
        fs::write(ailleurs.join("autre.png"), &png).unwrap();
        let (sortie, annote) = a_epingler(&ailleurs.join("autre.png"), &Tampon::AUCUN).unwrap();
        assert_eq!(sortie.image, capture());
        assert_eq!(
            annote,
            Some(ailleurs.join("autre.png")),
            "Annoter ouvre l'image"
        );
        // L'extension se lit sans égard à la casse, comme Windows et macOS nomment.
        fs::write(ailleurs.join("MAJ.PNG"), &png).unwrap();
        let (sortie, _) = a_epingler(&ailleurs.join("MAJ.PNG"), &Tampon::AUCUN).unwrap();
        assert_eq!(sortie.image, capture());
        // Un `.json` qui ne la désigne pas ne la masque pas : `plan.json` désigne `plan.png`.
        fs::copy(ailleurs.join("plan.json"), ailleurs.join("autre.json")).unwrap();
        let (sortie, _) = a_epingler(&ailleurs.join("autre.png"), &Tampon::AUCUN).unwrap();
        assert_eq!(sortie.image, capture());

        let Err(erreur) = a_epingler(&ailleurs.join("photo.jpg"), &Tampon::AUCUN) else {
            panic!("une photo JPEG s'est épinglée");
        };
        assert!(erreur.contains("photo.jpg"), "{erreur}");
        let _ = fs::remove_dir_all(&racine);
    }

    /// L'éditeur ouvert sur une capture de la bibliothèque : enregistrer met à jour
    /// l'image visible avant le document.
    #[test]
    fn enregistrer_dans_l_editeur_met_a_jour_l_image_visible() {
        let racine = dossier("editeur");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();

        // Ouvrir l'image visible rouvre son document, pas une image quelconque.
        let mut ouvert = fichiers::ouvrir(&entree.visible).unwrap();
        assert_eq!(ouvert.chemin.as_deref(), Some(entree.document.as_path()));
        assert_eq!(ouvert.visible.as_deref(), Some(entree.visible.as_path()));
        assert_eq!(ouvert.document.provenance, Some(provenance()));

        let mut document = ouvert.document.clone();
        document.annotations.push(masque());
        fichiers::enregistrer(&mut ouvert, &document, &Tampon::AUCUN).unwrap();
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

    // --- La densité et la réduction à 1× (issue #31) -----------------------------------

    /// La capture d'un écran Rétina.
    fn capture_retina() -> ImageRvba {
        capture().avec_densite(ccraft_coeur::Densite::depuis_ppp(144.0))
    }

    fn a_1x(tampon: Tampon) -> Tampon {
        tampon.a_1x(Some(72.0))
    }

    /// Sans réduction, la densité de la capture est dans l'original et dans l'image
    /// visible : une application qui la lit affiche l'image à sa taille d'écran.
    #[test]
    fn la_densite_de_la_capture_passe_a_l_original_et_a_l_image_visible() {
        let racine = dossier("densite");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture_retina(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        let originale = racine.join(".originaux/2026-11/2026-11-19 14.02.11 Safari.png");
        for chemin in [&entree.visible, &originale] {
            let lue = lire_png(chemin);
            assert_eq!(
                lue.densite(),
                capture_retina().densite(),
                "{}",
                chemin.display()
            );
            assert_eq!(lue.largeur(), 30);
        }
        let _ = fs::remove_dir_all(&racine);
    }

    /// Réduite à 1×, l'image qui sort a deux fois moins de pixels de côté, et l'original
    /// les garde tous : retirer la réduction, c'est changer de réglage, pas reprendre la
    /// capture (ADR 0028).
    #[test]
    fn reduite_a_1x_l_image_visible_rapetisse_et_l_original_reste_entier() {
        let racine = dossier("a-1x");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let tampon = a_1x(Tampon::AUCUN);
        let entree = bibliotheque
            .ranger(&capture_retina(), quand(), provenance(), &tampon)
            .unwrap();
        let visible = lire_png(&entree.visible);
        assert_eq!((visible.largeur(), visible.hauteur()), (15, 10));
        assert_eq!(visible.densite(), None);
        let originale = lire_png(&racine.join(".originaux/2026-11/2026-11-19 14.02.11 Safari.png"));
        assert_eq!(originale, capture_retina());

        // Sa sortie, et sa copie, sont réduites de même ; sans la réduction, la copie a
        // tous ses pixels.
        let sortie = sortie(&entree, &tampon).unwrap();
        assert_eq!(sortie.image, visible);
        let (copiee, _) = sortie.pour_la_copie(&tampon).unwrap();
        assert_eq!(copiee, visible);
        let (entiere, png) = sortie.pour_la_copie(&Tampon::AUCUN).unwrap();
        assert_eq!(entiere.largeur(), 30);
        assert_eq!(
            png, None,
            "l'image visible réduite ne sert pas à une copie entière"
        );

        // Le réglage retiré, l'image visible reprend tous ses pixels à sa sortie suivante.
        sortie_sans_reduction(&entree);
        assert_eq!(lire_png(&entree.visible).largeur(), 30);
        let _ = fs::remove_dir_all(&racine);
    }

    fn sortie_sans_reduction(entree: &Entree) {
        sortie(entree, &Tampon::AUCUN).unwrap();
    }

    /// Le filigrane se pose sur la capture entière, puis l'ensemble est réduit : réduite
    /// d'abord, la capture recevrait un filigrane deux fois plus grand.
    #[test]
    fn le_filigrane_se_pose_avant_la_reduction() {
        let tampon = a_1x(filigrane("Confidentiel"));
        let attendue = ccraft_coeur::ramener_a_1x(
            &filigrane("Confidentiel").poser(&capture_retina()).unwrap(),
            72.0,
        );
        assert_eq!(tampon.poser(&capture_retina()).unwrap(), attendue);
        assert!(!tampon.meme_image(&filigrane("Confidentiel")));
        assert!(tampon.change_l_image() && a_1x(Tampon::AUCUN).change_l_image());
        assert!(!Tampon::AUCUN.change_l_image());
    }

    /// Une capture restaurée depuis son seul original sort, elle aussi, réduite.
    #[test]
    fn une_capture_restauree_sans_document_est_reduite_aussi() {
        let racine = dossier("restaurer-a-1x");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture_retina(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        fs::remove_file(&entree.visible).unwrap();
        fs::remove_file(&entree.document).unwrap();
        let orpheline = bibliotheque.inventaire().orphelines.remove(0);
        assert!(!orpheline.avec_document && orpheline.avec_originale);
        restaurer(&orpheline, &a_1x(Tampon::AUCUN)).unwrap();
        assert_eq!(lire_png(&entree.visible).largeur(), 15);
        let _ = fs::remove_dir_all(&racine);
    }

    // --- Le filigrane (issue #21) -----------------------------------------------------

    /// Un filigrane à demi transparent, en mosaïque : il couvre toute la petite capture, et
    /// posé deux fois, il ne donne pas la même image que posé une fois.
    fn filigrane(texte: &str) -> Tampon {
        let dessin = ccraft_coeur::Filigrane {
            texte: texte.into(),
            opacite: 50,
            lisere: None,
            hauteur: ccraft_coeur::Hauteur::Fixe { pixels: 8.0 },
            disposition: ccraft_coeur::Disposition::Mosaique { ecart: 0.0 },
            ..ccraft_coeur::Filigrane::default()
        };
        Tampon::avec_filigrane(std::sync::Arc::new(dessin.preparer().unwrap()))
    }

    fn lire_png(chemin: &Path) -> ImageRvba {
        decoder_png(&fs::read(chemin).unwrap()).unwrap().image
    }

    /// Le filigrane de l'enregistrement est sur l'image visible, et nulle part ailleurs :
    /// l'original et le document restent ce qu'ils étaient — retirer le filigrane, c'est
    /// changer de réglage, pas retoucher des captures.
    #[test]
    fn le_filigrane_est_sur_l_image_visible_jamais_dans_l_original_ni_le_document() {
        let racine = dossier("filigrane-visible");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let tampon = filigrane("Confidentiel");
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &tampon)
            .unwrap();
        let attendue = tampon.poser(&capture()).unwrap();
        assert_ne!(
            attendue,
            capture(),
            "le filigrane ne change rien : test sans objet"
        );
        assert_eq!(lire_png(&entree.visible), attendue);

        let originale = racine.join(".originaux/2026-11/2026-11-19 14.02.11 Safari.png");
        assert_eq!(
            lire_png(&originale),
            capture(),
            "l'original porte le filigrane"
        );
        let json = fs::read_to_string(&entree.document).unwrap();
        assert!(
            !json.contains("Confidentiel"),
            "le document parle du filigrane"
        );
        assert!(Document::lire(&json).unwrap().annotations.is_empty());

        // L'éditeur enregistre : l'image visible est l'aplatie plus le filigrane, une fois.
        let mut ouvert = fichiers::ouvrir(&entree.visible).unwrap();
        let mut document = ouvert.document.clone();
        document.annotations.push(masque());
        fichiers::enregistrer(&mut ouvert, &document, &tampon).unwrap();
        let aplatie = aplatir(&document, &fs::read(&originale).unwrap())
            .unwrap()
            .image;
        assert_eq!(lire_png(&entree.visible), tampon.poser(&aplatie).unwrap());
        assert_eq!(lire_png(&originale), capture());
        let _ = fs::remove_dir_all(&racine);
    }

    /// La garde de l'empilement : la copie part toujours de l'image aplatie. Partie de
    /// l'image visible, qui porte déjà le filigrane de l'enregistrement, elle en porterait
    /// deux — l'un sur l'autre, plus opaques, ou décalés si les réglages diffèrent.
    #[test]
    fn la_copie_ne_porte_jamais_deux_filigranes() {
        let racine = dossier("filigrane-copie");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let enregistrement = filigrane("Confidentiel");
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &enregistrement)
            .unwrap();
        let sortie = sortie(&entree, &enregistrement).unwrap();
        let une_fois = enregistrement.poser(&capture()).unwrap();
        assert_ne!(
            enregistrement.poser(&une_fois).unwrap(),
            une_fois,
            "posé deux fois, le filigrane ne se distingue pas : test sans objet"
        );

        // Le même filigrane aux deux sorties : la copie reprend l'image visible, octets
        // compris.
        let (copiee, png) = sortie.pour_la_copie(&enregistrement).unwrap();
        assert_eq!(copiee, une_fois);
        assert_eq!(png, Some(sortie.png.as_slice()));

        // Un autre filigrane à la copie : posé sur l'aplatie, pas sur l'image visible.
        let copie = filigrane("Brouillon");
        let (copiee, png) = sortie.pour_la_copie(&copie).unwrap();
        assert_eq!(
            copiee,
            copie.poser(&capture()).unwrap(),
            "filigranes empilés"
        );
        assert_eq!(png, None);

        // Aucun filigrane à la copie : l'image aplatie, sans celui de l'enregistrement.
        let (copiee, _) = sortie.pour_la_copie(&Tampon::AUCUN).unwrap();
        assert_eq!(copiee, capture());
        let _ = fs::remove_dir_all(&racine);
    }

    /// Une capture encadrée porte le filigrane sur la capture, sous le cadre (ADR 0020) :
    /// l'image visible comme la copie qui en porte un autre. Posé sur l'image encadrée, il
    /// remplirait la marge transparente autour d'elle.
    #[test]
    fn une_capture_encadree_porte_le_filigrane_sous_son_cadre() {
        let racine = dossier("filigrane-cadre");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        let json = fs::read_to_string(&entree.document).unwrap();
        let mut document = Document::lire(&json).unwrap();
        let cadre = ccraft_coeur::Cadre {
            marge: 6,
            ..ccraft_coeur::Cadre::default()
        };
        let emprise = cadre.emprise(30, 20);
        document.cadre = Some(cadre);
        fs::write(&entree.document, document.ecrire()).unwrap();

        let hors_de_la_capture = |image: &ImageRvba| {
            (0..image.hauteur())
                .flat_map(|y| (0..image.largeur()).map(move |x| (x, y)))
                .filter(|&(x, y)| {
                    !(emprise.x..emprise.x + 30).contains(&x)
                        || !(emprise.y..emprise.y + 20).contains(&y)
                })
                .map(|(x, y)| image.pixel(x, y))
                .collect::<Vec<_>>()
        };
        let enregistrement = filigrane("Confidentiel");
        let sortie = sortie(&entree, &enregistrement).unwrap();
        let (copiee, _) = sortie.pour_la_copie(&filigrane("Brouillon")).unwrap();
        let (nue, _) = sortie.pour_la_copie(&Tampon::AUCUN).unwrap();
        for (quoi, image) in [
            ("l'image visible", lire_png(&entree.visible)),
            ("la copie", copiee),
        ] {
            assert_eq!(
                (image.largeur(), image.hauteur()),
                (emprise.largeur, emprise.hauteur)
            );
            assert_ne!(image, nue, "{quoi} : pas de filigrane, test sans objet");
            assert!(
                hors_de_la_capture(&image)
                    .iter()
                    .all(|p| *p == [0, 0, 0, 0]),
                "{quoi} : le filigrane déborde sur le cadre"
            );
        }
        let _ = fs::remove_dir_all(&racine);
    }

    /// Un réglage changé ne laisse pas une image visible d'avant : la prochaine sortie la
    /// réécrit — c'est elle que le glisser-déposer emporte.
    #[test]
    fn un_autre_filigrane_reecrit_l_image_visible() {
        let racine = dossier("filigrane-change");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let ancien = filigrane("Confidentiel");
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &ancien)
            .unwrap();
        let nouveau = filigrane("Brouillon");
        sortie(&entree, &nouveau).unwrap();
        assert_eq!(
            lire_png(&entree.visible),
            nouveau.poser(&capture()).unwrap()
        );
        sortie(&entree, &Tampon::AUCUN).unwrap();
        assert_eq!(lire_png(&entree.visible), capture());
        let _ = fs::remove_dir_all(&racine);
    }

    /// Une configuration illisible : l'image sort sans filigrane, et le message le dit.
    #[test]
    fn une_configuration_illisible_se_dit_a_chaque_sortie() {
        let racine = dossier("filigrane-inconnu");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let inconnu = Tampon::inconnu("la configuration est illisible — version 9".into());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &inconnu)
            .unwrap();
        assert_eq!(lire_png(&entree.visible), capture());
        let sortie = sortie(&entree, &inconnu).unwrap();
        let (copiee, _) = sortie.pour_la_copie(&inconnu).unwrap();
        assert_eq!(copiee, capture());
        let message = configuration::avec_note("Copiée", &inconnu, " : colle-la où tu veux");
        assert!(
            message.contains("sans filigrane") && message.contains("version 9"),
            "{message}"
        );
        assert!(inconnu.alerte());
        let _ = fs::remove_dir_all(&racine);
    }

    // --- Le gestionnaire (issue #10) ---------------------------------------------------

    fn le(jour: u8, heure: u8) -> Horodatage {
        Horodatage::new(2026, 11, jour, heure, 0, 0).unwrap()
    }

    fn provenance_de(application: &str, fenetre: Option<&str>) -> Provenance {
        Provenance {
            date: "2026-11-19T14:02:11+01:00".into(),
            application: Some(application.into()),
            fenetre: fenetre.map(str::to_owned),
        }
    }

    fn ajouter_un_masque(entree: &Entree) {
        let mut document = Document::lire(&fs::read_to_string(&entree.document).unwrap()).unwrap();
        document.annotations.push(masque());
        fs::write(&entree.document, document.ecrire()).unwrap();
    }

    #[test]
    fn la_bibliotheque_se_relit_sur_le_disque_de_la_plus_recente_a_la_plus_ancienne() {
        let racine = dossier("inventaire");
        let bibliotheque = Bibliotheque::a(racine.clone());
        assert_eq!(
            bibliotheque.inventaire(),
            Inventaire::default(),
            "une bibliothèque qui n'existe pas encore est vide"
        );
        let a = bibliotheque
            .ranger(
                &capture(),
                le(3, 9),
                provenance_de("Safari", Some("Relevé")),
                &Tampon::AUCUN,
            )
            .unwrap();
        let b = bibliotheque
            .ranger(
                &capture(),
                le(19, 14),
                provenance_de("Teams", None),
                &Tampon::AUCUN,
            )
            .unwrap();
        let c = bibliotheque
            .ranger(
                &capture(),
                Horodatage::new(2026, 12, 1, 8, 0, 0).unwrap(),
                provenance_de("Mail", None),
                &Tampon::AUCUN,
            )
            .unwrap();
        ajouter_un_masque(&b);
        // Ce qui n'est pas rangé ainsi n'y entre pas.
        fs::write(racine.join("perdue.png"), b"x").unwrap();
        fs::create_dir_all(racine.join("Bureau")).unwrap();
        fs::write(racine.join("Bureau/autre.png"), b"x").unwrap();
        fs::write(racine.join("2026-11/notes.txt"), b"x").unwrap();
        fs::write(racine.join("2026-11/.cachee.png"), b"x").unwrap();
        // Une image renommée à la main : sans date dans son nom, au bout de son mois.
        let renommee = racine.join("2026-11/zut.png");
        fs::write(&renommee, encoder_png(&capture()).unwrap()).unwrap();

        let inventaire = bibliotheque.inventaire();
        let visibles: Vec<_> = inventaire.captures.iter().map(|f| &f.visible).collect();
        assert_eq!(visibles, [&c.visible, &b.visible, &a.visible, &renommee]);
        assert!(!inventaire.captures[3].avec_document);
        assert!(inventaire.orphelines.is_empty() && inventaire.echecs.is_empty());
        let fiche_a = &inventaire.captures[2];
        assert_eq!(fiche_a.mois, "2026-11");
        assert_eq!(fiche_a.nom, "2026-11-03 09.00.00 Safari");
        assert_eq!(fiche_a.document, a.document);
        assert!(fiche_a.avec_document && fiche_a.avec_originale);
        assert_eq!(
            fiche_a.provenance,
            Some(provenance_de("Safari", Some("Relevé")))
        );
        assert_eq!(fiche_a.dimensions, Some((30, 20)));
        assert_eq!(fiche_a.annotations, 0);
        assert_eq!(inventaire.captures[1].annotations, 1);
        assert!(fiche_a.signature.is_some());
        // Recadrée, une capture a la taille de ce qu'on en voit (ADR 0059).
        let mut document = Document::lire(&fs::read_to_string(&a.document).unwrap()).unwrap();
        document.rognage = Some(ccraft_coeur::RectPx {
            x: 4,
            y: 5,
            largeur: 12,
            hauteur: 8,
        });
        fs::write(&a.document, document.ecrire()).unwrap();
        assert_eq!(
            bibliotheque.inventaire().captures[2].dimensions,
            Some((12, 8))
        );
        let _ = fs::remove_dir_all(&racine);
    }

    /// Le menu de l'icône (issue #61) : ses dernières captures sont les premières de
    /// l'inventaire, dans son ordre — d'un mois à l'autre, l'image renommée au bout du sien —,
    /// sans les orphelines ni ce qui n'est pas rangé ainsi.
    #[test]
    fn les_dernieres_captures_sont_les_premieres_de_l_inventaire() {
        let racine = dossier("dernieres");
        let bibliotheque = Bibliotheque::a(racine.clone());
        assert!(bibliotheque.dernieres(5).is_empty());
        // Trois mois, rangés dans le désordre.
        for (mois, jour, heure, application) in [
            (11, 3, 9, "Safari"),
            (12, 1, 8, "Mail"),
            (10, 30, 17, "Code"),
            (11, 19, 14, "Teams"),
            (12, 1, 7, "Notes"),
            (10, 2, 6, "Finder"),
        ] {
            bibliotheque
                .ranger(
                    &capture(),
                    Horodatage::new(2026, mois, jour, heure, 0, 0).unwrap(),
                    provenance_de(application, None),
                    &Tampon::AUCUN,
                )
                .unwrap();
        }
        let renommee = racine.join("2026-11/zut.png");
        fs::write(&renommee, encoder_png(&capture()).unwrap()).unwrap();
        // La plus récente de toutes, mais son image visible a été effacée hors de l'outil.
        let orpheline = bibliotheque
            .ranger(
                &capture(),
                Horodatage::new(2026, 12, 2, 10, 0, 0).unwrap(),
                provenance_de("Perdue", None),
                &Tampon::AUCUN,
            )
            .unwrap();
        fs::remove_file(&orpheline.visible).unwrap();
        fs::create_dir_all(racine.join("Bureau")).unwrap();
        fs::write(racine.join("Bureau/autre.png"), b"x").unwrap();
        fs::write(racine.join("2026-12/notes.txt"), b"x").unwrap();

        let inventaire: Vec<_> = bibliotheque
            .inventaire()
            .captures
            .into_iter()
            .map(|f| (f.nom, f.visible))
            .collect();
        // Décembre, puis novembre, l'image renommée au bout, puis octobre.
        assert_eq!(inventaire.len(), 7);
        assert_eq!(inventaire[4].1, renommee);
        for n in [0, 1, 2, 3, 5, 7, 9] {
            let dernieres: Vec<_> = bibliotheque
                .dernieres(n)
                .into_iter()
                .map(|r| (r.nom, r.visible))
                .collect();
            assert_eq!(dernieres, inventaire[..n.min(7)], "les {n} dernières");
        }
        let _ = fs::remove_dir_all(&racine);
    }

    /// Une capture récente se copie comme dans la bibliothèque : avec son document, l'image
    /// qu'il rend ; sans document — une image renommée —, telle qu'elle est.
    #[test]
    fn une_image_visible_retrouve_son_document() {
        let racine = dossier("entree-de-l-image");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        ajouter_un_masque(&entree);
        assert_eq!(entree_de_l_image(&entree.visible), entree);
        let masquee = sortie_de_l_entree(&entree_de_l_image(&entree.visible), &Tampon::AUCUN)
            .unwrap()
            .image;
        assert_ne!(masquee, capture(), "le masque n'est pas passé");
        let renommee = racine.join("2026-11/zut.png");
        fs::write(&renommee, encoder_png(&capture()).unwrap()).unwrap();
        let sans_document = entree_de_l_image(&renommee);
        assert!(!sans_document.document.is_file());
        assert_eq!(
            sortie_de_l_entree(&sans_document, &Tampon::AUCUN)
                .unwrap()
                .image,
            capture()
        );
        let ailleurs = entree_de_l_image(Path::new("/ailleurs/plan.png"));
        assert_eq!(ailleurs.document, PathBuf::new());
        let _ = fs::remove_dir_all(&racine);
    }

    /// Un échec se voit : un document qui ne se lit pas n'est pas pris pour une absence de
    /// document.
    #[test]
    fn un_document_illisible_se_dit() {
        let racine = dossier("illisible");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        fs::write(&entree.document, "{ pas un document").unwrap();
        let fiche = &bibliotheque.inventaire().captures[0];
        assert!(fiche.avec_document);
        assert!(
            fiche
                .probleme
                .as_deref()
                .is_some_and(|p| p.starts_with("document illisible")),
            "{:?}",
            fiche.probleme
        );
        let _ = fs::remove_dir_all(&racine);
    }

    /// La panne de l'ADR 0014 : une image visible effacée dans le Finder laisse son original
    /// dans le dossier caché. La bibliothèque le montre, et sait rendre l'image — aplatie,
    /// masque compris.
    #[test]
    fn une_image_effacee_hors_de_l_outil_laisse_une_orpheline_qui_se_restaure() {
        let racine = dossier("orpheline");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        ajouter_un_masque(&entree);
        fs::remove_file(&entree.visible).unwrap();

        let inventaire = bibliotheque.inventaire();
        assert!(inventaire.captures.is_empty());
        let [orpheline] = inventaire.orphelines.as_slice() else {
            panic!("{:?}", inventaire.orphelines);
        };
        assert!(orpheline.avec_document && orpheline.avec_originale);
        assert_eq!(orpheline.signature, None);
        assert_eq!(orpheline.visible, entree.visible);

        restaurer(orpheline, &Tampon::AUCUN).unwrap();
        let visible = decoder_png(&fs::read(&entree.visible).unwrap())
            .unwrap()
            .image;
        assert_eq!(
            visible.pixel(5, 5),
            [0, 0, 0, 255],
            "restaurée sans son masque"
        );
        assert_eq!(bibliotheque.inventaire().captures.len(), 1);

        // Sans document, l'original — qui n'a rien à masquer — redevient l'image visible.
        fs::remove_file(&entree.visible).unwrap();
        fs::remove_file(&entree.document).unwrap();
        let orpheline = bibliotheque.inventaire().orphelines.remove(0);
        assert!(!orpheline.avec_document && orpheline.avec_originale);
        restaurer(&orpheline, &Tampon::AUCUN).unwrap();
        assert_eq!(
            decoder_png(&fs::read(&entree.visible).unwrap())
                .unwrap()
                .image,
            capture()
        );
        let _ = fs::remove_dir_all(&racine);
    }

    /// Une corbeille d'essai : elle range ce qu'on jette dans un dossier, dans l'ordre, et
    /// refuse le fichier de rang `refuse`.
    struct CorbeilleDEssai {
        dossier: PathBuf,
        jetes: std::cell::RefCell<Vec<PathBuf>>,
        refuse: Option<usize>,
    }

    impl CorbeilleDEssai {
        fn new(dossier: PathBuf, refuse: Option<usize>) -> CorbeilleDEssai {
            let _ = fs::remove_dir_all(&dossier);
            fs::create_dir_all(&dossier).unwrap();
            CorbeilleDEssai {
                dossier,
                jetes: Default::default(),
                refuse,
            }
        }
    }

    impl Corbeille for CorbeilleDEssai {
        fn jeter(&self, chemin: &Path) -> Result<(), String> {
            let rang = self.jetes.borrow().len();
            if self.refuse == Some(rang) {
                return Err(format!("{} : refusé", chemin.display()));
            }
            fs::rename(chemin, self.dossier.join(rang.to_string())).map_err(|e| e.to_string())?;
            self.jetes.borrow_mut().push(chemin.to_path_buf());
            Ok(())
        }
    }

    /// Le texte lu dit ce que les masques cachent : il part avec l'original, avant le
    /// document et l'image visible (ADR 0014, ADR 0048).
    #[test]
    fn jeter_met_les_quatre_fichiers_a_la_corbeille_l_original_et_son_texte_d_abord() {
        let racine = dossier("jeter");
        let bibliotheque = Bibliotheque::a(racine.clone());
        bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        let fiche = bibliotheque.inventaire().captures.remove(0);
        assert!(lire_le_texte(&fiche, &mut moteur(&["Jeton : 4f9a"])).unwrap());
        let fiche = bibliotheque.inventaire().captures.remove(0);
        let corbeille = CorbeilleDEssai::new(racine.with_extension("corbeille"), None);
        jeter(&fiche, &corbeille).unwrap();
        assert_eq!(
            *corbeille.jetes.borrow(),
            [
                fiche.originale.clone(),
                fiche.texte.clone(),
                fiche.document.clone(),
                fiche.visible.clone()
            ]
        );
        assert_eq!(bibliotheque.inventaire(), Inventaire::default());
        let _ = fs::remove_dir_all(&racine);
        let _ = fs::remove_dir_all(&corbeille.dossier);
    }

    /// La garde de l'ADR 0014 : une suppression qui échoue à mi-chemin laisse l'image
    /// visible — la capture reste dans la bibliothèque, l'échec se dit, et la reprise jette
    /// ce qui reste. Jamais un original seul, que plus rien ne montrerait.
    #[test]
    fn une_suppression_interrompue_laisse_la_capture_visible_et_se_reprend() {
        for refuse in [0, 1, 2, 3] {
            let racine = dossier(&format!("interrompue-{refuse}"));
            let bibliotheque = Bibliotheque::a(racine.clone());
            bibliotheque
                .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
                .unwrap();
            let fiche = bibliotheque.inventaire().captures.remove(0);
            assert!(lire_le_texte(&fiche, &mut moteur(&["Jeton : 4f9a"])).unwrap());
            let fiche = bibliotheque.inventaire().captures.remove(0);
            let corbeille = CorbeilleDEssai::new(racine.with_extension("corbeille"), Some(refuse));
            assert!(jeter(&fiche, &corbeille).is_err(), "échec non dit");
            let inventaire = bibliotheque.inventaire();
            assert!(
                inventaire.orphelines.is_empty(),
                "refus au rang {refuse} : un original reste sans image visible"
            );
            assert_eq!(inventaire.captures.len(), 1, "refus au rang {refuse}");

            // La reprise, par le nom, jette ce qui reste.
            let reste = inventaire.captures[0].clone();
            let reprise = CorbeilleDEssai::new(racine.with_extension("reprise"), None);
            jeter(&reste, &reprise).unwrap();
            assert_eq!(bibliotheque.inventaire(), Inventaire::default());
            let _ = fs::remove_dir_all(&racine);
            let _ = fs::remove_dir_all(&corbeille.dossier);
            let _ = fs::remove_dir_all(&reprise.dossier);
        }
    }

    #[test]
    fn la_recherche_trouve_par_le_nom_le_mois_et_la_provenance_sans_accents() {
        let racine = dossier("recherche");
        let bibliotheque = Bibliotheque::a(racine.clone());
        bibliotheque
            .ranger(
                &capture(),
                quand(),
                provenance_de("Safari", Some("Relevé de compte — Écran")),
                &Tampon::AUCUN,
            )
            .unwrap();
        let fiche = bibliotheque.inventaire().captures.remove(0);
        for oui in [
            "",
            "  ",
            "safari",
            "SAFARI",
            "releve",
            "Relevé",
            "ecran",
            "safari releve",
            "2026-11-19",
            "14.02",
            "novembre",
            "novembre 2026",
            "November",
            "november 2026",
        ] {
            assert!(
                correspond(&fiche, oui),
                "« {oui} » ne trouve pas la capture"
            );
        }
        for non in ["teams", "safari teams", "octobre", "October", "2025"] {
            assert!(!correspond(&fiche, non), "« {non} » trouve la capture");
        }
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn le_nom_d_une_capture_dit_son_instant_et_son_application() {
        assert_eq!(
            instant_du_nom("2026-11-19 14.02.11 Safari 2"),
            Some([2026, 11, 19, 14, 2, 11])
        );
        assert_eq!(
            instant_du_nom("2026-11-19 14.02.11"),
            Some([2026, 11, 19, 14, 2, 11])
        );
        assert_eq!(instant_du_nom("capture du matin"), None);
        assert_eq!(instant_du_nom("2026-11-19 14.02.11Safari"), None);
        assert_eq!(instant_du_nom("2026-11-19 14:02:11 Safari"), None);
        assert_eq!(instant_du_nom("2026-1é-19 14.02.11"), None);
        assert_eq!(mois_en_lettres_en("2026-11", &fr::TEXTES), "novembre 2026");
        assert_eq!(mois_en_lettres_en("2027-02", &fr::TEXTES), "février 2027");
        assert_eq!(mois_en_lettres_en("2026-11", &en::TEXTES), "November 2026");
        assert_eq!(mois_en_lettres_en("2026-13", &en::TEXTES), "2026-13");

        let racine = dossier("application");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(
                &capture(),
                quand(),
                provenance_de("Visual Studio Code", None),
                &Tampon::AUCUN,
            )
            .unwrap();
        // La provenance d'abord ; sans document, la fin du nom.
        let fiche = bibliotheque.inventaire().captures.remove(0);
        assert_eq!(fiche.application().as_deref(), Some("Visual Studio Code"));
        fs::remove_file(&entree.document).unwrap();
        let fiche = bibliotheque.inventaire().captures.remove(0);
        assert_eq!(fiche.application().as_deref(), Some("Visual Studio Code"));
        let _ = fs::remove_dir_all(&racine);
    }

    /// Ce qui sort d'une capture de la bibliothèque passe par son document quand elle en a
    /// un — masque compris, même ajouté hors de l'éditeur —, et sinon par l'image visible.
    #[test]
    fn ce_qui_sort_d_une_fiche_est_l_image_aplatie() {
        let racine = dossier("sortie-fiche");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        ajouter_un_masque(&entree);
        let fiche = bibliotheque.inventaire().captures.remove(0);
        let sortie = sortie_de(&fiche, &Tampon::AUCUN).unwrap();
        assert_eq!(
            sortie.image.pixel(5, 5),
            [0, 0, 0, 255],
            "l'original est sorti"
        );
        assert_eq!(
            decoder_png(&fs::read(&sortie.fichier).unwrap())
                .unwrap()
                .image,
            sortie.image
        );

        assert_eq!(
            decoder_png(&sortie.png).unwrap().image,
            sortie.image,
            "le PNG copié n'est pas l'image aplatie"
        );

        fs::remove_file(&entree.document).unwrap();
        let fiche = bibliotheque.inventaire().captures.remove(0);
        let sans_document = sortie_de(&fiche, &Tampon::AUCUN).unwrap();
        assert_eq!(sans_document.image, sortie.image);
        assert_eq!(sans_document.png, fs::read(&fiche.visible).unwrap());
        let _ = fs::remove_dir_all(&racine);
    }

    // --- Le texte des captures (issue #63, ADR 0048) ----------------------------------------

    /// Un moteur d'essai : il rend ces rangées, quelle que soit l'image.
    fn moteur(
        rangees: &[&str],
    ) -> impl FnMut(&ImageRvba) -> Result<ccraft_coeur::TexteReconnu, String> + use<> {
        let rangees: Vec<String> = rangees.iter().map(|r| (*r).to_owned()).collect();
        move |_| Ok(rangees_lues(&rangees))
    }

    fn rangees_lues(rangees: &[String]) -> ccraft_coeur::TexteReconnu {
        ccraft_coeur::TexteReconnu::ranger(rangees.iter().enumerate().map(|(i, texte)| {
            ccraft_coeur::LigneLue {
                texte: texte.clone(),
                cadre: [0.0, 30.0 * i as f32, 200.0, 20.0],
                mots: Vec::new(),
            }
        }))
    }

    /// Ce que fait un assemblage enregistré dans l'éditeur (ADR 0036) : une autre image
    /// d'origine, sous le même nom, que le document désigne désormais.
    fn remplacer_l_original(fiche: &Fiche, image: &ImageRvba) {
        let png = encoder_png(image).unwrap();
        let mut document = Document::lire(&fs::read_to_string(&fiche.document).unwrap()).unwrap();
        let (autre, _) = Document::nouveau(&document.origine.fichier, &png).unwrap();
        document.origine = autre.origine;
        fs::write(&fiche.originale, &png).unwrap();
        fs::write(&fiche.document, document.ecrire()).unwrap();
    }

    /// La capture d'essai, un pixel changé : une autre image d'origine.
    fn autre_capture() -> ImageRvba {
        let mut octets = capture().octets().to_vec();
        octets[..4].copy_from_slice(&[1, 2, 3, 255]);
        ImageRvba::new(30, 20, octets).unwrap()
    }

    fn une_capture(nom: &str) -> (PathBuf, Bibliotheque, Fiche) {
        let racine = dossier(nom);
        let bibliotheque = Bibliotheque::a(racine.clone());
        bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        let fiche = bibliotheque.inventaire().captures.remove(0);
        (racine, bibliotheque, fiche)
    }

    #[test]
    fn le_texte_lu_se_garde_a_l_ecart_et_la_recherche_le_trouve() {
        let (racine, bibliotheque, fiche) = une_capture("texte-lu");
        assert_eq!(fiche.texte_lu, TexteLu::Aucun);
        assert_eq!(bibliotheque.a_lire(), [fiche.clone()]);
        for avant in ["facture", "payer"] {
            assert!(
                !correspond(&fiche, avant),
                "« {avant} » trouvé avant la lecture"
            );
        }

        let lu = lire_le_texte(
            &fiche,
            &mut moteur(&["Facture n° 2026-118", "Total à payer : 42 €"]),
        );
        assert_eq!(lu, Ok(true));
        // À côté du document, dans le dossier caché ; rien à côté de l'image qui se partage.
        assert_eq!(
            fiche.texte,
            racine.join(".originaux/2026-11/2026-11-19 14.02.11 Safari.txt")
        );
        assert!(fiche.texte.is_file());
        let visibles: Vec<_> = fs::read_dir(racine.join("2026-11"))
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(visibles, ["2026-11-19 14.02.11 Safari.png"]);

        let fiche = bibliotheque.inventaire().captures.remove(0);
        assert!(fiche.avec_texte);
        assert_eq!(
            fiche.texte_lu,
            TexteLu::Lu("facture n° 2026-118\ntotal a payer : 42 €".into())
        );
        for oui in [
            "facture",
            "FACTURE 118",
            "à payer",
            "a payer",
            "2026-118 safari",
            "relevé total",
        ] {
            assert!(
                correspond(&fiche, oui),
                "« {oui} » ne trouve pas la capture"
            );
        }
        for non in ["commande", "facture commande", "118 teams"] {
            assert!(!correspond(&fiche, non), "« {non} » trouve la capture");
        }
        // Lue, elle ne se relit pas.
        assert!(bibliotheque.a_lire().is_empty());
        let _ = fs::remove_dir_all(&racine);
    }

    /// Une image sans texte est lue : elle a son fichier, vide, et ne se relit pas à chaque
    /// passe.
    #[test]
    fn une_image_sans_texte_est_lue_une_fois() {
        let (racine, bibliotheque, fiche) = une_capture("sans-texte");
        assert_eq!(lire_le_texte(&fiche, &mut moteur(&[])), Ok(true));
        let fiche = bibliotheque.inventaire().captures.remove(0);
        assert_eq!(fiche.texte_lu, TexteLu::Lu(String::new()));
        assert!(bibliotheque.a_lire().is_empty());
        let _ = fs::remove_dir_all(&racine);
    }

    /// Le texte se lit dans l'image d'origine, jamais dans l'image visible : celle-ci porte
    /// le filigrane de l'enregistrement, et chaque capture se trouverait par ses mots.
    #[test]
    fn le_texte_se_lit_dans_l_original_pas_dans_l_image_visible() {
        let racine = dossier("texte-de-l-original");
        let bibliotheque = Bibliotheque::a(racine.clone());
        bibliotheque
            .ranger(
                &capture(),
                quand(),
                provenance(),
                &filigrane("CONFIDENTIEL"),
            )
            .unwrap();
        let fiche = bibliotheque.inventaire().captures.remove(0);
        assert_ne!(
            lire_png(&fiche.visible),
            capture(),
            "l'essai ne filigrane rien"
        );
        let mut lue = None;
        let ecrit = lire_le_texte(&fiche, &mut |image: &ImageRvba| {
            lue = Some(image.clone());
            Ok(ccraft_coeur::TexteReconnu::default())
        });
        assert_eq!(ecrit, Ok(true));
        assert_eq!(lue, Some(capture()));
        let _ = fs::remove_dir_all(&racine);
    }

    /// Après un assemblage, le texte de l'ancien original dirait ce que la capture ne montre
    /// plus : la recherche l'ignore, et il se relit sur le nouvel original.
    #[test]
    fn un_texte_lu_sur_un_autre_original_ne_fait_rien_trouver_et_se_relit() {
        let (racine, bibliotheque, fiche) = une_capture("texte-perime");
        assert_eq!(
            lire_le_texte(&fiche, &mut moteur(&["Avant l'assemblage"])),
            Ok(true)
        );
        let autre = autre_capture();
        remplacer_l_original(&fiche, &autre);

        let fiche = bibliotheque.inventaire().captures.remove(0);
        assert_eq!(fiche.texte_lu, TexteLu::Perime);
        assert!(!correspond(&fiche, "assemblage"));
        assert_eq!(bibliotheque.a_lire(), [fiche.clone()]);

        assert_eq!(
            lire_le_texte(&fiche, &mut moteur(&["Après l'assemblage"])),
            Ok(true)
        );
        let fiche = bibliotheque.inventaire().captures.remove(0);
        assert!(correspond(&fiche, "apres assemblage"));
        assert!(!correspond(&fiche, "avant"));
        assert!(bibliotheque.a_lire().is_empty());
        let _ = fs::remove_dir_all(&racine);
    }

    /// Un fichier que cette version ne lit pas — celui d'une version plus récente — n'est ni
    /// cherché, ni remplacé par la lecture en tâche de fond.
    #[test]
    fn un_fichier_de_texte_inconnu_n_est_ni_cherche_ni_remplace() {
        let (racine, bibliotheque, fiche) = une_capture("texte-inconnu");
        let empreinte = fiche.empreinte.clone().unwrap();
        let inconnu = format!("capture-craft/texte 2 sha256={empreinte}\nFacture\n");
        fs::write(&fiche.texte, &inconnu).unwrap();
        let fiche = bibliotheque.inventaire().captures.remove(0);
        assert_eq!(fiche.texte_lu, TexteLu::Illisible);
        assert!(!correspond(&fiche, "facture"));
        assert!(bibliotheque.a_lire().is_empty());
        assert_eq!(fs::read_to_string(&fiche.texte).unwrap(), inconnu);
        let _ = fs::remove_dir_all(&racine);
    }

    /// Ce qui change pendant la lecture — le moteur peut y passer des secondes — l'emporte :
    /// un assemblage enregistré, une mise à la corbeille. Rien ne s'écrit alors : ni le texte
    /// d'une image remplacée, ni un texte seul, qui dirait ce que les masques cachaient d'une
    /// capture jetée.
    #[test]
    fn une_capture_changee_pendant_la_lecture_n_a_pas_de_texte() {
        let (racine, bibliotheque, fiche) = une_capture("changee-pendant");
        let autre = autre_capture();
        let ecrit = lire_le_texte(&fiche, &mut |_: &ImageRvba| {
            remplacer_l_original(&fiche, &autre);
            Ok(rangees_lues(&["Avant l'assemblage".to_owned()]))
        });
        assert_eq!(ecrit, Ok(false));
        assert!(!fiche.texte.exists());
        assert_eq!(bibliotheque.a_lire().len(), 1, "elle se relira");

        let corbeille = CorbeilleDEssai::new(racine.with_extension("corbeille"), None);
        let ecrit = lire_le_texte(&fiche, &mut |_: &ImageRvba| {
            corbeille.jeter(&fiche.originale).unwrap();
            Ok(rangees_lues(&["Jeton : 4f9a".to_owned()]))
        });
        assert_eq!(ecrit, Ok(false));
        assert!(!fiche.texte.exists());
        let _ = fs::remove_dir_all(&racine);
        let _ = fs::remove_dir_all(&corbeille.dossier);
    }

    /// Un original qui n'est pas celui que désigne le document ne se lit pas : son texte
    /// vaudrait pour une image que la capture ne rend pas.
    #[test]
    fn un_original_qui_n_est_pas_celui_du_document_ne_se_lit_pas() {
        let (racine, _, fiche) = une_capture("original-different");
        let autre = autre_capture();
        fs::write(&fiche.originale, encoder_png(&autre).unwrap()).unwrap();
        let mut appele = false;
        let lu = lire_le_texte(&fiche, &mut |_: &ImageRvba| {
            appele = true;
            Ok(ccraft_coeur::TexteReconnu::default())
        });
        assert!(lu.is_err());
        assert!(!appele, "le moteur a lu une autre image");
        assert!(!fiche.texte.exists());
        let _ = fs::remove_dir_all(&racine);
    }

    /// Un texte resté seul — une version d'avant l'issue #63 a jeté les trois autres
    /// fichiers — dit encore ce que cachaient les masques : il se montre parmi les
    /// orphelines, et part à la corbeille avec elles.
    #[test]
    fn un_texte_reste_seul_se_montre_et_se_jette() {
        let (racine, bibliotheque, fiche) = une_capture("texte-seul");
        assert_eq!(
            lire_le_texte(&fiche, &mut moteur(&["Jeton : 4f9a"])),
            Ok(true)
        );
        for chemin in [&fiche.originale, &fiche.document, &fiche.visible] {
            fs::remove_file(chemin).unwrap();
        }
        let inventaire = bibliotheque.inventaire();
        assert!(inventaire.captures.is_empty());
        assert_eq!(inventaire.orphelines.len(), 1);
        let orpheline = &inventaire.orphelines[0];
        assert!(orpheline.avec_texte);
        assert!(!orpheline.texte_a_lire());
        let corbeille = CorbeilleDEssai::new(racine.with_extension("corbeille"), None);
        jeter(orpheline, &corbeille).unwrap();
        assert_eq!(*corbeille.jetes.borrow(), [fiche.texte.clone()]);
        assert_eq!(bibliotheque.inventaire(), Inventaire::default());
        let _ = fs::remove_dir_all(&racine);
        let _ = fs::remove_dir_all(&corbeille.dossier);
    }

    #[test]
    fn hors_de_la_bibliotheque_rien_n_est_reconnu() {
        assert_eq!(visible_du_document(Path::new("/tmp/a/b.json")), None);
        assert_eq!(
            document_de_l_image(Path::new("/tmp/2026-11/absent.png")),
            None
        );
    }

    // --- Les projets (issue #68, ADR 0045) ------------------------------------------------

    /// Les fichiers sous `dossier`, relatifs à lui, cachés compris, triés.
    fn tout_sous(dossier: &Path) -> Vec<String> {
        fn parcourir(racine: &Path, ici: &Path, fichiers: &mut Vec<String>) {
            for entree in fs::read_dir(ici).unwrap().flatten() {
                let chemin = entree.path();
                if chemin.is_dir() {
                    parcourir(racine, &chemin, fichiers);
                } else {
                    let relatif = chemin.strip_prefix(racine).unwrap();
                    fichiers.push(relatif.to_string_lossy().replace('\\', "/"));
                }
            }
        }
        let mut fichiers = Vec::new();
        parcourir(dossier, dossier, &mut fichiers);
        fichiers.sort();
        fichiers
    }

    /// La garde de l'ADR 0045 : le dossier d'un projet ne contient que l'image aplatie.
    /// L'original — ce que cachent les masques — et le document vont sous le `.originaux` de
    /// la racine : copier, compresser ou remettre le dossier du projet ne les emporte pas.
    #[test]
    fn le_dossier_d_un_projet_ne_contient_que_l_image_aplatie() {
        let racine = dossier("projet-aplati");
        let bibliotheque = Bibliotheque::a(racine.clone()).dans_le_projet(Some("Client A"));
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        assert_eq!(
            entree.visible,
            racine.join("Client A/2026-11/2026-11-19 14.02.11 Safari.png")
        );
        assert_eq!(
            entree.document,
            racine.join(".originaux/Client A/2026-11/2026-11-19 14.02.11 Safari.json")
        );
        assert_eq!(
            tout_sous(&racine.join("Client A")),
            ["2026-11/2026-11-19 14.02.11 Safari.png"],
            "le dossier du projet emporterait autre chose que l'image aplatie"
        );
        assert_eq!(
            tout_sous(&racine.join(".originaux")),
            [
                "Client A/2026-11/2026-11-19 14.02.11 Safari.json",
                "Client A/2026-11/2026-11-19 14.02.11 Safari.png",
            ]
        );

        // Le masque posé au document est dans l'image qui sort, comme sans projet.
        ajouter_un_masque(&entree);
        let sortie = sortie(&entree, &Tampon::AUCUN).unwrap();
        assert_eq!(sortie.image.pixel(5, 5), [0, 0, 0, 255]);
        assert_eq!(
            decoder_png(&fs::read(&entree.visible).unwrap())
                .unwrap()
                .image,
            sortie.image
        );
        let _ = fs::remove_dir_all(&racine);
    }

    /// L'éditeur rouvre une capture d'un projet par son document : sans lui, elle s'ouvrirait
    /// comme une image quelconque, annotations figées, sans que rien le dise.
    #[test]
    fn l_image_d_un_projet_et_son_document_se_retrouvent() {
        let racine = dossier("projet-paire");
        let bibliotheque = Bibliotheque::a(racine.clone()).dans_le_projet(Some("Client A"));
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        assert_eq!(
            document_de_l_image(&entree.visible),
            Some(entree.document.clone())
        );
        assert_eq!(
            visible_du_document(&entree.document),
            Some(entree.visible.clone())
        );
        assert_eq!(entree_de_l_image(&entree.visible), entree);
        let originale = racine.join(".originaux/Client A/2026-11/2026-11-19 14.02.11 Safari.png");
        let (_, ouvert) = a_epingler(&originale, &Tampon::AUCUN).unwrap();
        assert_eq!(ouvert, Some(entree.document.clone()));
        // La même capture sans projet ne prend pas le document de celle du projet.
        let sans = Bibliotheque::a(racine.clone())
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        assert_eq!(
            document_de_l_image(&sans.visible),
            Some(sans.document.clone())
        );
        assert_ne!(sans.document, entree.document);
        let _ = fs::remove_dir_all(&racine);
    }

    /// Un projet disparu — supprimé, renommé dans le Finder — se recrée à la capture
    /// suivante : une capture ne se perd pas.
    #[test]
    fn le_dossier_du_projet_en_cours_se_recree() {
        let racine = dossier("projet-recree");
        let bibliotheque = Bibliotheque::a(racine.clone()).dans_le_projet(Some("Client A"));
        assert!(!racine.exists());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        assert!(entree.visible.is_file());
        // Ce qui n'est pas un projet range sans projet, plutôt que hors de la bibliothèque.
        let ailleurs = Bibliotheque::a(racine.clone()).dans_le_projet(Some("../ailleurs"));
        let entree = ailleurs
            .ranger(&capture(), le(20, 9), provenance(), &Tampon::AUCUN)
            .unwrap();
        assert_eq!(entree.visible.parent().unwrap(), racine.join("2026-11"));
        let _ = fs::remove_dir_all(&racine);
    }

    /// La garde de l'appariement : deux captures de même nom, dans deux projets, sont deux
    /// captures, chacune avec son document — pas une image visible prise pour l'autre.
    #[test]
    fn l_inventaire_lit_chaque_projet_et_apparie_dans_le_projet() {
        let racine = dossier("projet-inventaire");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let sans = bibliotheque
            .ranger(&capture(), le(3, 9), provenance(), &Tampon::AUCUN)
            .unwrap();
        let a = bibliotheque
            .dans_le_projet(Some("Client A"))
            .ranger(&capture(), le(3, 9), provenance(), &Tampon::AUCUN)
            .unwrap();
        let b = bibliotheque
            .dans_le_projet(Some("client b"))
            .ranger(&capture(), le(19, 14), provenance(), &Tampon::AUCUN)
            .unwrap();
        ajouter_un_masque(&a);
        fs::create_dir_all(racine.join("Vide")).unwrap();
        fs::create_dir_all(racine.join(".cache")).unwrap();

        let inventaire = bibliotheque.inventaire();
        assert_eq!(inventaire.projets, ["Client A", "client b", "Vide"]);
        assert!(
            inventaire.orphelines.is_empty(),
            "{:?}",
            inventaire.orphelines
        );
        let vues: Vec<_> = inventaire
            .captures
            .iter()
            .map(|f| (f.projet.as_deref(), &f.visible, &f.document, f.annotations))
            .collect();
        assert_eq!(
            vues,
            [
                (Some("client b"), &b.visible, &b.document, 0),
                (None, &sans.visible, &sans.document, 0),
                (Some("Client A"), &a.visible, &a.document, 1),
            ]
        );
        assert!(
            inventaire
                .captures
                .iter()
                .all(|f| f.avec_document && f.avec_originale)
        );
        // La recherche trouve le projet.
        let trouvees: Vec<_> = inventaire
            .captures
            .iter()
            .filter(|f| correspond(f, "client"))
            .map(|f| f.projet.clone())
            .collect();
        assert_eq!(trouvees, [Some("client b".into()), Some("Client A".into())]);
        let _ = fs::remove_dir_all(&racine);
    }

    /// Un projet renommé dans le Finder laisse ses originaux sous l'ancien nom : ils se
    /// montrent parmi les orphelines, et l'image renommée, sans document (ADR 0045).
    #[test]
    fn un_projet_renomme_hors_de_l_outil_laisse_des_orphelines_visibles() {
        let racine = dossier("projet-renomme");
        let bibliotheque = Bibliotheque::a(racine.clone());
        bibliotheque
            .dans_le_projet(Some("Client A"))
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        fs::rename(racine.join("Client A"), racine.join("Client B")).unwrap();

        let inventaire = bibliotheque.inventaire();
        assert_eq!(inventaire.projets, ["Client B"]);
        assert_eq!(inventaire.captures.len(), 1);
        assert_eq!(inventaire.captures[0].projet.as_deref(), Some("Client B"));
        assert!(!inventaire.captures[0].avec_document);
        assert_eq!(inventaire.orphelines.len(), 1);
        let orpheline = &inventaire.orphelines[0];
        assert_eq!(orpheline.projet.as_deref(), Some("Client A"));
        assert!(orpheline.avec_document && orpheline.avec_originale);
        // Restaurée, elle reprend sa place dans l'ancien projet.
        restaurer(orpheline, &Tampon::AUCUN).unwrap();
        assert!(
            racine
                .join("Client A/2026-11/2026-11-19 14.02.11 Safari.png")
                .is_file()
        );
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn les_dernieres_captures_viennent_de_tous_les_projets() {
        let racine = dossier("projet-dernieres");
        let bibliotheque = Bibliotheque::a(racine.clone());
        for (jour, heure, projet) in [
            (3, 9, None),
            (19, 14, Some("Client A")),
            (19, 8, Some("Client B")),
            (20, 7, None),
        ] {
            bibliotheque
                .dans_le_projet(projet)
                .ranger(&capture(), le(jour, heure), provenance(), &Tampon::AUCUN)
                .unwrap();
        }
        bibliotheque
            .dans_le_projet(Some("Client B"))
            .ranger(
                &capture(),
                Horodatage::new(2026, 10, 30, 8, 0, 0).unwrap(),
                provenance(),
                &Tampon::AUCUN,
            )
            .unwrap();
        let noms: Vec<_> = bibliotheque
            .dernieres(4)
            .into_iter()
            .map(|r| r.nom)
            .collect();
        assert_eq!(
            noms,
            [
                "2026-11-20 07.00.00 Safari",
                "2026-11-19 14.00.00 Safari",
                "2026-11-19 08.00.00 Safari",
                "2026-11-03 09.00.00 Safari",
            ]
        );
        let inventaire: Vec<_> = bibliotheque
            .inventaire()
            .captures
            .into_iter()
            .take(4)
            .map(|f| f.nom)
            .collect();
        assert_eq!(inventaire, noms);
        assert_eq!(bibliotheque.dernieres(5).len(), 5);
        let _ = fs::remove_dir_all(&racine);
    }

    #[test]
    fn creer_un_projet_nettoie_son_nom_et_reprend_celui_qui_existe() {
        let racine = dossier("projet-creer");
        let bibliotheque = Bibliotheque::a(racine.clone());
        assert_eq!(
            bibliotheque.creer_projet("  Client : A ").unwrap(),
            "Client A"
        );
        assert!(racine.join("Client A").is_dir());
        assert_eq!(bibliotheque.creer_projet("client a").unwrap(), "Client A");
        assert!(bibliotheque.creer_projet("2026-11").is_err());
        assert!(bibliotheque.creer_projet(" ... ").is_err());
        assert_eq!(bibliotheque.projets(), ["Client A"]);
        let _ = fs::remove_dir_all(&racine);
    }

    /// Déplacer une capture emporte ses trois fichiers, sous le même nom : son document se
    /// rouvre, ses masques restent dans l'image qui sort.
    #[test]
    fn deplacer_une_capture_emporte_ses_trois_fichiers() {
        let racine = dossier("projet-deplacer");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let entree = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        ajouter_un_masque(&entree);
        let fiche = bibliotheque.inventaire().captures.remove(0);

        let deplacee = bibliotheque.deplacer(&fiche, Some("Client A")).unwrap();
        assert_eq!(
            deplacee.visible,
            racine.join("Client A/2026-11/2026-11-19 14.02.11 Safari.png")
        );
        assert!(!fiche.visible.exists() && !fiche.document.exists() && !fiche.originale.exists());
        assert_eq!(
            document_de_l_image(&deplacee.visible),
            Some(deplacee.document.clone())
        );
        let sortie = sortie(&deplacee, &Tampon::AUCUN).unwrap();
        assert_eq!(
            sortie.image.pixel(5, 5),
            [0, 0, 0, 255],
            "le masque est perdu"
        );
        let inventaire = bibliotheque.inventaire();
        assert_eq!(inventaire.captures.len(), 1);
        assert!(inventaire.orphelines.is_empty());
        let fiche = &inventaire.captures[0];
        assert_eq!(fiche.projet.as_deref(), Some("Client A"));
        assert_eq!(fiche.annotations, 1);

        // Et revient, sans projet.
        let revenue = bibliotheque.deplacer(fiche, None).unwrap();
        assert_eq!(revenue, entree);
        assert_eq!(tout_sous(&racine.join("Client A")), Vec::<String>::new());
        let _ = fs::remove_dir_all(&racine);
    }

    /// Un nom déjà pris à l'arrivée refuse le déplacement avant que rien ne bouge : rien ne
    /// se remplace (ADR 0011).
    #[test]
    fn deplacer_vers_un_nom_pris_ne_bouge_rien() {
        let racine = dossier("projet-pris");
        let bibliotheque = Bibliotheque::a(racine.clone());
        let ici = bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        let la = bibliotheque
            .dans_le_projet(Some("Client A"))
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        let avant = tout_sous(&racine);
        let fiche = bibliotheque
            .inventaire()
            .captures
            .into_iter()
            .find(|f| f.visible == ici.visible)
            .unwrap();
        let erreur = bibliotheque.deplacer(&fiche, Some("Client A")).unwrap_err();
        assert!(erreur.contains("Client A"), "{erreur}");
        assert_eq!(tout_sous(&racine), avant);
        assert!(la.visible.is_file());
        assert!(bibliotheque.deplacer(&fiche, Some("2026-11")).is_err());
        assert_eq!(tout_sous(&racine), avant);
        let _ = fs::remove_dir_all(&racine);
    }

    /// La garde du déplacement : l'image visible part en dernier, et un échec remet en place
    /// ce qui a bougé. Sans quoi la capture serait coupée en deux — son original dans un
    /// projet, son image dans l'autre — sans que rien le dise.
    #[test]
    fn un_deplacement_qui_echoue_remet_tout_en_place() {
        let (racine, bibliotheque, fiche) = une_capture("projet-echec");
        // Le texte lu en est (ADR 0048) : quatre fichiers à déplacer.
        assert_eq!(
            lire_le_texte(&fiche, &mut moteur(&["Jeton : 4f9a"])),
            Ok(true)
        );
        let avant: Vec<_> = tout_sous(&racine);
        assert_eq!(avant.len(), 4, "{avant:?}");

        for echoue in 0..4 {
            let appels = std::cell::RefCell::new(Vec::new());
            let renommer = |de: &Path, a: &Path| {
                let rang = appels.borrow().len();
                appels.borrow_mut().push(de.to_path_buf());
                if rang == echoue {
                    return Err(std::io::Error::other("refusé"));
                }
                fs::rename(de, a)
            };
            let erreur = bibliotheque
                .deplacer_par(&fiche, Some("Client A"), &renommer)
                .unwrap_err();
            assert!(erreur.contains("refusé"), "{echoue} : {erreur}");
            // L'ordre : l'original, le texte, le document, l'image visible.
            assert_eq!(
                appels.borrow()[..echoue + 1],
                [
                    &fiche.originale,
                    &fiche.texte,
                    &fiche.document,
                    &fiche.visible
                ][..echoue + 1]
                    .iter()
                    .map(|c| c.to_path_buf())
                    .collect::<Vec<_>>()
            );
            let apres: Vec<_> = tout_sous(&racine);
            assert_eq!(apres, avant, "{echoue} : rien ne doit avoir bougé");
        }
        let _ = fs::remove_dir_all(&racine);
    }

    /// La garde du raccord avec l'issue #63 : le texte lu suit sa capture d'un projet à
    /// l'autre. Laissé derrière, il dirait à l'ancienne place ce que les masques cachent,
    /// parmi les originaux sans image ; à la nouvelle, la capture serait relue pour rien.
    #[test]
    fn le_texte_lu_suit_sa_capture_d_un_projet_a_l_autre() {
        let (racine, bibliotheque, fiche) = une_capture("projet-texte");
        assert_eq!(
            lire_le_texte(&fiche, &mut moteur(&["Facture n° 2026-118"])),
            Ok(true)
        );
        let fiche = bibliotheque.inventaire().captures.remove(0);
        assert!(fiche.avec_texte);

        bibliotheque.deplacer(&fiche, Some("Client A")).unwrap();
        assert!(!fiche.texte.exists(), "le texte est resté derrière");
        let inventaire = bibliotheque.inventaire();
        assert!(
            inventaire.orphelines.is_empty(),
            "{:?}",
            inventaire.orphelines
        );
        let deplacee = &inventaire.captures[0];
        assert_eq!(
            deplacee.texte,
            racine.join(".originaux/Client A/2026-11/2026-11-19 14.02.11 Safari.txt")
        );
        assert!(deplacee.avec_texte);
        assert!(
            matches!(deplacee.texte_lu, TexteLu::Lu(_)),
            "{:?}",
            deplacee.texte_lu
        );
        assert!(correspond(deplacee, "facture"));
        assert!(bibliotheque.a_lire().is_empty(), "rien à relire");
        let _ = fs::remove_dir_all(&racine);
    }

    /// Un texte resté seul sous un projet de `.originaux` se montre parmi les orphelines,
    /// comme sans projet : sinon ce qu'il dit des masques resterait sur le disque, invisible.
    #[test]
    fn un_texte_seul_dans_un_projet_se_montre_parmi_les_orphelines() {
        let racine = dossier("projet-texte-seul");
        let bibliotheque = Bibliotheque::a(racine.clone()).dans_le_projet(Some("Client A"));
        bibliotheque
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        let fiche = bibliotheque.inventaire().captures.remove(0);
        assert_eq!(
            lire_le_texte(&fiche, &mut moteur(&["Jeton : 4f9a"])),
            Ok(true)
        );
        for chemin in [&fiche.originale, &fiche.document, &fiche.visible] {
            fs::remove_file(chemin).unwrap();
        }
        let inventaire = bibliotheque.inventaire();
        assert!(inventaire.captures.is_empty());
        let [orpheline] = &inventaire.orphelines[..] else {
            panic!("{:?}", inventaire.orphelines);
        };
        assert_eq!(orpheline.projet.as_deref(), Some("Client A"));
        assert!(orpheline.avec_texte && !orpheline.avec_document && !orpheline.avec_originale);
        assert_eq!(orpheline.texte, fiche.texte);
        let _ = fs::remove_dir_all(&racine);
    }
    /// Test volontairement séparé des contrôles ordinaires. Les fichiers
    /// mesurés sont réels et intégralement synthétiques.
    #[test]
    #[ignore = "Crée jusqu'à 375 000 fichiers temporaires"]
    fn mesurer_la_bibliotheque() {
        use crate::catalogue::Index;
        use ccraft_coeur::classement::{Criteres, Infos};
        use std::{hint::black_box, time::Instant};
        let racine = std::env::temp_dir().join(format!(
            "ccraft-mesure-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&racine).unwrap();
        let bibliotheque = Bibliotheque::a(racine.clone());
        let img = ImageRvba::new(320, 180, [170, 190, 255, 255].repeat(320 * 180)).unwrap();
        let original = encoder_png(&img).unwrap();
        let mut d = Document::nouveau("capture.png", &original).unwrap().0;
        d.provenance = Some(provenance());
        d.annotations.push(masque());
        let rendu = encoder_png(
            &OrigineChargee::charger(&d.origine, &original)
                .unwrap()
                .aplatir(&d)
                .unwrap(),
        )
        .unwrap();
        let texte = format!(
            "capture-craft/texte 1 sha256={}\nCommande livrée\nÉté\n",
            d.origine.sha256
        );
        let creer = |n: usize| {
            let e = Emplacement::nouveau(quand(), Some("Terminal"), n as u32 + 1)
                .dans_le_projet(Some(&format!("Projet-{:02}", n % 20)));
            let chemin = |v: Vec<String>| sous(&racine, &v);
            let mut document = d.clone();
            document.origine.fichier = e.fichier_d_origine();
            if n % 10 != 0 {
                document.annotations.clear();
            }
            let visible = chemin(e.image_visible());
            let source = chemin(e.image_originale());
            if n < 20 {
                fs::create_dir_all(visible.parent().unwrap()).unwrap();
                fs::create_dir_all(source.parent().unwrap()).unwrap();
            }
            fs::write(visible, if n % 10 == 0 { &rendu } else { &original }).unwrap();
            fs::write(source, &original).unwrap();
            fs::write(chemin(e.document()), document.ecrire()).unwrap();
            if n % 4 != 0 {
                fs::write(chemin(e.texte()), &texte).unwrap();
            }
        };
        let indexe = || bibliotheque.parcourir(Some(Index::lire(&racine)), true, false, |_, _| {});
        let mesurer = |t: Instant| t.elapsed().as_secs_f64() * 1000.;
        let mut precedent = 0;
        for n in [10_000usize, 100_000] {
            for k in precedent..n {
                creer(k);
            }
            let index = racine.join(".classement/index.json");
            if index.exists() {
                fs::remove_file(&index).unwrap();
            }
            let t = Instant::now();
            let avant = bibliotheque.inventaire();
            let base = mesurer(t);
            assert_eq!(avant.captures.len(), n);
            let t = Instant::now();
            let trouve = avant
                .captures
                .iter()
                .filter(|f| correspond(f, "commande ete"))
                .count();
            let recherche_avant = mesurer(t);
            let t = Instant::now();
            let projet_avant = avant
                .captures
                .iter()
                .filter(|f| f.projet.as_deref() == Some("Projet-02"))
                .count();
            let changer_avant = mesurer(t);
            let t = Instant::now();
            for frame in 0..120 {
                let premier = frame * (n - 30) / 120;
                for k in 0..n {
                    if black_box(k) >= premier && k < premier + 30 {
                        black_box(&avant.captures[k]);
                    }
                }
            }
            let defilement_avant = mesurer(t) / 120.;
            drop(avant);
            let t = Instant::now();
            let froid = indexe();
            let premier = mesurer(t);
            assert_eq!(froid.actualisees, n);
            drop(froid);
            let taille = fs::metadata(&index).unwrap().len();
            let t = Instant::now();
            let chaud = indexe();
            let ouverture = mesurer(t);
            assert_eq!(chaud.actualisees, 0);
            assert_eq!(chaud.captures.len(), n);
            let q = Criteres {
                texte: "commande ete".into(),
                ..Default::default()
            }
            .preparer();
            let vide = Infos::default();
            let t = Instant::now();
            let apres = chaud
                .captures
                .iter()
                .filter(|f| {
                    q.examiner(
                        &f.nom,
                        f.projet.as_deref().unwrap_or_default(),
                        &f.mois,
                        &f.releve,
                        &vide,
                        false,
                    )
                    .retenu
                })
                .count();
            let recherche = mesurer(t);
            assert_eq!(trouve, apres);
            assert_eq!(apres, n * 3 / 4);
            let t = Instant::now();
            let projet = chaud
                .captures
                .iter()
                .filter(|f| f.projet.as_deref() == Some("Projet-02"))
                .count();
            let changer = mesurer(t);
            assert_eq!(projet, projet_avant);
            let t = Instant::now();
            for frame in 0..120 {
                let premier = frame * (n - 30) / 120;
                for k in premier..premier + 30 {
                    black_box(&chaud.captures[k]);
                }
            }
            let defilement = mesurer(t) / 120.;
            drop(chaud);
            creer(n);
            precedent = n + 1;
            let t = Instant::now();
            let prise = indexe();
            let mise_a_jour = mesurer(t);
            assert_eq!(prise.actualisees, 1);
            println!(
                "MESURE n={n} png={} index={taille} base={base:.2} froid={premier:.2} chaud={ouverture:.2} recherches={recherche_avant:.2}/{recherche:.2} projets={changer_avant:.2}/{changer:.2} defilement={defilement_avant:.5}/{defilement:.5} apres_prise={mise_a_jour:.2}",
                original.len()
            );
        }
        fs::remove_dir_all(&racine).unwrap();
    }
    #[test]
    fn le_catalogue_reconstruit_garde_le_classement_et_les_liens() {
        use crate::catalogue as cat;
        use ccraft_coeur::classement::*;
        let racine = dossier("index-classement");
        let b = Bibliotheque::a(racine.clone());
        let e = b
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        let f = cat::Fichiers::de(&racine, &e.visible).unwrap();
        let parcourir = || b.parcourir(Some(cat::Index::lire(&racine)), true, true, |_, _| {});
        assert_eq!(parcourir().actualisees, 1);
        assert_eq!(parcourir().actualisees, 0);
        let releve = parcourir().captures[0].releve.clone();
        let guide = racine.join("guide.json");
        fs::write(&guide, b"{}").unwrap();
        let avant = cat::bilan(&racine, &Registre::default(), &f).unwrap();
        assert!(!avant.bloque());
        cat::rattacher(
            &racine,
            &f,
            Usage {
                document: guide,
                lieu: "3".into(),
                genre: Lien::Guide,
                version: releve.version.clone(),
                approuve: None,
            },
        )
        .unwrap();
        let reg = cat::lire(&racine).unwrap();
        let apres = cat::bilan(&racine, &reg, &f).unwrap();
        assert!(apres.bloque());
        assert_ne!(avant.etat, apres.etat);
        let info = Modification {
            favori: Some(true),
            ajouter: vec!["Été".into(), "ete".into()],
            note: Some("note privée".into()),
            projet: Some("Support".into()),
            ..Default::default()
        };
        let plan = cat::plan(&racine, &reg, &f, &info, true).unwrap();
        let verrou = cat::garder(&racine, &f).unwrap();
        assert!(cat::appliquer(&racine, &plan).is_err());
        drop(verrou);
        let nouveau = cat::appliquer(&racine, &plan).unwrap();
        assert!(!e.visible.exists());
        let doc = cat::resoudre(&e.document);
        assert!(doc.is_file());
        assert_ne!(doc, e.document);
        let index = racine.join(".classement/index.json");
        fs::write(&index, b"incomplet").unwrap();
        for _ in 0..2 {
            let inv = parcourir();
            assert_eq!(inv.actualisees, 1);
            let f = &inv.captures[0];
            assert_eq!(f.visible, nouveau);
            assert_eq!(f.id, plan.id);
            let s = &inv.registre.fiches[&f.cle];
            assert_eq!(s.usages.len(), 1);
            assert_eq!(s.infos.etiquettes.len(), 1);
            assert!(s.infos.favori);
            assert!(!s.revoir(&f.releve));
            assert_eq!(s.infos.note, "note privée");
            assert!(!String::from_utf8_lossy(&fs::read(&nouveau).unwrap()).contains("note privée"));
            fs::remove_file(&index).unwrap();
        }
        let _ = fs::remove_dir_all(&racine);
    }
    #[test]
    fn les_sources_incompletes_et_les_originaux_voisins_restent_hors_du_nettoyage() {
        use crate::catalogue as cat;
        use ccraft_coeur::classement::{Modification, Registre};
        let r = dossier("bilan-incomplet");
        let e = Bibliotheque::a(r.clone())
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        let f = cat::Fichiers::de(&r, &e.visible).unwrap();
        let reg = Registre::default();
        let bloque = || cat::bilan(&r, &reg, &f).unwrap().bloque();
        let doc = fs::read(&e.document).unwrap();
        let original = &f.chemins[0];
        let png = fs::read(original).unwrap();
        assert!(!bloque());
        fs::write(&e.document, b"{").unwrap();
        assert!(bloque());
        fs::write(&e.document, &doc).unwrap();
        fs::write(original, b"autre").unwrap();
        assert!(bloque());
        // Sans son original, elle est ce que laisse une suppression interrompue : elle se
        // reprend (ADR 0014), mais ne se classe pas.
        fs::remove_file(original).unwrap();
        let interrompue = cat::bilan(&r, &reg, &f).unwrap();
        assert!(interrompue.reprise && !interrompue.bloque());
        let ranger = Modification::default();
        assert!(cat::plan(&r, &reg, &f, &ranger, true).unwrap().bloque);
        // Un document qui nomme un autre original n'en est pas une.
        let mut autre = Document::lire(std::str::from_utf8(&doc).unwrap()).unwrap();
        autre.origine.fichier = "ailleurs.png".into();
        fs::write(&e.document, autre.ecrire()).unwrap();
        assert!(bloque());
        fs::write(&e.document, b"{").unwrap();
        assert!(bloque());
        fs::remove_file(&e.document).unwrap();
        fs::write(&f.chemins[1], b"texte seul").unwrap();
        assert!(bloque());
        fs::remove_file(&f.chemins[1]).unwrap();
        assert!(!bloque());
        let plan = cat::plan(&r, &reg, &f, &Modification::default(), true).unwrap();
        let mut i = cat::Index::default();
        assert!(!i.mettre_a_jour(&f, true).erreur);
        let signature = crate::apercus::signature_protegee(&e.visible);
        fs::write(e.visible.with_extension("json"), &doc).unwrap();
        assert_ne!(signature, crate::apercus::signature_protegee(&e.visible));
        assert!(crate::apercus::protegee(&e.visible).is_err());
        assert!(f.rendu().is_err());
        assert!(i.mettre_a_jour(&f, true).erreur);
        assert!(bloque());
        assert!(cat::appliquer(&r, &plan).is_err());
        fs::remove_file(e.visible.with_extension("json")).unwrap();
        fs::write(original, &png).unwrap();
        assert!(bloque());
        fs::write(&e.document, &doc).unwrap();
        assert!(!bloque());
        fs::remove_dir_all(&r).unwrap();
    }

    #[test]
    fn un_masque_invalide_les_anciennes_images_meme_si_le_png_visible_reste_identique() {
        use crate::catalogue as cat;
        let r = dossier("index-protection");
        let b = Bibliotheque::a(r.clone());
        let e = b
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        let f = cat::Fichiers::de(&r, &e.visible).unwrap();
        cat::observer(&r, &f, true).unwrap();
        let mut i = cat::Index::default();
        let a = i.mettre_a_jour(&f, true);
        let s = cat::lire(&r).unwrap().fiches[&f.cle].clone();
        let ancien = crate::apercus::signature_protegee(&e.visible);
        let mut d = Document::lire(&fs::read_to_string(&e.document).unwrap()).unwrap();
        d.annotations.push(masque());
        fs::write(&e.document, d.ecrire()).unwrap();
        assert_ne!(ancien, crate::apercus::signature_protegee(&e.visible));
        assert_ne!(a.aspect, i.mettre_a_jour(&f, true).aspect);
        assert!(cat::image_version(&r, &f, &s, &s.versions[0]).is_err());
        let image = crate::apercus::protegee(&e.visible).unwrap();
        assert_eq!(image.pixel(3, 3), [0, 0, 0, 255]);
        let _ = fs::remove_dir_all(&r);
    }
    #[test]
    fn une_regle_ne_se_rejoue_pas_sur_la_destination() {
        use ccraft_coeur::classement::*;
        let r = dossier("regles-initiales");
        fs::create_dir(&r).unwrap();
        crate::catalogue::modifier(&r, |reg| {
            for (p, d) in [("", "Support"), ("Support", "Retour")] {
                reg.regles.push(Regle {
                    nom: d.into(),
                    active: true,
                    test: Criteres {
                        projet: Some(p.into()),
                        ..Default::default()
                    },
                    faire: Modification {
                        ajouter: vec![d.into()],
                        projet: Some(d.into()),
                        ..Default::default()
                    },
                });
            }
            Ok(())
        })
        .unwrap();
        let b = Bibliotheque::a(r.clone());
        let e = b
            .ranger(&capture(), quand(), provenance(), &Tampon::AUCUN)
            .unwrap();
        assert!(e.visible.starts_with(r.join("Support")));
        assert!(e.document.is_file());
        assert_eq!(b.inventaire().captures.len(), 1);
        assert!(!r.join("Retour").exists());
        let _ = fs::remove_dir_all(&r);
    }
}
