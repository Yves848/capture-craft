//! Ouvrir, enregistrer, exporter : ce que l'éditeur lit et écrit sur le disque.
//!
//! Le document se range à côté de son image, sous le même nom en `.json` (ADR 0005). Rien
//! ici n'écrase un fichier que l'éditeur n'a pas ouvert : un `.json` voisin qui annote une
//! autre image est laissé tel quel, et le document prend un autre nom.
//!
//! Une capture de la bibliothèque (ADR 0011) a en plus une image visible, aplatie, que
//! l'enregistrement réécrit — avant le document —, avec le filigrane de l'enregistrement
//! (ADR 0020).
//!
//! Une capture accolée à une autre a une nouvelle image d'origine, faite des deux
//! (ADR 0036). Dans la bibliothèque, elle prend la place de l'original, sous son nom : les
//! trois fichiers d'une capture gardent le même. Ailleurs, rien de ce que l'éditeur a ouvert
//! n'est remplacé : l'image assemblée et son document prennent un nom libre à côté.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ccraft_coeur::{
    Cote, Document, ImageRvba, Origine, OrigineChargee, Piece, empreinte_sha256, encoder_png,
};

use crate::bibliotheque;
use crate::configuration::Tampon;
use crate::disque;
use crate::langue::tr;
use crate::textes;

/// Une capture ouverte : son document, son image d'origine, et où ils s'enregistrent.
pub struct Ouvert {
    /// Le document tel qu'ouvert ; son origine suit celle de l'édition ([`Ouvert::accorder`]).
    pub document: Document,
    /// L'image que désigne cette origine. Partagée avec le fil de rendu.
    pub origine: Arc<OrigineChargee>,
    /// Les octets de son fichier.
    pub png: Arc<Vec<u8>>,
    /// Le fichier du document. `None` pour une image collée, qui n'a encore aucun nom.
    pub chemin: Option<PathBuf>,
    /// L'image aplatie de la bibliothèque, à réécrire à chaque enregistrement. `None` hors
    /// de la bibliothèque.
    pub visible: Option<PathBuf>,
    pub avertissements: Vec<String>,
    /// Ce que porte le disque, à la connaissance de l'éditeur : pour chaque image d'origine
    /// lue ou écrite, son nom et l'empreinte de ses octets. Une image collée ou assemblée n'y
    /// est pas encore : elle est à écrire.
    sur_le_disque: Vec<(String, String)>,
    /// Les images d'origine de cette ouverture, par empreinte : celles qu'un assemblage a
    /// remplacées, qu'annuler retrouve. Leurs octets PNG seulement — l'image décodée d'une
    /// longue suite d'assemblages pèserait des centaines de mégaoctets.
    session: Vec<(String, Arc<Vec<u8>>)>,
    /// Hors de la bibliothèque, où s'enregistre l'assemblage : choisi au premier.
    assemblee: Option<Assemblee>,
}

/// Hors de la bibliothèque, l'image assemblée et son document ont leur propre nom ; annuler
/// l'assemblage rend celui de l'image ouverte et de son document.
#[derive(Clone)]
struct Assemblee {
    /// Le nom de l'image assemblée, tel que le document l'écrit.
    fichier: String,
    document: PathBuf,
    /// Le document d'avant le premier assemblage.
    avant: Option<PathBuf>,
}

/// Une capture accolée à celle qu'on édite, prête à prendre sa place : le document assemblé,
/// son image, et ce qu'il faut en dire.
pub struct Accole {
    pub document: Document,
    png: Arc<Vec<u8>>,
    origine: Arc<OrigineChargee>,
    /// Où l'assemblage s'enregistrera, s'il change de nom.
    chemin: Option<Assemblee>,
    /// Le nom de la capture accolée, pour le dire.
    pub nom: String,
    pub cadre_ecarte: bool,
    pub densites_differentes: bool,
    /// Le projecteur de la pièce a pris le voile de la capture (ADR 0037).
    pub voile_change: bool,
    /// Des annotations qu'un rognage coupait sont passées dans les pixels (ADR 0059).
    pub annotations_aplaties: bool,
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

