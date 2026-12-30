//! Chaque révision possède ses propres rendus et ses documents éditables.
//! Une fiche affichée depuis l'historique ne pointe jamais vers le rendu courant.
use super::*;
use crate::{
    bibliotheque::{Inventaire, TexteLu},
    catalogue::{Fichiers, rattacher},
    configuration::Partage,
    fichiers,
};
use ccraft_coeur::{
    Document, SortieDeLImage,
    classement::Usage,
    decoder_png, empreinte_sha256, encoder_png,
    guide::{
        self, Capture, Etat, Guide, Motif,
        langues::{Ecran, ImageLue, TitreTraduit},
    },
};
use chrono::Local;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

pub(super) fn identifiant() -> String {
    static COMPTEUR: AtomicU64 = AtomicU64::new(0);
    format!(
        "{:x}-{:x}-{:x}",
        Local::now().timestamp_nanos_opt().unwrap_or_default(),
        std::process::id(),
        COMPTEUR.fetch_add(1, Ordering::Relaxed)
    )
}

#[derive(Clone, Debug)]
pub(super) struct Suivi {
    pub info: guide::Etape,
    pub incident: Option<Motif>,
    /// L'image porte le numéro de l'étape : il suit son rang.
    pub numerotee: bool,
}

impl Etape {
    pub fn nouvelle(fiche: Fiche, nom: String) -> Self {
        Self {
            id: identifiant(),
            parcours: Default::default(),
            fiche,
            nom,
            legende: String::new(),
            suivi: None,
            variante: None,
            ecrans: Default::default(),
        }
    }

    pub(super) fn dupliquer(&self) -> Self {
        let mut autre = self.clone();
        autre.id = identifiant();
        if let Some(s) = &mut autre.suivi {
            s.info.id = autre.id.clone();
            s.info.rouvrir();
        }
        autre
    }

    pub(super) fn etat(&self) -> Etat {
        let etat = self
            .suivi
            .as_ref()
            .map_or(Etat::NonVerifiee, |s| s.info.analyser(s.incident).0);
        match etat {
            Etat::Validee | Etat::Inchangee if self.a_redessiner().is_some() => Etat::ARevoir,
            etat => etat,
        }
    }
}

