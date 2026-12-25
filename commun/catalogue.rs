//! Stockage privé commun à l'éditeur et à ccraft. La lecture sans index
//! et les simulations n'ouvrent aucun fichier en écriture.
use ccraft_coeur::{
    Document, Emplacement, ImageRvba, OrigineChargee, TexteDeCapture, classement::*, decoder_png,
    empreinte_sha256, est_un_projet,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::UNIX_EPOCH,
};
pub type Resultat<T> = io::Result<T>;
fn refus() -> io::Error {
    io::Error::from(io::ErrorKind::InvalidData)
}
fn conflit() -> io::Error {
    io::Error::from(io::ErrorKind::AlreadyExists)
}
fn horloge() -> u64 {
    std::time::SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
const DOSSIER: &str = ".classement";
pub(crate) fn dossier(r: &Path) -> Resultat<PathBuf> {
    let d = r.join(DOSSIER);
    match fs::symlink_metadata(&d) {
        Ok(m) if m.is_dir() => Ok(d),
        Ok(_) => Err(refus()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(d),
        Err(e) => Err(e),
    }
}
pub(crate) fn preparer(r: &Path) -> Resultat<PathBuf> {
    let d = dossier(r)?;
    let mut b = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        b.mode(0o700);
    }
    match b.create(&d) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e),
    }
    dossier(r)
}
fn verifier(p: &Path) -> Resultat<bool> {
    match fs::symlink_metadata(p) {
        Ok(m) if m.is_file() => Ok(true),
        Ok(_) => Err(refus()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}
fn priver(o: &mut fs::OpenOptions) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        o.mode(0o600);
    }
    #[cfg(not(unix))]
    let _ = o;
}
/// Le verrou se lève à la main : fermer le fichier ne suffit pas quand un programme lancé
/// entre-temps en a hérité, jusqu'à son `exec`. L'écriture suivante serait refusée à tort.
#[derive(Debug)]
pub struct Verrou(fs::File);
impl Drop for Verrou {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}
pub(crate) fn verrou(d: &Path, nom: &str) -> Resultat<Verrou> {
    let p = d.join(nom);
    verifier(&p)?;
    let mut o = fs::OpenOptions::new();
    priver(&mut o);
    let f = o
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(p)?;
    f.try_lock().map_err(|_| conflit())?;
    Ok(Verrou(f))
}
pub(crate) fn deposer(p: &Path, s: &[u8]) -> Resultat<()> {
    verifier(p)?;
    let tmp = p.with_extension(format!(
        "{}-{}.tmp",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let mut options = fs::OpenOptions::new();
    priver(&mut options);
    let mut f = options.write(true).create_new(true).open(&tmp)?;
    let fin = f.write_all(s).and_then(|_| crate::disque::forcer(&f));
    drop(f);
    let fin = fin.and_then(|_| crate::disque::renommer(&tmp, p));
    if fin.is_err() {
        let _ = fs::remove_file(tmp);
    }
    fin
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fichier {
    format: String,
    version: u32,
    registre: Registre,
}
pub fn lire(r: &Path) -> Resultat<Registre> {
    let p = dossier(r)?.join("registre.json");
    if !verifier(&p)? {
        return Ok(Registre::default());
    }
    let f: Fichier = serde_json::from_slice(&fs::read(p)?)?;
    let mut ids = BTreeSet::new();
    if f.format != "capture-craft/classement"
        || f.version != 1
        || f.registre
            .fiches
            .iter()
            .any(|(c, s)| !ids.insert(&s.id) || !valide(&s.id) || emplacement(c).is_none())
    {
        return Err(refus());
    }
    Ok(f.registre)
}
fn valide(id: &str) -> bool {
    id.len() == 24 && id.bytes().all(|c| c.is_ascii_hexdigit())
}
/// Combien de fois ce programme a écrit chaque registre. Un guide, une composition ou l'éditeur
/// l'écrivent pendant qu'une fenêtre en montre une lecture : elle voit ainsi qu'elle a vieilli.
static ECRITURES: Mutex<BTreeMap<PathBuf, u64>> = Mutex::new(BTreeMap::new());
fn compteur() -> std::sync::MutexGuard<'static, BTreeMap<PathBuf, u64>> {
    ECRITURES.lock().unwrap_or_else(|e| e.into_inner())
}
/// `r` est un chemin résolu : [`modifier`] compte sous celui-là, d'où qu'on l'appelle.
pub fn ecritures(r: &Path) -> u64 {
    compteur().get(r).copied().unwrap_or_default()
}
pub fn toutes_les_ecritures() -> u64 {
    compteur().values().sum()
}
pub fn modifier<T>(r: &Path, operation: impl FnOnce(&mut Registre) -> Resultat<T>) -> Resultat<T> {
    let d = preparer(r)?;
    let _v = verrou(&d, "ecriture")?;
    let mut reg = lire(r)?;
    let v = operation(&mut reg)?;
    let f = Fichier {
        format: "capture-craft/classement".into(),
        version: 1,
        registre: reg,
    };
    deposer(&d.join("registre.json"), &serde_json::to_vec_pretty(&f)?)?;
    let resolu = fs::canonicalize(r).unwrap_or_else(|_| r.to_owned());
    *compteur().entry(resolu).or_default() += 1;
    Ok(v)
}
pub fn cle(r: &Path, p: &Path) -> Resultat<String> {
    let c = p
        .strip_prefix(r)
        .map_err(|_| refus())?
        .iter()
        .map(|s| s.to_str().ok_or_else(refus))
        .collect::<Resultat<Vec<_>>>()?
        .join("/");
    emplacement(&c).ok_or_else(refus)?;
    Ok(c)
}
fn emplacement(c: &str) -> Option<Emplacement> {
    if c.contains('\\') || c.split('/').any(|s| matches!(s, "" | "." | "..")) {
        return None;
    }
    Emplacement::de_l_image_visible(&c.split('/').collect::<Vec<_>>())
}
/// Ce que les quatre fichiers d'une capture disent d'elle.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Etat {
    /// Le document et l'original vont ensemble, ou l'image visible est seule.
    Entier,
    /// L'original n'est plus là, et le document qui reste le nomme : c'est ce que laisse une
    /// mise à la corbeille arrêtée en route, où l'original part le premier (ADR 0014).
    Interrompu,
    /// Un document voisin de l'image visible la prend peut-être pour son original.
    Voisin,
    /// Original remplacé, document illisible, reste sans explication.
    Douteux,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Fichiers {
    pub cle: String,
    pub projet: String,
    pub mois: String,
    pub nom: String,
    pub chemins: [PathBuf; 4],
}
impl Fichiers {
    pub fn de(r: &Path, p: &Path) -> Resultat<Self> {
        Self::nouveau(r, &cle(r, p)?)
    }
    pub fn nouveau(r: &Path, c: &str) -> Resultat<Self> {
        let e = emplacement(c).ok_or_else(refus)?;
        let sous = |v: Vec<String>| v.iter().fold(r.to_owned(), |p, n| p.join(n));
        Ok(Self {
            cle: c.into(),
            projet: e.projet().unwrap_or("").into(),
            mois: e.mois().into(),
            nom: e.nom().into(),
            chemins: [
                sous(e.image_originale()),
                sous(e.texte()),
                sous(e.document()),
                r.join(c),
            ],
        })
    }
    pub fn visible(&self) -> &Path {
        &self.chemins[3]
    }
    pub fn stamp(&self) -> Resultat<Stamp> {
        let mut stamp = Stamp::default();
        for (i, p) in self.chemins.iter().enumerate() {
            match fs::symlink_metadata(p) {
                Ok(m) if m.is_file() => {
                    let date = m
                        .modified()?
                        .duration_since(UNIX_EPOCH)
                        .map_err(|_| refus())?;
                    stamp.0[i] = Some((m.len(), date.as_secs(), date.subsec_nanos()));
                }
                Ok(_) => return Err(refus()),
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => return Err(e),
            }
        }
        Ok(stamp)
    }
    pub fn securiser(&self, r: &Path) -> Resultat<()> {
        for p in &self.chemins {
            let mut d = r.to_path_buf();
            for s in p.strip_prefix(r).map_err(|_| refus())?.iter() {
                d.push(s);
                match fs::symlink_metadata(&d) {
                    Ok(m) if m.is_symlink() => return Err(refus()),
                    Ok(_) => {}
                    Err(e) if e.kind() == io::ErrorKind::NotFound => break,
                    Err(e) => return Err(e),
                }
            }
        }
        Ok(())
    }
    /// Vérifier le lien avec l'original à partir des mêmes octets que le bilan.
    /// Un document voisin du PNG visible ne fait pas partie des quatre fichiers
    /// gérés. Il peut lui-même désigner le PNG comme son original.
    fn instantane(&self) -> Resultat<(String, Etat)> {
        let mut etat: [String; 4] = Default::default();
        let mut lie = false;
        let mut nomme = false;
        for (i, p) in self.chemins.iter().enumerate() {
            if verifier(p)? {
                let octets = fs::read(p)?;
                etat[i] = empreinte_sha256(&octets);
                if i == 2
                    && let Some(d) = std::str::from_utf8(&octets)
                        .ok()
                        .and_then(|json| Document::lire(json).ok())
                {
                    lie = d.origine.sha256 == etat[0];
                    nomme = self.chemins[0]
                        .file_name()
                        .is_some_and(|n| n == d.origine.fichier.as_str());
                }
            }
        }
        let isole = etat[..3].iter().all(String::is_empty);
        let genre = if verifier(&self.visible().with_extension("json"))? {
            Etat::Voisin
        } else if etat[3].is_empty() {
            Etat::Douteux
        } else if lie || isole {
            Etat::Entier
        } else if etat[0].is_empty() && nomme {
            Etat::Interrompu
        } else {
            Etat::Douteux
        };
        Ok((
            empreinte_sha256(&serde_json::to_vec(&(&self.cle, etat))?),
            genre,
        ))
    }
    pub fn rendu(&self) -> Resultat<(Vec<u8>, ImageRvba)> {
        let [origine, _, doc, visible] = &self.chemins;
        if !verifier(visible)? {
            return Err(refus());
        }
        let png = fs::read(visible)?;
        let image = if verifier(doc)? {
            let d = Document::lire(&fs::read_to_string(doc)?).map_err(|_| refus())?;
            if !verifier(origine)? || d.illustration.as_ref().is_some_and(|i| !i.validee(&d)) {
                return Err(refus());
            }
            let o =
                OrigineChargee::charger(&d.origine, &fs::read(origine)?).map_err(|_| refus())?;
            o.aplatir(&d).map_err(|_| refus())?
        } else {
            if verifier(origine)? || verifier(&visible.with_extension("json"))? {
                return Err(refus());
            }
            decoder_png(&png).map_err(|_| refus())?.image
        };
        Ok((png, image))
    }
    pub(crate) fn lecture(&self, stamp: &Stamp) -> Resultat<Releve> {
        let [_, texte, doc, visible] = &self.chemins;
        if stamp.0[2].is_none() {
            if stamp.0[0].is_some()
                || stamp.0[3].is_none()
                || verifier(&visible.with_extension("json"))?
            {
                return Err(refus());
            }
            let mut en_tete = [0u8; 24];
            use std::io::Read;
            fs::File::open(visible)?.read_exact(&mut en_tete)?;
            if !en_tete.starts_with(b"\x89PNG\r\n\x1a\n") {
                return Err(refus());
            }
            let dim = |p: usize| u32::from_be_bytes(en_tete[p..p + 4].try_into().unwrap());
            return Ok(Releve {
                version: empreinte_sha256(&fs::read(visible)?),
                dimensions: Some((dim(16), dim(20))),
                ..Default::default()
            });
        }
        let d = Document::lire(&fs::read_to_string(doc)?).map_err(|_| refus())?;
        let mut releve = Releve::document(&d);
        if stamp.0[0].is_none() || stamp.0[3].is_none() {
            releve.erreur = true;
        }
        if stamp.0[1].is_some() {
            releve.texte = match fs::read_to_string(texte)
                .ok()
                .as_deref()
                .and_then(TexteDeCapture::lire)
            {
                Some(t) if t.vaut_pour(&d.origine.sha256) => Lecture::Lue(normaliser(t.texte())),
                Some(_) => Lecture::Perimee,
                None => Lecture::Echec,
            };
        }
        Ok(releve)
    }
}
#[derive(Serialize, Deserialize, Default, PartialEq, Eq, Clone, Debug)]
pub struct Stamp(pub [Option<(u64, u64, u32)>; 4]);
#[derive(Serialize, Deserialize, Default)]
pub struct Index {
    version: u32,
    entrees: BTreeMap<String, (Stamp, Releve)>,
    #[serde(skip)]
    lus: BTreeSet<String>,
    #[serde(skip)]
    pub changements: usize,
}
impl Index {
    pub fn lire(r: &Path) -> Self {
        let charger = || -> Resultat<Self> {
            let f = dossier(r)?.join("index.json");
            if !verifier(&f)? || fs::metadata(&f)?.len() > 256 * 1024 * 1024 {
                return Err(refus());
            }
            let bytes = fs::read(f)?;
            let (empreinte, json) = bytes.split_at_checked(64).ok_or_else(refus)?;
            if empreinte != empreinte_sha256(json).as_bytes() {
                return Err(refus());
            }
            let i: Self = serde_json::from_slice(json)?;
            if i.version != 1 {
                return Err(refus());
            }
            Ok(i)
        };
        charger().unwrap_or_default()
    }
    pub fn marques(&self, c: &str) -> Option<&Stamp> {
        self.entrees.get(c).map(|(s, _)| s)
    }
    pub fn mettre_a_jour(&mut self, f: &Fichiers, aspect: bool) -> Releve {
        self.lus.insert(f.cle.clone());
        let Ok(stamp) = f.stamp() else {
            self.entrees.remove(&f.cle);
            self.changements += 1;
            return Releve {
                erreur: true,
                ..Default::default()
            };
        };
        if let Some((s, r)) = self.entrees.get(&f.cle)
            && s == &stamp
            && (stamp.0[2].is_some()
                || matches!(verifier(&f.visible().with_extension("json")), Ok(false)))
            && !r.erreur
            && (!aspect || r.aspect.is_some())
        {
            return r.clone();
        }
        let mut r = f.lecture(&stamp).unwrap_or_else(|_| Releve {
            erreur: true,
            ..Default::default()
        });
        r.indexer(&f.nom, &f.projet, &f.mois);
        if aspect && !r.erreur {
            match f.rendu() {
                Ok((p, i)) => r.aspect = Some(Aspect::nouveau(&i, &p)),
                Err(_) => r.erreur = true,
            }
        }
        self.changements += 1;
        if self.entrees.len() < 120_000 || self.entrees.contains_key(&f.cle) {
            self.entrees.insert(f.cle.clone(), (stamp, r.clone()));
        }
        r
    }
    pub fn enregistrer(mut self, r: &Path) -> Resultat<()> {
        if self.changements == 0 && self.entrees.len() == self.lus.len() {
            return Ok(());
        }
        self.entrees.retain(|c, _| self.lus.contains(c));
        self.version = 1;
        let d = preparer(r)?;
        let _garde = verrou(&d, "indexation")?;
        let mut buf = vec![0; 64];
        serde_json::to_writer(&mut buf, &self)?;
        let h = empreinte_sha256(&buf[64..]);
        buf[..64].copy_from_slice(h.as_bytes());
        if buf.len() > 256 * 1024 * 1024 {
            return Err(refus());
        }
        deposer(&d.join("index.json"), &buf)
    }
}

/// Seul le processus qui détient le verrou de l'image peut la déplacer.
/// Les lectures seules ne créent pas de fichier, même lors d'une simulation.
pub fn garder(r: &Path, f: &Fichiers) -> Resultat<Verrou> {
    verrou(
        &preparer(r)?,
        &format!("ouvert-{}", empreinte_sha256(f.cle.as_bytes())),
    )
}
fn occupe(r: &Path, f: &Fichiers) -> Resultat<bool> {
    let p = dossier(r)?.join(format!("ouvert-{}", empreinte_sha256(f.cle.as_bytes())));
    if !verifier(&p)? {
        return Ok(false);
    }
    let v = Verrou(fs::OpenOptions::new().read(true).write(true).open(p)?);
    Ok(v.0.try_lock().is_err())
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub id: String,
    pub cle: String,
    pub etat: String,
    pub fichiers: String,
    pub action: Modification,
    pub destination: Option<Fichiers>,
    pub bloque: bool,
    pub manuel: bool,
}
pub fn plan(
    r: &Path,
    reg: &Registre,
    f: &Fichiers,
    m: &Modification,
    manuel: bool,
) -> Resultat<Plan> {
    f.securiser(r)?;
    let id = reg.identite(&f.cle);
    let s = reg.fiches.get(&f.cle);
    let mut bloque =
        occupe(r, f)? || !verifier(f.visible())? || (!manuel && s.is_some_and(|s| s.infos.manuel));
    let destination = if let Some(p) = &m.projet
        && p != &f.projet
    {
        if !p.is_empty() && !est_un_projet(p) {
            return Err(refus());
        }
        let nom = f
            .visible()
            .file_name()
            .and_then(|v| v.to_str())
            .ok_or_else(refus)?;
        let c = if p.is_empty() {
            format!("{}/{nom}", f.mois)
        } else {
            format!("{p}/{}/{nom}", f.mois)
        };
        let d = Fichiers::nouveau(r, &c)?;
        d.securiser(r)?;
        bloque |= d.stamp()?.0.iter().any(Option::is_some)
            || verifier(&d.visible().with_extension("json"))?
            || reg.fiches.contains_key(&c)
            || s.is_some_and(|v| v.usages.iter().any(|u| !u.document.is_file()));
        Some(d)
    } else {
        None
    };
    let (fichiers, entier) = f.instantane()?;
    bloque |= entier != Etat::Entier;
    let etat = empreinte_sha256(&serde_json::to_vec(&(
        &id,
        &fichiers,
        s,
        m,
        manuel,
        bloque,
        &reg.regles,
    ))?);
    Ok(Plan {
        id,
        cle: f.cle.clone(),
        etat,
        fichiers,
        action: m.clone(),
        destination,
        bloque,
        manuel,
    })
}
fn deplacer(f: &Fichiers, d: &Fichiers) -> Resultat<()> {
    let mut faits = Vec::new();
    let mut operation = || -> Resultat<()> {
        for (src, dst) in f.chemins.iter().zip(&d.chemins) {
            if verifier(dst)? {
                return Err(conflit());
            }
            if !verifier(src)? {
                continue;
            }
            fs::create_dir_all(dst.parent().ok_or_else(refus)?)?;
            // Même volume. La création exclusive protège le nom jusqu'au dernier instant.
            fs::hard_link(src, dst)?;
            if let Err(e) = fs::remove_file(src) {
                let _ = fs::remove_file(dst);
                return Err(e);
            }
            faits.push((src, dst));
        }
        Ok(())
    };
    if let Err(e) = operation() {
        for (src, dst) in faits.into_iter().rev() {
            fs::hard_link(dst, src)?;
            fs::remove_file(dst)?;
        }
        return Err(e);
    }
    Ok(())
}
pub fn appliquer(r: &Path, p: &Plan) -> Resultat<PathBuf> {
    let f = Fichiers::nouveau(r, &p.cle)?;
    let mut garde = None;
    let mut bouge = false;
    let resultat = modifier(r, |reg| {
        let nouveau = plan(r, reg, &f, &p.action, p.manuel)?;
        if p.bloque || &nouveau != p {
            return Err(conflit());
        }
        garde = Some(garder(r, &f)?);
        let (etat, entier) = f.instantane()?;
        if entier != Etat::Entier || etat != p.fichiers {
            return Err(conflit());
        }
        let suivi = reg.suivi(&f.cle);
        suivi.avant = Some(suivi.infos.clone());
        p.action.appliquer(&mut suivi.infos, p.manuel);
        if let Some(d) = &p.destination {
            deplacer(&f, d)?;
            bouge = true;
            let s = reg.fiches.remove(&p.cle).ok_or_else(refus)?;
            reg.fiches.insert(d.cle.clone(), s);
            for v in reg.deplacements.values_mut() {
                if *v == p.cle {
                    *v = d.cle.clone()
                }
            }
            reg.deplacements.remove(&d.cle);
            reg.deplacements.insert(p.cle.clone(), d.cle.clone());
            Ok(d.visible().to_owned())
        } else {
            Ok(f.visible().to_owned())
        }
    });
    if resultat.is_err()
        && bouge
        && let Some(d) = &p.destination
    {
        deplacer(d, &f)?;
    }
    resultat
}
pub fn observer(r: &Path, f: &Fichiers, garder_image: bool) -> Resultat<()> {
    let stamp = f.stamp()?;
    let releve = f.lecture(&stamp)?;
    if releve.erreur {
        return Err(refus());
    }
    modifier(r, |reg| {
        let s = reg.suivi(&f.cle);
        if garder_image {
            let (_, image) = f.rendu()?;
            if stamp != f.stamp()? {
                return Err(conflit());
            }
            let d = preparer(r)?;
            let p = d.join(format!("{}-{}.png", s.id, releve.version));
            deposer(&p, &ccraft_coeur::encoder_png(&image).map_err(|_| refus())?)?;
        }
        s.relever(&releve, horloge());
        Ok(())
    })
}
pub fn image_version(r: &Path, f: &Fichiers, s: &Suivi, v: &Version) -> Resultat<ImageRvba> {
    let releve = f.lecture(&f.stamp()?)?;
    if releve.erreur || releve.masques != v.masques {
        return Err(refus());
    }
    if v.id == releve.version {
        return Ok(f.rendu()?.1);
    }
    let p = version_gardee(r, s, v)?.ok_or_else(refus)?;
    Ok(decoder_png(&fs::read(p)?).map_err(|_| refus())?.image)
}
pub fn rattacher(r: &Path, f: &Fichiers, usage: Usage) -> Resultat<()> {
    let releve = f.lecture(&f.stamp()?)?;
    if releve.erreur {
        return Err(refus());
    }
    modifier(r, |reg| {
        let s = reg.suivi(&f.cle);
        s.relever(&releve, horloge());
        s.usages.retain(|u| {
            !(u.genre == usage.genre && u.document == usage.document && u.lieu == usage.lieu)
        });
        s.usages.push(usage);
        Ok(())
    })
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Volume {
    pub octets: u64,
    pub fichiers: usize,
    pub partages: usize,
    pub incomplet: bool,
}
#[derive(Default)]
pub struct Comptage {
    #[cfg(unix)]
    vus: BTreeSet<(u64, u64)>,
}
impl Comptage {
    pub fn compter(&mut self, chemins: &[PathBuf]) -> Volume {
        let mut v = Volume::default();
        for p in chemins {
            match fs::symlink_metadata(p) {
                Ok(m) if m.is_file() => {
                    v.fichiers += 1;
                    #[cfg(unix)]
                    {
                        use std::os::unix::fs::MetadataExt;
                        if m.nlink() > 1 {
                            v.partages += 1;
                            if !self.vus.insert((m.dev(), m.ino())) {
                                continue;
                            }
                        }
                    }
                    v.octets += m.len();
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                _ => v.incomplet = true,
            }
        }
        v
    }
}
/// L'image d'une version que quelqu'un a conservée. Les versions relevées quand on enregistre
/// une annotation n'en ont pas : elles ne sont qu'une ligne du registre.
pub fn version_gardee(r: &Path, s: &Suivi, v: &Version) -> Resultat<Option<PathBuf>> {
    if !valide(&s.id) || v.id.len() != 64 || !v.id.bytes().all(|x| x.is_ascii_hexdigit()) {
        return Err(refus());
    }
    let p = dossier(r)?.join(format!("{}-{}.png", s.id, v.id));
    Ok(verifier(&p)?.then_some(p))
}
/// Les fichiers d'une capture, l'image visible en dernier (ADR 0014) : tant qu'elle est là,
/// une mise à la corbeille arrêtée en route se voit et se reprend.
pub fn chemins(r: &Path, f: &Fichiers, s: Option<&Suivi>) -> Resultat<Vec<PathBuf>> {
    let [originale, texte, document, visible] = f.chemins.clone();
    let mut chemins = vec![originale, texte, document];
    if let Some(s) = s {
        for v in &s.versions {
            if let Some(p) = version_gardee(r, s, v)?
                && !chemins.contains(&p)
            {
                chemins.push(p)
            }
        }
    }
    chemins.push(visible);
    Ok(chemins)
}
/// Ce qui retient une capture hors de la corbeille. Chaque motif se lève autrement : la
/// fenêtre le nomme, plutôt qu'un refus dont on ne sait pas sortir.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motif {
    Ouverte,
    Utilisee,
    LienRompu,
    VersionGardee,
    Favorite,
    EnPile,
    Voisin,
    Douteuse,
    Illisible,
    Bibliotheque,
}
/// Ce qui protège une capture, quel que soit l'état de ses fichiers : l'éditeur qui la tient,
/// les usages connus, les versions que quelqu'un a conservées, le favori et la pile. Une
/// version que l'annotation a remplacée d'elle-même n'en est pas : rien n'en est gardé, et
/// elle fermerait la corbeille à toute capture annotée.
pub fn protections(r: &Path, reg: &Registre, f: &Fichiers) -> Resultat<Vec<Motif>> {
    let mut motifs = vec![];
    if occupe(r, f)? {
        motifs.push(Motif::Ouverte);
    }
    if let Some(s) = reg.fiches.get(&f.cle) {
        if s.usages.iter().any(|u| u.document.is_file()) {
            motifs.push(Motif::Utilisee);
        }
        if s.usages.iter().any(|u| !u.document.is_file()) {
            motifs.push(Motif::LienRompu);
        }
        for v in &s.versions {
            if version_gardee(r, s, v)?.is_some() {
                motifs.push(Motif::VersionGardee);
                break;
            }
        }
        if s.infos.favori {
            motifs.push(Motif::Favorite);
        }
    }
    if reg.piles.iter().any(|p| p.contains(&reg.identite(&f.cle))) {
        motifs.push(Motif::EnPile);
    }
    Ok(motifs)
}
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Bilan {
    pub etat: String,
    pub volume: Volume,
    /// Pourquoi la capture reste. Vide, elle peut partir une fois confirmée.
    pub motifs: Vec<Motif>,
    /// Une suppression s'est arrêtée en route : la confirmer jette ce qui reste.
    pub reprise: bool,
    pub chemins: Vec<PathBuf>,
}
impl Bilan {
    pub fn bloque(&self) -> bool {
        !self.motifs.is_empty()
    }
}
pub fn bilan(r: &Path, reg: &Registre, f: &Fichiers) -> Resultat<Bilan> {
    f.securiser(r)?;
    let s = reg.fiches.get(&f.cle);
    let chemins = chemins(r, f, s)?;
    let volume = Comptage::default().compter(&chemins);
    let (fichiers, entier) = f.instantane()?;
    let mut motifs = protections(r, reg, f)?;
    match entier {
        Etat::Entier | Etat::Interrompu => {}
        Etat::Voisin => motifs.push(Motif::Voisin),
        Etat::Douteux => motifs.push(Motif::Douteuse),
    }
    if volume.incomplet || volume.fichiers == 0 {
        motifs.push(Motif::Illisible);
    }
    let bloque = !motifs.is_empty();
    let etat = empreinte_sha256(&serde_json::to_vec(&(fichiers, s, &volume, bloque))?);
    Ok(Bilan {
        etat,
        volume,
        motifs,
        reprise: entier == Etat::Interrompu,
        chemins,
    })
}

/// Seuls les déplacements enregistrés autorisent à suivre une autre source.
/// Une simple ressemblance, même parfaite, ne change pas le lien.
pub fn resoudre(p: &Path) -> PathBuf {
    if p.exists() {
        return p.to_owned();
    }
    for a in p.ancestors().skip(1).take(4) {
        let Some(r) = a
            .parent()
            .filter(|_| a.file_name().is_some_and(|s| s == ".originaux"))
        else {
            continue;
        };
        let Ok(rel) = p.strip_prefix(r) else { continue };
        let parties: Vec<_> = rel.iter().filter_map(|s| s.to_str()).collect();
        let Some(e) = Emplacement::du_document(&parties) else {
            continue;
        };
        let cle = e.image_visible().join("/");
        if let Ok(reg) = lire(r)
            && let Some(c) = reg.deplacements.get(&cle)
            && reg.fiches.contains_key(c)
            && let Ok(f) = Fichiers::nouveau(r, c)
            && f.securiser(r).is_ok()
            && f.chemins[2].is_file()
        {
            return f.chemins[2].clone();
        }
    }
    p.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Un programme lancé pendant l'écriture hérite du descripteur jusqu'à son `exec` :
    /// une copie du descripteur, comme ici. Le verrou ne doit pas lui survivre.
    #[test]
    fn le_verrou_ne_survit_pas_dans_un_programme_lance_entre_temps() {
        let d = std::env::temp_dir().join(format!("catalogue-verrou-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let v = verrou(&d, "ecriture").unwrap();
        assert!(verrou(&d, "ecriture").is_err());
        let heritee = v.0.try_clone().unwrap();
        drop(v);
        assert!(verrou(&d, "ecriture").is_ok());
        drop(heritee);
        fs::remove_dir_all(d).unwrap();
    }

    /// Un antivirus relit `registre.json` juste après son écriture : le classement ne se perd
    /// pas pour autant.
    #[cfg(windows)]
    #[test]
    fn un_fichier_lache_a_temps_se_remplace() {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_SHARE_READ: u32 = 1;
        let d = std::env::temp_dir().join(format!("catalogue-tenu-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let p = d.join("registre.json");
        fs::write(&p, "ancien").unwrap();
        let tenu = fs::OpenOptions::new()
            .read(true)
            .share_mode(FILE_SHARE_READ)
            .open(&p)
            .unwrap();
        let lacher = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(120));
            drop(tenu);
        });
        deposer(&p, b"nouveau").unwrap();
        lacher.join().unwrap();
        assert_eq!(fs::read_to_string(&p).unwrap(), "nouveau");
        fs::remove_dir_all(d).unwrap();
    }
}