    /// L'image d'origine `origine` est-elle à écrire ? Oui, sauf si le disque porte déjà ses
    /// octets sous son nom. Une image que l'éditeur a lue n'est jamais réécrite : modifiée
    /// ailleurs depuis, elle ne serait pas remplacée sans un mot — son document refusera de
    /// s'ouvrir, et le dira.
    pub fn a_ecrire(&self, origine: &Origine) -> bool {
        !self
            .sur_le_disque
            .iter()
            .any(|(fichier, sha)| *fichier == origine.fichier && *sha == origine.sha256)
    }

    fn ecrite(&mut self, origine: &Origine) {
        self.sur_le_disque
            .retain(|(fichier, _)| *fichier != origine.fichier);
        self.sur_le_disque
            .push((origine.fichier.clone(), origine.sha256.clone()));
    }

    /// Prépare l'assemblage de `document` — celui qu'on édite, dont l'image est la nôtre —
    /// et de la capture du fichier `chemin`, accolée au côté `cote`. Rien ne change encore :
    /// [`Ouvert::adopter`] le fait, une fois l'assemblage accepté.
    ///
    /// La pièce s'ouvre comme un fichier qu'on ouvre : une image de la bibliothèque vient avec
    /// son original et ses annotations, un document avec les siennes, une autre image telle
    /// quelle.
    pub fn preparer_l_accolement(
        &self,
        document: &Document,
        chemin: &Path,
        cote: Cote,
    ) -> Result<Accole, String> {
        let piece = ouvrir(chemin)?;
        let assemblage = document
            .accoler(
                &self.origine,
                Piece::document(&piece.document, &piece.origine).map_err(|e| e.to_string())?,
                cote,
            )
            .map_err(|e| e.to_string())?;
        let mut assemble = assemblage.document;
        let chemin = self.nom_de_l_assemblage();
        if let Some(nom) = &chemin {
            assemble.origine.fichier = nom.fichier.clone();
        }
        Ok(Accole {
            document: assemble,
            png: Arc::new(assemblage.png),
            origine: Arc::new(assemblage.origine),
            chemin,
            nom: piece.nom().to_owned(),
            cadre_ecarte: assemblage.cadre_ecarte,
            densites_differentes: assemblage.densites_differentes,
            voile_change: assemblage.voile_change,
            annotations_aplaties: assemblage.annotations_aplaties,
            avertissements: piece.avertissements,
        })
    }

    /// Où s'enregistre une capture assemblée, quand ce n'est pas là où elle était : hors de
    /// la bibliothèque, l'image qu'on a ouverte et son document ne sont pas remplacés — le
    /// premier assemblage choisit un nom libre, `capture-assemblee.png` à côté de l'image et
    /// `capture-assemblee.json` à côté du document, que les suivants reprennent. Dans la
    /// bibliothèque, l'original est remplacé sous son nom ; une image collée prendra le sien
    /// au premier enregistrement.
    fn nom_de_l_assemblage(&self) -> Option<Assemblee> {
        if self.visible.is_some() {
            return None;
        }
        let document = self.chemin.as_deref()?;
        if let Some(nom) = &self.assemblee {
            return Some(nom.clone());
        }
        let dossier = document.parent().unwrap_or(Path::new("."));
        let fichier = &self.document.origine.fichier;
        let (sous_dossier, nom) = fichier.rsplit_once('/').unwrap_or(("", fichier));
        let tronc = nom.strip_suffix(".png").unwrap_or(nom);
        let a_cote = sous_dossier
            .split('/')
            .filter(|p| !p.is_empty())
            .fold(dossier.to_path_buf(), |c, p| c.join(p));
        let prefixe = if sous_dossier.is_empty() {
            String::new()
        } else {
            format!("{sous_dossier}/")
        };
        (1..)
            .map(|n| match n {
                1 => format!("{tronc}-assemblee"),
                n => format!("{tronc}-assemblee-{n}"),
            })
            .find(|t| {
                !a_cote.join(format!("{t}.png")).exists()
                    && !dossier.join(format!("{t}.json")).exists()
            })
            .map(|t| Assemblee {
                fichier: format!("{prefixe}{t}.png"),
                document: dossier.join(format!("{t}.json")),
                avant: Some(document.to_path_buf()),
            })
    }

    /// L'assemblage préparé devient l'image de cette capture. L'image qu'il remplace reste
    /// dans la session, pour qu'annuler la retrouve.
    pub fn adopter(&mut self, accole: Accole) {
        self.garder_l_actuelle();
        if let Some(nom) = accole.chemin {
            self.chemin = Some(nom.document.clone());
            self.assemblee = Some(nom);
        }
        self.png = accole.png;
        self.origine = accole.origine;
        self.document.origine = accole.document.origine;
    }