pub(super) struct Version {
    pub dossier: PathBuf,
    pub guide: Guide,
    /// Les liens que la bibliothèque a refusés, la version étant écrite.
    pub liens: Vec<(PathBuf, Fichiers, Usage)>,
}
impl Version {
    /// Le registre s'écrivait peut-être au même instant : quelques essais brefs, jamais sur le
    /// fil de l'interface.
    pub(super) fn relier(mut self) -> Self {
        for _ in 0..10 {
            self.liens
                .retain(|(r, f, usage)| rattacher(r, f, usage.clone()).is_err());
            if self.liens.is_empty() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        self
    }
}

#[derive(Default)]
pub(super) struct Atelier {
    pub illustrations: Option<super::illustrations::Lot>,
    pub lecteur: Option<super::lecture::Lecteur>,
    pub parcours: Option<super::parcours::Auteur>,
    pub correction: Option<super::corriger::Correction>,
    pub procedure: Option<super::procedure::Session>,
    pub version: Option<Version>,
    pub serie: super::actualiser::Serie,
    /// Ce qui perdrait la prise de la série, demandé et pas encore confirmé.
    pub abandon: Option<super::retenue::Abandon>,
    pub fusion: Option<guide::fusion::Fusion>,
    pub comparer_texte: bool,
    pub dialogue_texte: Option<crate::dialogues::Dialogue<()>>,
    pub catalogue: Option<Vec<(PathBuf, String)>>,
    pub enregistrement: Option<Receiver<Result<Version, String>>>,
    pub message: Option<String>,
    pub filtre: bool,
    pub cible: Option<String>,
    pub examen: Option<crate::comparaison::Comparaison>,
    pub fermer_examen: bool,
    pub montrer: Option<String>,
    pub apercu: bool,
    /// La hauteur des boutons du bas, à la passe d'avant.
    pub pied: f32,
    /// Les images du guide en entier, pour les relire.
    pub entieres: Option<Apercus>,
    pub langue: Option<String>,
    pub remplacement: Option<PathBuf>,
    pub prive: bool,
}

fn racine(configuration: &Partage) -> Result<PathBuf, String> {
    if configuration.profils().confidentiel() {
        return Err(tr().mode_operatoire.prive.into());
    }
    Ok(configuration.fichier()?.with_file_name("guides"))
}
fn lire(dossier: &Path) -> Result<Guide, String> {
    let texte = fs::read_to_string(dossier.join(guide::MANIFESTE)).map_err(|e| e.to_string())?;
    Guide::lire(&texte).map_err(|_| tr().mode_operatoire.guide_invalide.to_string())
}

/// La version d'où vient le README que l'auteur a retouché : la dernière validée de la
/// lignée, seule une version validée s'exporte. Un brouillon gardé depuis a déjà les
/// nouvelles consignes et le nouvel ordre ; pris pour base, il rendrait les anciennes à
/// l'auteur comme si elles étaient ses retouches, et sous d'autres étapes.
pub(super) fn exportee(v: &Version) -> Option<Guide> {
    let racine = v.dossier.parent()?;
    let mut g = v.guide.clone();
    let mut vues = std::collections::BTreeSet::new();
    while !g.valide() {
        let parent = g.parent.clone().filter(|p| vues.insert(p.clone()))?;
        g = lire(&racine.join(format!("revision-{parent}"))).ok()?;
        if g.id != v.guide.id {
            return None;
        }
    }
    Some(g)
}

pub(super) fn catalogue(configuration: &Partage) -> Result<Vec<(PathBuf, String)>, String> {
    let racine = racine(configuration)?;
    if !racine.exists() {
        return Ok(vec![]);
    }
    let mut lignes = Vec::new();
    for dir in fs::read_dir(racine).map_err(|e| e.to_string())?.flatten() {
        if !dir.file_type().is_ok_and(|f| f.is_dir())
            || !dir.file_name().to_string_lossy().starts_with("revision-")
        {
            continue;
        }
        let p = dir.path();
        let t = &tr().mode_operatoire;
        let titre = match lire(&p) {
            Ok(g) => format!(
                "{} · {} · {}",
                g.date,
                g.titre,
                if g.valide() { t.validee } else { t.brouillon }
            ),
            Err(_) => t.guide_invalide.to_string(),
        };
        lignes.push((p, titre))
    }
    lignes.sort_by(|a, b| b.0.cmp(&a.0));
    Ok(lignes)
}

fn source(f: &Fiche) -> &Path {
    if f.avec_document {
        &f.document
    } else {
        &f.visible
    }
}

fn source_intacte(info: &guide::Etape) -> bool {
    if info.source == Path::new(guide::INTERNE) {
        return true;
    }
    let lien = crate::catalogue::resoudre(&info.source);
    if let Some(attendu) = &info.capture.document {
        return fichiers::ouvrir(&lien).is_ok_and(|o| {
            guide::identite(&o.document) == *attendu
                && o.document.origine.sha256 == info.capture.origine
        });
    }
    fs::read(&lien).is_ok_and(|png| empreinte_sha256(&png) == info.capture.origine)
}

fn identique(f: &Fiche, info: &guide::Etape) -> bool {
    if f.avec_document != info.capture.document.is_some() {
        return false;
    }
    if f.avec_document {
        f.empreinte.as_ref() == Some(&info.capture.origine)
            && fs::read_to_string(&f.document)
                .ok()
                .and_then(|t| Document::lire(&t).ok())
                .is_some_and(|d| {
                    Some(guide::identite(&d)) == info.capture.document
                        && fs::read(&f.originale).is_ok_and(|png| d.origine.verifier(&png).is_ok())
                })
    } else {
        fs::read(&f.visible).is_ok_and(|b| empreinte_sha256(&b) == info.capture.origine)
    }
}

fn retrouver(info: &mut guide::Etape, inventaire: &Inventaire) -> Option<Motif> {
    if info.source == Path::new(guide::INTERNE) {
        return None;
    }
    info.source = crate::catalogue::resoudre(&info.source);
    let origine = inventaire
        .captures
        .iter()
        .find(|f| source(f) == info.source);
    if let Some(f) = origine
        && identique(f, info)
    {
        return None;
    }
    // Un changement de projet est inoffensif si et seulement si le contenu
    // et l'original correspondent à un seul exemplaire.
    let mut memes = inventaire.captures.iter().filter(|f| identique(f, info));
    if let Some(f) = memes.next()
        && memes.next().is_none()
    {
        info.source = source(f).to_owned();
        return None;
    }
    Some(if origine.is_some() {
        Motif::SourceModifiee
    } else {
        Motif::SourceAbsente
    })
}

fn fiche(dir: &Path, info: &guide::Etape) -> Fiche {
    representation(
        dir,
        &info.nom,
        info.capture.document.is_some(),
        Some(info.capture.origine.clone()),
    )
}
pub(super) fn representation(
    dir: &Path,
    nom: &str,
    avec_document: bool,
    empreinte: Option<String>,
) -> Fiche {
    let visible = dir.join("rendu.png");
    Fiche {
        cle: String::new(),
        id: String::new(),
        releve: Default::default(),
        projet: None,
        mois: String::new(),
        nom: nom.to_owned(),
        signature: (!dir.as_os_str().is_empty())
            .then(|| bibliotheque::signature(&visible))
            .flatten(),
        visible,
        document: dir.join("capture.json"),
        originale: dir.join(".originaux/capture.png"),
        texte: PathBuf::new(),
        avec_document,
        avec_originale: avec_document,
        avec_texte: false,
        provenance: None,
        annotations: 0,
        dimensions: None,
        empreinte,
        texte_lu: TexteLu::Aucun,
        probleme: None,
    }
}

/// Les fichiers d'une image propre à une langue. Choisie dans la bibliothèque, elle reste en
/// mémoire jusqu'à la prochaine révision, qui la range avec les siennes : une capture retouchée
/// entre-temps ne change pas ce que l'auteur a validé.
#[derive(Clone, Debug)]
pub(super) struct Propre {
    pub fiche: Fiche,
    images: Option<std::sync::Arc<Images>>,
}
impl Propre {
    pub fn choisir(f: &Fiche, c: &Partage) -> Result<(Self, Ecran), String> {
        let images = Images::lire(f, None, c)?;
        let capture = Capture::nouvelle(images.doc.as_ref(), &images.originale, &images.rendu);
        let propre = Self {
            fiche: f.clone(),
            images: Some(std::sync::Arc::new(images)),
        };
        let ecran = Ecran {
            nom: f.nom.clone(),
            capture,
            masque_verifie: None,
        };
        Ok((propre, ecran))
    }
    fn rangee(dir: &Path, e: &Ecran) -> Self {
        let origine = Some(e.capture.origine.clone());
        Self {
            fiche: representation(dir, &e.nom, e.capture.document.is_some(), origine),
            images: None,
        }
    }
    fn lire(&self, e: &Ecran, c: &Partage) -> Result<std::sync::Arc<Images>, String> {
        match &self.images {
            Some(i) if e.capture.verifier(i.doc.as_ref(), &i.originale, &i.rendu) => Ok(i.clone()),
            Some(_) => Err(tr().mode_operatoire.guide_invalide.into()),
            None => Images::lire(&self.fiche, Some(&e.capture), c).map(std::sync::Arc::new),
        }
    }
}

#[derive(Debug)]
struct Images {
    doc: Option<Document>,
    originale: Vec<u8>,
    rendu: Vec<u8>,
}

impl Images {
    /// `attendue` : ce que la révision en a gardé. Sans elle, l'image se rend de nouveau.
    fn lire(
        f: &Fiche,
        attendue: Option<&Capture>,
        configuration: &Partage,
    ) -> Result<Self, String> {
        let t = &tr().mode_operatoire;
        let (doc, originale) = if f.avec_document {
            let ouvert = fichiers::ouvrir(&f.document)?;
            (
                Some(ouvert.document),
                std::sync::Arc::unwrap_or_clone(ouvert.png),
            )
        } else {
            let p = if attendue.is_some() {
                &f.originale
            } else {
                &f.visible
            };
            (None, fs::read(p).map_err(|e| e.to_string())?)
        };
        let rendu = if let Some(capture) = attendue {
            let png = fs::read(&f.visible).map_err(|e| e.to_string())?;
            if !capture.verifier(doc.as_ref(), &originale, &png) {
                return Err(t.guide_invalide.into());
            }
            png
        } else {
            let tampon = configuration.tampon(SortieDeLImage::Enregistrement);
            let image = match &doc {
                Some(d) => {
                    let origine = ccraft_coeur::OrigineChargee::charger(&d.origine, &originale)
                        .map_err(|e| e.to_string())?;
                    tampon.aplatir(&origine, d).map_err(|e| e.to_string())?
                }
                None => decoder_png(&originale).map_err(|e| e.to_string())?.image,
            };
            encoder_png(&image).map_err(|e| e.to_string())?
        };
        Ok(Self {
            doc,
            originale,
            rendu,
        })
    }

    fn ecrire(&self, dir: &Path) -> Result<(), String> {
        let faire = || -> std::io::Result<()> {
            fs::create_dir(dir)?;
            fs::create_dir(dir.join(".originaux"))?;
            disque::ecrire(&dir.join(".originaux/capture.png"), &self.originale)?;
            if let Some(mut doc) = self.doc.clone() {
                doc.origine.fichier = ".originaux/capture.png".into();
                disque::ecrire(&dir.join("capture.json"), doc.ecrire().as_bytes())?;
            }
            disque::ecrire(&dir.join("rendu.png"), &self.rendu)
        };
        faire().map_err(|e| e.to_string())
    }
    fn redessiner(&mut self, avant: u32, apres: u32, c: &Partage) -> Result<(), String> {
        let Some(doc) = &mut self.doc else {
            return Ok(());
        };
        numeros::redessiner(doc, avant, apres);
        let origine = ccraft_coeur::OrigineChargee::charger(&doc.origine, &self.originale)
            .map_err(|e| e.to_string())?;
        let image = c
            .tampon(SortieDeLImage::Enregistrement)
            .aplatir(&origine, doc)
            .map_err(|e| e.to_string())?;
        self.rendu = encoder_png(&image).map_err(|e| e.to_string())?;
        Ok(())
    }
    fn verifier_sortie(&self, c: &Partage) -> Result<(), String> {
        let image = decoder_png(&self.rendu).map_err(|e| e.to_string())?.image;
        crate::appli::partage::verifier_sortie(c, self.doc.as_ref(), &image)
    }
}

/// Le titre d'un guide et ses traductions, tels qu'une version les garde.
pub(super) struct Titre {
    pub texte: String,
    pub traductions: BTreeMap<String, TitreTraduit>,
}
impl From<&str> for Titre {
    fn from(texte: &str) -> Self {
        Self {
            texte: texte.into(),
            traductions: Default::default(),
        }
    }
}

pub(super) fn sauver(
    c: &Partage,
    id: String,
    parent: Option<String>,
    titre: Titre,
    etapes: &[Etape],
    fusion: Option<guide::fusion::Fusion>,
    valider: bool,
) -> Result<Version, String> {
    let generation = c.generation();
    let racine = racine(c)?;
    let t = &tr().mode_operatoire;
    let revision = identifiant();
    let date = Local::now();
    let mut guide = Guide {
        format: guide::FORMAT.into(),
        version: guide::VERSION,
        id,
        parent,
        revision: revision.clone(),
        date: format!("{} {}", date.format("%F"), date.format("%T")),
        titre: titre.texte,
        titres: titre.traductions,
        terme: t.etape.into(),
        etapes: vec![],
        fusion,
        approbation: None,
    };
    let temporaire = racine.join(format!(".revision-{revision}"));
    let dossier = racine.join(format!("revision-{revision}"));
    fs::create_dir_all(&racine).map_err(|e| e.to_string())?;
    fs::create_dir(&temporaire).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&temporaire, fs::Permissions::from_mode(0o700))
            .map_err(|e| e.to_string())?;
    }
    let mut operation = || {
        let mut redessinees = Vec::new();
        for etape in etapes {
            if !guide::identifiant_valide(&etape.id) {
                return Err(t.guide_invalide.to_string());
            }
            let mut images = if let Some(p) = &etape.variante {
                if p.prive || valider {
                    return Err(t.prive.into());
                }
                let image = c
                    .tampon(SortieDeLImage::Enregistrement)
                    .aplatir(&p.origine()?, &p.document)
                    .map_err(|e| e.to_string())?;
                Images {
                    doc: Some(p.document.clone()),
                    originale: (*p.png).clone(),
                    rendu: encoder_png(&image).map_err(|e| e.to_string())?,
                }
            } else {
                let gardee = etape.suivi.as_ref().map(|s| &s.info.capture);
                Images::lire(&etape.fiche, gardee, c)?
            };
            let mut info = if let Some(s) = &etape.suivi {
                let mut info = s.info.clone();
                if s.incident.is_some() {
                    info.etat = Etat::NonVerifiee;
                    info.approbation = None;
                }
                info
            } else {
                guide::Etape {
                    id: etape.id.clone(),
                    nom: etape.nom.clone(),
                    legende: etape.legende.clone(),
                    source: if etape.variante.is_some() {
                        guide::INTERNE.into()
                    } else {
                        source(&etape.fiche).to_owned()
                    },
                    capture: Capture::nouvelle(
                        images.doc.as_ref(),
                        &images.originale,
                        &images.rendu,
                    ),
                    etat: Etat::ARevoir,
                    approbation: None,
                    masque_verifie: None,
                    conflit: false,
                    parcours: etape.parcours.clone(),
                    ajout: None,
                    zone: match (&etape.variante, &images.doc) {
                        (Some(p), _) => p.zone.clone(),
                        (None, Some(d)) => crate::selection::DerniereZone::connue(&d.origine),
                        (None, None) => None,
                    }
                    .and_then(|z| serde_json::to_value(z).ok()),
                }
            };
            info.nom = etape.nom.clone();
            info.legende = etape.legende.clone();
            info.parcours = etape.parcours.clone();
            if let Some((avant, apres)) = etape.a_redessiner() {
                if valider {
                    return Err(t.revision_requise.into());
                }
                images.redessiner(avant, apres, c)?;
                let ancien = std::mem::replace(
                    &mut info.capture,
                    Capture::nouvelle(images.doc.as_ref(), &images.originale, &images.rendu),
                );
                if info.etat != Etat::NonVerifiee {
                    info.rouvrir();
                }
                redessinees.push((info.id.clone(), ancien.rendu, info.capture.rendu.clone()));
            }
            if valider {
                if info.analyser(None).1.is_some() || !source_intacte(&info) {
                    return Err(t.revision_requise.into());
                }
                images.verifier_sortie(c)?;
            }
            images.ecrire(&temporaire.join(&info.id))?;
            for (code, traduction) in &info.parcours.traductions {
                let Some(ecran) = &traduction.ecran else {
                    continue;
                };
                let propre = etape.ecrans.get(code).ok_or(t.guide_invalide)?;
                let images = propre.lire(ecran, c)?;
                if valider {
                    images.verifier_sortie(c)?;
                }
                images.ecrire(&temporaire.join(ImageLue::propre(&info, code, ecran).dossier))?;
            }
            guide.etapes.push(info);
        }
        // La même image, à son numéro près : le résultat qui la montre la retrouve. Son
        // étape a changé, elle se relit donc aussi.
        for (id, avant, apres) in &redessinees {
            for e in &mut guide.etapes {
                e.parcours.suivre_le_rendu(id, avant, apres);
            }
        }
        if valider && (!guide.approuver() || !super::markdown::intact(&guide)) {
            return Err(t.revision_requise.into());
        }
        let manifeste = guide.ecrire().map_err(|_| t.guide_invalide.to_owned())?;
        disque::ecrire(&temporaire.join(guide::MANIFESTE), manifeste.as_bytes())
            .map_err(|e| e.to_string())?;
        if c.generation() != generation || c.profils().confidentiel() {
            return Err(tr().partage.revoir.into());
        }
        disque::renommer(&temporaire, &dossier).map_err(|e| e.to_string())
    };
    if let Err(e) = operation() {
        let _ = fs::remove_dir_all(&temporaire);
        return Err(e);
    }
    let mut liens = vec![];
    for (n, e) in guide.etapes.iter().enumerate() {
        if let Some((r, f)) = bibliotheque::localiser(&e.source) {
            // La révision est écrite, avec sa copie de l'image. Une capture abîmée depuis n'a
            // plus de version à relier : l'échec annoncé ferait croire le brouillon perdu.
            let lisible = f.stamp().and_then(|s| f.lecture(&s));
            if !lisible.is_ok_and(|r| !r.erreur) {
                continue;
            }
            let usage = Usage {
                document: dossier.join(guide::MANIFESTE),
                lieu: (n + 1).to_string(),
                genre: ccraft_coeur::classement::Lien::Guide,
                version: e
                    .capture
                    .document
                    .clone()
                    .unwrap_or_else(|| e.capture.origine.clone()),
                approuve: None,
            };
            if rattacher(&r, &f, usage.clone()).is_err() {
                liens.push((r, f, usage));
            }
        }
    }
    Ok(Version {
        guide,
        dossier,
        liens,
    })
}