    fn garder_l_actuelle(&mut self) {
        let sha = &self.document.origine.sha256;
        if !self.session.iter().any(|(s, _)| s == sha) {
            self.session.push((sha.clone(), self.png.clone()));
        }
    }

    /// L'image de cette capture redevient celle que désigne `origine` : après une annulation
    /// ou un rétablissement qui traverse un assemblage. Elle se relit des octets gardés.
    pub fn accorder(&mut self, origine: &Origine) -> Result<(), String> {
        if self.document.origine.sha256 != origine.sha256 {
            self.garder_l_actuelle();
            let png = self
                .session
                .iter()
                .find(|(sha, _)| *sha == origine.sha256)
                .map(|(_, png)| png.clone())
                .ok_or(tr().fichiers.image_perdue)?;
            self.origine =
                Arc::new(OrigineChargee::charger(origine, &png).map_err(|e| e.to_string())?);
            self.png = png;
        }
        // Hors de la bibliothèque, le document suit son image : revenu à l'image ouverte, il
        // s'enregistre là où il a été ouvert.
        if let Some(nom) = &self.assemblee {
            self.chemin = if origine.fichier == nom.fichier {
                Some(nom.document.clone())
            } else {
                nom.avant.clone()
            };
        }
        self.document.origine = origine.clone();
        Ok(())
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
        sur_le_disque: vec![(
            document.origine.fichier.clone(),
            document.origine.sha256.clone(),
        )],
        document,
        origine,
        png: Arc::new(png),
        chemin: Some(chemin.to_path_buf()),
        visible: bibliotheque::visible_du_document(chemin),
        session: Vec::new(),
        assemblee: None,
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
        sur_le_disque: vec![(
            document.origine.fichier.clone(),
            document.origine.sha256.clone(),
        )],
        document,
        origine,
        png: Arc::new(png),
        chemin: Some(nom_libre(dossier, &tronc)),
        visible: None,
        avertissements: avertissements.iter().map(|a| a.to_string()).collect(),
        session: Vec::new(),
        assemblee: None,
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
        png: Arc::new(png),
        chemin: None,
        visible: None,
        avertissements: Vec::new(),
        sur_le_disque: Vec::new(),
        session: Vec::new(),
        assemblee: None,
    })
}

/// Une capture faite pour le presse-papiers seulement (issue #73, ADR 0053) : son document —
/// sa provenance et son cadre compris — et son image d'origine, en mémoire. Rien d'elle n'est
/// sur le disque : elle s'enregistre dans la bibliothèque, à la place que celle-ci lui donne
/// ([`placer_dans_la_bibliotheque`]).
pub fn depuis_document(document: &Document, png: &Arc<Vec<u8>>) -> Result<Ouvert, String> {
    document.valider().map_err(|e| e.to_string())?;
    let origine =
        Arc::new(OrigineChargee::charger(&document.origine, png).map_err(|e| e.to_string())?);
    Ok(Ouvert {
        document: document.clone(),
        origine,
        png: Arc::clone(png),
        chemin: None,
        visible: None,
        avertissements: Vec::new(),
        sur_le_disque: Vec::new(),
        session: Vec::new(),
        assemblee: None,
    })
}

/// L'écran figé, ouvert pour y annoter une zone (ADR 0060) : aucun fichier ne répond à ce
/// document, et il ne s'enregistre pas. Ce qu'on en garde s'en détache.
pub fn sur_l_ecran(document: &Document, origine: Arc<OrigineChargee>) -> Result<Ouvert, String> {
    document.valider().map_err(|e| e.to_string())?;
    Ok(Ouvert {
        document: document.clone(),
        origine,
        png: Arc::default(),
        chemin: None,
        visible: None,
        avertissements: Vec::new(),
        sur_le_disque: Vec::new(),
        session: Vec::new(),
        assemblee: None,
    })
}