impl Dialogue {
    pub(super) fn ouvrir_version(&mut self, v: Version, inventaire: &Inventaire) {
        self.atelier.langue = None;
        self.titre = v.guide.titre.clone();
        self.titres = v.guide.titres.clone();
        let validee = v.guide.valide();
        self.etapes = v
            .guide
            .etapes
            .iter()
            .cloned()
            .map(|mut info| {
                let f = fiche(&v.dossier.join(&info.id), &info);
                let absente = |f: &Fiche| {
                    f.signature.is_none()
                        || !f.originale.is_file()
                        || (f.avec_document && !f.document.is_file())
                };
                let mut ecrans = BTreeMap::new();
                for (code, t) in &info.parcours.traductions {
                    if let Some(e) = &t.ecran {
                        let dir = v.dossier.join(ImageLue::propre(&info, code, e).dossier);
                        ecrans.insert(code.clone(), Propre::rangee(&dir, e));
                    }
                }
                let incident = if absente(&f) || ecrans.values().any(|e| absente(&e.fiche)) {
                    Some(Motif::InstantaneInvalide)
                } else {
                    retrouver(&mut info, inventaire)
                };
                if validee && incident.is_none() {
                    info.reprendre();
                }
                Etape {
                    id: info.id.clone(),
                    parcours: info.parcours.clone(),
                    nom: info.nom.clone(),
                    legende: info.legende.clone(),
                    suivi: Some(Suivi {
                        numerotee: numeros::numerotee(&info, &f.document),
                        info,
                        incident,
                    }),
                    fiche: f,
                    variante: None,
                    ecrans,
                }
            })
            .collect();
        self.atelier = Atelier {
            fusion: v.guide.fusion.clone(),
            version: Some(v),
            ..Default::default()
        };
        // Un brouillon d'avant la renumérotation peut porter des numéros croisés. Une
        // version validée reste telle qu'on l'a validée.
        if !validee {
            self.renumeroter();
        }
        self.echec = None;
        self.noter_ce_qui_est_garde();
    }

    pub(super) fn ouvrir_dossier(
        &mut self,
        dossier: PathBuf,
        inventaire: &Inventaire,
        c: &Partage,
    ) -> Result<(), String> {
        if self.atelier.prive || dossier.parent() != Some(racine(c)?.as_path()) {
            return Err(tr().mode_operatoire.prive.into());
        }
        let guide = lire(&dossier)?;
        let liens = vec![];
        self.ouvrir_version(
            Version {
                dossier,
                guide,
                liens,
            },
            inventaire,
        );
        Ok(())
    }

    pub(super) fn sauvegarder(&mut self, ctx: &egui::Context, c: &Partage, valider: bool) {
        if self.atelier.prive || self.en_cours() || self.etapes.is_empty() {
            return;
        }
        let version = self.atelier.version.as_ref().map(|v| &v.guide);
        let id = version.map(|g| g.id.clone()).unwrap_or_else(identifiant);
        let parent = version.map(|g| g.revision.clone());
        let titre = Titre {
            texte: self.titre_ou_defaut(),
            traductions: self.titres.clone(),
        };
        let etapes = self.etapes.clone();
        let fusion = self.atelier.fusion.clone();
        let c = c.clone();
        let (tx, rx) = mpsc::channel();
        let hote = ctx.viewport_id();
        let ctx = ctx.clone();
        self.echec = None;
        self.atelier.message = None;
        let travail = std::thread::Builder::new()
            .name("revision-guide".into())
            .spawn(move || {
                let ecrite = sauver(&c, id, parent, titre, &etapes, fusion, valider);
                let _ = tx.send(ecrite.map(Version::relier));
                ctx.request_repaint_of(hote);
            });
        match travail {
            Ok(_) => self.atelier.enregistrement = Some(rx),
            Err(e) => {
                self.rester();
                self.echec = Some(e.to_string())
            }
        }
    }