/// Fixe la place, dans la bibliothèque, d'une capture qui n'avait pas encore de fichier :
/// `place`, que la bibliothèque vient de lui réserver — son document, son image d'origine,
/// son image visible. Rend le nom de son image d'origine, que le document en cours d'édition
/// doit prendre — historique compris.
pub fn placer_dans_la_bibliotheque(
    ouvert: &mut Ouvert,
    place: &bibliotheque::Reservee,
) -> Result<String, String> {
    let mut essai = ouvert.document.clone();
    essai.origine.fichier = place.fichier_d_origine.clone();
    essai.valider().map_err(|e| e.to_string())?;
    ouvert.document.origine.fichier = place.fichier_d_origine.clone();
    ouvert.chemin = Some(place.document.clone());
    ouvert.visible = Some(place.visible.clone());
    Ok(place.fichier_d_origine.clone())
}

/// Fixe où s'enregistre une image collée, d'après le nom choisi pour son image. Rend ce
/// nom, que le document en cours d'édition doit prendre — historique compris.
pub fn placer(ouvert: &mut Ouvert, image: &Path) -> Result<String, String> {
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
    let mut essai = ouvert.document.clone();
    essai.origine.fichier = nom.clone();
    essai.valider().map_err(|e| e.to_string())?;
    ouvert.document.origine.fichier = nom.clone();
    ouvert.chemin = Some(dossier.join(format!("{tronc}.json")));
    Ok(nom)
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
    // Les octets à écrire sous le nom de l'image d'origine doivent être les siens : écrits
    // pour une autre empreinte, le document ne se rouvrirait plus.
    if ouvert.document.origine.sha256 != document.origine.sha256 {
        return Err(tr().fichiers.image_perdue.to_owned());
    }
    if let Some(visible) = &ouvert.visible {
        let image = tampon
            .aplatir(&ouvert.origine, document)
            .map_err(|e| e.to_string())?;
        let png = encoder_png(&image).map_err(|e| e.to_string())?;
        if let Some(dossier) = visible.parent() {
            fs::create_dir_all(dossier).map_err(|e| textes::deux_points(dossier.display(), e))?;
        }
        ecrire(visible, &png)?;
    }
    // Dans la bibliothèque, l'original assemblé remplace l'ancien, après l'image visible :
    // s'il échoue, le document désigne encore l'ancien, qui est là.
    if ouvert.a_ecrire(&document.origine) {
        let dossier = chemin.parent().unwrap_or(Path::new("."));
        let image = document
            .origine
            .fichier
            .split('/')
            .fold(dossier.to_path_buf(), |c, partie| c.join(partie));
        if let Some(dossier) = image.parent() {
            fs::create_dir_all(dossier).map_err(|e| textes::deux_points(dossier.display(), e))?;
        }
        ecrire(&image, &ouvert.png)?;
        ouvert.ecrite(&document.origine);
    }
    ecrire(&chemin, document.ecrire().as_bytes())?;
    Ok(chemin)
}

/// Exporte l'image aplatie en PNG.
pub fn exporter(chemin: &Path, image: &ImageRvba) -> Result<(), String> {
    let png = encoder_png(image).map_err(|e| e.to_string())?;
    ecrire(chemin, &png)
}