    pub(super) fn suivre_version(&mut self, inventaire: &Inventaire, c: &Partage) {
        if c.profils().confidentiel() {
            self.atelier.prive = true
        }
        let Some(travail) = &self.atelier.enregistrement else {
            return;
        };
        let resultat = match travail.try_recv() {
            Ok(r) => r,
            Err(TryRecvError::Disconnected) => Err(tr().mode_operatoire.interrompu.into()),
            Err(TryRecvError::Empty) => return,
        };
        self.atelier.enregistrement = None;
        match resultat {
            Ok(v) if !self.atelier.prive => {
                let serie = std::mem::take(&mut self.atelier.serie);
                let fermait = self.ferme_la_fenetre();
                let refuses = v.liens.len();
                self.ouvrir_version(v, inventaire);
                self.atelier.serie = serie;
                self.atelier.message = Some(tr().mode_operatoire.enregistre.into());
                if refuses > 0 {
                    // La version est écrite ; la fenêtre reste, pour le dire.
                    self.echec = Some((tr().mode_operatoire.liens_refuses)(refuses));
                } else if fermait {
                    self.reprendre_la_fermeture();
                }
            }
            Ok(_) => {
                self.rester();
                self.echec = Some(tr().mode_operatoire.prive.into())
            }
            Err(e) => {
                self.rester();
                self.atelier.serie = Default::default();
                self.echec = Some(e)
            }
        }
    }