/// Écrit d'un coup : dans un fichier voisin, forcé jusqu'au disque, renommé ensuite. Une
/// écriture interrompue, même par une coupure de courant, ne laisse pas un document vide ou à
/// moitié écrit à la place du bon.
pub(crate) fn ecrire(chemin: &Path, octets: &[u8]) -> Result<(), String> {
    let nom = chemin
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| (tr().fichiers.nom_illisible)(&chemin.display().to_string()))?;
    let provisoire = chemin.with_file_name(format!(".{nom}.{}.provisoire", std::process::id()));
    disque::poser(&provisoire, chemin, octets).map_err(|e| textes::deux_points(chemin.display(), e))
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
            ombre: false,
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
            enregistrer(&mut ouvert, &document, &Tampon::AUCUN).unwrap(),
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
        enregistrer(&mut premier, &document, &Tampon::AUCUN).unwrap();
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
        enregistrer(&mut second, &document, &Tampon::AUCUN).unwrap();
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
        enregistrer(&mut ouvert, &document, &Tampon::AUCUN).unwrap();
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
            enregistrer(&mut ouvert, &document, &Tampon::AUCUN).is_err(),
            "sans emplacement"
        );
        let nom = placer(&mut ouvert, &d.join("erreur 404")).unwrap();
        document.origine.fichier = nom;
        document.annotations.push(ligne());
        assert_eq!(
            enregistrer(&mut ouvert, &document, &Tampon::AUCUN).unwrap(),
            d.join("erreur 404.json")
        );
        let rouvert = ouvrir(&d.join("erreur 404.json")).unwrap();
        assert_eq!(rouvert.document, document);
        assert_eq!(rouvert.document.origine.fichier, "erreur 404.png");
        assert!(!ouvert.a_ecrire(&document.origine));
    }

    // --- L'assemblage (issue #37, ADR 0036) ------------------------------------------------

    fn octets(chemin: &Path) -> Vec<u8> {
        fs::read(chemin).unwrap()
    }

    fn noms(d: &Path) -> Vec<String> {
        let mut noms: Vec<_> = fs::read_dir(d)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        noms.sort();
        noms
    }

    /// Hors de la bibliothèque, l'assemblage ne remplace ni l'image ouverte ni son document :
    /// il prend un nom libre à côté. Annuler rend l'image ouverte, et le document s'enregistre
    /// de nouveau là où il a été ouvert ; rétablir, là où l'assemblage l'a été.
    #[test]
    fn hors_de_la_bibliotheque_l_assemblage_prend_un_nom_libre() {
        let d = dossier("assemblage-a-cote");
        let png = d.join("capture.png");
        fs::write(&png, encoder_png(&image(1)).unwrap()).unwrap();
        fs::write(d.join("piece.png"), encoder_png(&image(2)).unwrap()).unwrap();
        // Un fichier de l'utilisateur porte déjà le premier nom.
        fs::write(d.join("capture-assemblee.json"), "à moi").unwrap();
        let mut ouvert = ouvrir(&png).unwrap();
        let mut avant = ouvert.document.clone();
        avant.annotations.push(ligne());
        enregistrer(&mut ouvert, &avant, &Tampon::AUCUN).unwrap();
        let (image_avant, document_avant) = (octets(&png), octets(&d.join("capture.json")));
        let deja = noms(&d);

        let accole = ouvert
            .preparer_l_accolement(&avant, &d.join("piece.png"), Cote::Droite)
            .unwrap();
        assert_eq!(noms(&d), deja, "préparer n'écrit rien");
        assert_eq!(accole.nom, "piece.png");
        let assemble = accole.document.clone();
        assert_eq!(assemble.origine.fichier, "capture-assemblee-2.png");
        assert_eq!(
            (assemble.origine.largeur, assemble.origine.hauteur),
            (16, 6)
        );
        ouvert.adopter(accole);
        assert_eq!(
            enregistrer(&mut ouvert, &assemble, &Tampon::AUCUN).unwrap(),
            d.join("capture-assemblee-2.json")
        );
        assert_eq!(octets(&png), image_avant);
        assert_eq!(octets(&d.join("capture.json")), document_avant);
        assert_eq!(octets(&d.join("capture-assemblee.json")), b"\xc3\xa0 moi");
        assert_eq!(
            ouvrir(&d.join("capture-assemblee-2.json"))
                .unwrap()
                .document,
            assemble
        );

        // Annuler : l'image ouverte, son document.
        ouvert.accorder(&avant.origine).unwrap();
        assert_eq!(*ouvert.origine.image(), image(1));
        assert!(!ouvert.a_ecrire(&avant.origine));
        let mut encore = avant.clone();
        encore.annotations.push(ligne());
        assert_eq!(
            enregistrer(&mut ouvert, &encore, &Tampon::AUCUN).unwrap(),
            d.join("capture.json")
        );
        assert_eq!(octets(&png), image_avant);
        // Rétablir : l'assemblage, déjà sur le disque.
        ouvert.accorder(&assemble.origine).unwrap();
        assert_eq!(
            ouvert.chemin.as_deref(),
            Some(d.join("capture-assemblee-2.json").as_path())
        );
        assert!(!ouvert.a_ecrire(&assemble.origine));
    }

    /// Dans la bibliothèque, l'assemblage remplace l'original sous son nom, et l'image
    /// visible le montre. Annulé puis enregistré, l'ancien original revient : le document le
    /// désigne de nouveau, il doit être là.
    #[test]
    fn dans_la_bibliotheque_l_assemblage_remplace_l_original() {
        let racine = dossier("assemblage-bibliotheque");
        let entree = crate::bibliotheque::Bibliotheque::a(racine.clone())
            .ranger(
                &image(1),
                ccraft_coeur::Horodatage::new(2026, 11, 21, 9, 30, 0).unwrap(),
                ccraft_coeur::Provenance {
                    date: "2026-11-21T09:30:00+01:00".into(),
                    application: None,
                    fenetre: None,
                },
                &Tampon::AUCUN,
            )
            .unwrap();
        let piece = racine.join("piece.png");
        fs::write(&piece, encoder_png(&image(2)).unwrap()).unwrap();
        let mut ouvert = ouvrir(&entree.visible).unwrap();
        let avant = ouvert.document.clone();
        let original = entree.document.with_extension("png");
        let ancien = octets(&original);

        let accole = ouvert
            .preparer_l_accolement(&avant, &piece, Cote::Bas)
            .unwrap();
        let assemble = accole.document.clone();
        assert_eq!(assemble.origine.fichier, avant.origine.fichier);
        ouvert.adopter(accole);
        assert_eq!(ouvert.chemin.as_deref(), Some(entree.document.as_path()));
        enregistrer(&mut ouvert, &assemble, &Tampon::AUCUN).unwrap();
        assert_ne!(octets(&original), ancien);
        let visible = ccraft_coeur::decoder_png(&octets(&entree.visible))
            .unwrap()
            .image;
        assert_eq!((visible.largeur(), visible.hauteur()), (8, 12));
        assert_eq!(ouvrir(&entree.visible).unwrap().document, assemble);

        ouvert.accorder(&avant.origine).unwrap();
        assert!(
            ouvert.a_ecrire(&avant.origine),
            "le disque porte l'assemblage"
        );
        enregistrer(&mut ouvert, &avant, &Tampon::AUCUN).unwrap();
        assert_eq!(octets(&original), ancien);
        assert_eq!(ouvrir(&entree.visible).unwrap().document, avant);
        let _ = fs::remove_dir_all(&racine);
    }

    /// Une image collée puis assemblée s'enregistre sous le nom choisi, avec l'image
    /// assemblée.
    #[test]
    fn une_image_collee_puis_assemblee_s_enregistre_assemblee() {
        let d = dossier("collee-assemblee");
        fs::write(d.join("piece.png"), encoder_png(&image(2)).unwrap()).unwrap();
        let mut ouvert = depuis_image(&image(3), "20261121-093000").unwrap();
        let avant = ouvert.document.clone();
        let accole = ouvert
            .preparer_l_accolement(&avant, &d.join("piece.png"), Cote::Gauche)
            .unwrap();
        let mut assemble = accole.document.clone();
        assert_eq!(assemble.origine.fichier, avant.origine.fichier);
        ouvert.adopter(accole);
        assemble.origine.fichier = placer(&mut ouvert, &d.join("vue")).unwrap();
        enregistrer(&mut ouvert, &assemble, &Tampon::AUCUN).unwrap();
        let relue = ccraft_coeur::decoder_png(&octets(&d.join("vue.png")))
            .unwrap()
            .image;
        assert_eq!((relue.largeur(), relue.hauteur()), (16, 6));
        assert_eq!(ouvrir(&d.join("vue.json")).unwrap().document, assemble);
    }

    /// Une pièce qui ne s'ouvre pas ne change rien ; un document dont l'image n'est pas celle
    /// en mémoire ne s'enregistre pas — ses octets ne seraient pas les siens.
    #[test]
    fn rien_ne_s_ecrit_pour_une_autre_image_que_la_sienne() {
        let d = dossier("assemblage-refuse");
        let png = d.join("capture.png");
        fs::write(&png, encoder_png(&image(1)).unwrap()).unwrap();
        let mut ouvert = ouvrir(&png).unwrap();
        let document = ouvert.document.clone();
        assert!(
            ouvert
                .preparer_l_accolement(&document, &d.join("absente.png"), Cote::Haut)
                .is_err()
        );
        let mut autre = document.clone();
        autre.origine = ouvrir_image(&d, 2).document.origine;
        let erreur = enregistrer(&mut ouvert, &autre, &Tampon::AUCUN).unwrap_err();
        assert!(erreur.contains("rien n'est écrit"), "{erreur}");
        assert_eq!(noms(&d), ["capture.png", "image-2.png"]);
    }

    fn ouvrir_image(d: &Path, teinte: u8) -> Ouvert {
        let png = d.join(format!("image-{teinte}.png"));
        fs::write(&png, encoder_png(&image(teinte)).unwrap()).unwrap();
        ouvrir(&png).unwrap()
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