    pub(super) fn version_prete(&self) -> bool {
        if self.atelier.prive
            || self.etapes.is_empty()
            || self.etapes.iter().any(|e| e.variante.is_some())
        {
            return false;
        }
        let Some(v) = &self.atelier.version else {
            return true;
        };
        v.guide.valide()
            && self.atelier.fusion == v.guide.fusion
            && self.titre_ou_defaut() == v.guide.titre
            && self.titres == v.guide.titres
            && self.etapes.len() == v.guide.etapes.len()
            && self.etapes.iter().zip(&v.guide.etapes).all(|(e, info)| {
                e.id == info.id
                    && e.legende == info.legende
                    && e.parcours == info.parcours
                    && e.suivi.as_ref().is_some_and(|s| {
                        s.incident.is_none()
                            && s.info.analyser(None).1.is_none()
                            && s.info.capture == info.capture
                            && s.info.ajout == info.ajout
                    })
            })
    }
}

/// Les rendus du guide, contrôlés, par le dossier où la révision les range.
pub(super) fn images_validees(
    etapes: &[Etape],
    c: &Partage,
) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let generation = c.generation();
    let mut png = BTreeMap::new();
    for e in etapes {
        let s = e
            .suivi
            .as_ref()
            .ok_or(tr().mode_operatoire.revision_requise)?;
        if s.info.analyser(s.incident).1.is_some()
            || e.legende != s.info.legende
            || !source_intacte(&s.info)
        {
            return Err(tr().mode_operatoire.revision_requise.into());
        }
        let images = Images::lire(&e.fiche, Some(&s.info.capture), c)?;
        images.verifier_sortie(c)?;
        png.insert(s.info.id.clone(), images.rendu);
        for (code, t) in &e.parcours.traductions {
            if let Some(ecran) = &t.ecran {
                let propre = (e.ecrans.get(code)).ok_or(tr().mode_operatoire.guide_invalide)?;
                let images = propre.lire(ecran, c)?;
                images.verifier_sortie(c)?;
                let lue = ImageLue::propre(&s.info, code, ecran);
                png.insert(lue.dossier, images.rendu.clone());
            }
        }
    }
    if c.generation() != generation || c.profils().confidentiel() {
        return Err(tr().partage.revoir.into());
    }
    Ok(png)
}
