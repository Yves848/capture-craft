//! Frontière locale commune aux deux interfaces. Un plan ne remplace jamais un fichier.
//! Le journal privé ne contient que des noms relatifs et des empreintes, aucun pixel.
use ccraft_coeur::{ImageRvba, diffusion::*, empreinte_sha256 as hash, encoder_png};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    path::{Component, Path, PathBuf},
    time::SystemTime,
};
const MIO: usize = 1024 * 1024;
type Empreintes = BTreeMap<PathBuf, String>;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Destination {
    pub nom: String,
    pub style: Style,
    pub cible: Cible,
}
impl Default for Destination {
    fn default() -> Self {
        Self {
            nom: "capture".into(),
            style: Style::Simple,
            cible: Cible::Markdown,
        }
    }
}
#[derive(Clone, Debug)]
pub struct Image {
    pub pixels: ImageRvba,
    pub fichier: Option<PathBuf>,
    pub origine: String,
}
impl Image {
    pub fn ouvrir(p: &Path) -> Bilan<Self> {
        let s = crate::diffusion::charger(p).map_err(|_| Refus::Source)?;
        let pixels = opaque(s.image)?;
        Ok(Self {
            origine: s.empreinte,
            pixels,
            fichier: Some(p.to_owned()),
        })
    }
    pub fn verifier(&self) -> Bilan<()> {
        if let Some(p) = &self.fichier
            && Self::ouvrir(p)?.origine != self.origine
        {
            return Err(Refus::Conflit);
        }
        Ok(())
    }
}
pub fn opaque(im: ImageRvba) -> Bilan<ImageRvba> {
    if im.octets().as_chunks::<4>().0.iter().any(|p| p[3] != 255) {
        presenter(&im, Style::Simple)
    } else {
        Ok(im)
    }
}
pub fn racine(p: &Path) -> Bilan<PathBuf> {
    let p = fs::canonicalize(p).map_err(|_| Refus::Source)?;
    if !p.is_dir()
        || p.parent().is_none()
        || p.to_str().is_none()
        || p.components()
            .any(|c| c.as_os_str().eq_ignore_ascii_case(".originaux"))
    {
        return Err(Refus::Protege);
    }
    Ok(p)
}
fn relatif(p: &Path) -> bool {
    !p.as_os_str().is_empty() && p.to_str().is_some() && p.components().all(|c|matches!(c,Component::Normal(n) if !n.to_string_lossy().starts_with('.')&&!n.to_string_lossy().contains([':', '\\'])))
}
fn chemin(base: &Path, rel: &Path) -> Bilan<PathBuf> {
    if !relatif(rel) {
        return Err(Refus::Protege);
    }
    let p = base.join(rel);
    let parent = p.parent().ok_or(Refus::Source)?;
    if fs::canonicalize(parent).as_deref().ok() != Some(parent) {
        return Err(Refus::Protege);
    }
    Ok(p)
}
fn lire(p: &Path, max: usize) -> Bilan<Vec<u8>> {
    let meta = fs::symlink_metadata(p).map_err(|_| Refus::Source)?;
    if !meta.is_file() || meta.len() > max as u64 {
        return Err(Refus::Limite);
    }
    let mut octets = Vec::new();
    fs::File::open(p)
        .and_then(|f| f.take(max as u64 + 1).read_to_end(&mut octets))
        .map_err(|_| Refus::Source)?;
    if octets.len() > max {
        return Err(Refus::Limite);
    }
    Ok(octets)
}
fn absente(p: &Path) -> bool {
    fs::symlink_metadata(p).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
}
// Une référence peut manquer jusque dans un sous-dossier absent. S'arrêter au
// premier maillon manquant et ne jamais suivre un lien pour qualifier son état.
fn manquante(base: &Path, rel: &Path) -> bool {
    if !relatif(rel) {
        return false;
    }
    let mut p = base.to_owned();
    for c in rel.components() {
        p.push(c);
        match fs::symlink_metadata(&p) {
            Ok(m) if m.is_dir() && fs::canonicalize(&p).ok().as_ref() == Some(&p) => (),
            Err(e) => return e.kind() == std::io::ErrorKind::NotFound,
            _ => return false,
        }
    }
    false
}
fn verifier_garde(base: &Path, rel: &Path, h: &str) -> Bilan<()> {
    let intact = if h.is_empty() {
        manquante(base, rel)
    } else {
        lire(&chemin(base, rel)?, 64 * MIO).is_ok_and(|b| hash(&b) == h)
    };
    if intact { Ok(()) } else { Err(Refus::Conflit) }
}
fn json<T: Serialize>(s: &T) -> Bilan<Vec<u8>> {
    serde_json::to_vec(s).map_err(|_| Refus::Journal)
}
fn maintenant() -> u128 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}
fn prive_dir(p: &Path) -> Bilan<()> {
    let mut b = fs::DirBuilder::new();
    b.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        b.mode(0o700);
    }
    b.create(p).map_err(|_| Refus::Journal)?;
    if !fs::symlink_metadata(p).is_ok_and(|m| m.is_dir()) {
        return Err(Refus::Journal);
    }
    Ok(())
}
fn neuf(p: &Path, b: &[u8]) -> Bilan<()> {
    crate::studio::disque::ecrire(p, b).map_err(|_| Refus::Destination)
}
fn date_nom(p: &Path, nom: &str, ext: &str, reserves: &BTreeSet<PathBuf>) -> Bilan<PathBuf> {
    for n in 1..=999 {
        let f = p.join(if n == 1 {
            format!("{nom}.{ext}")
        } else {
            format!("{nom}-{n}.{ext}")
        });
        if !reserves.contains(&f) && absente(&f) {
            return Ok(f);
        }
    }
    Err(Refus::Destination)
}
fn texte_nom(p: &Path) -> Bilan<&str> {
    p.file_name().and_then(|n| n.to_str()).ok_or(Refus::Nom)
}
fn extension(p: &Path, ext: &str) -> bool {
    p.extension().is_some_and(|s| s.eq_ignore_ascii_case(ext))
}
fn md(p: &Path) -> bool {
    extension(p, "md") || extension(p, "markdown")
}
fn resoudre(doc: &Path, url: &str) -> Option<PathBuf> {
    fichier_local(doc, url).filter(|p| extension(p, "png"))
}
fn fichier_local(doc: &Path, url: &str) -> Option<PathBuf> {
    // Les URL, liens réseau, fragments, chemins absolus ou hors racine ne sont jamais ouverts.
    if url.is_empty() || url.contains(['?', '#', ':', '\\']) || url.starts_with('/') {
        return None;
    }
    let mut buf = vec![];
    let mut it = url.bytes();
    while let Some(b) = it.next() {
        if b == b'%' {
            let code =
                (it.next()? as char).to_digit(16)? * 16 + (it.next()? as char).to_digit(16)?;
            buf.push(code as u8)
        } else {
            buf.push(b)
        }
    }
    let val = String::from_utf8(buf).ok()?;
    if val.starts_with('/') || val.contains([':', '\\']) || val.contains(char::is_control) {
        return None;
    }
    let mut local = doc.parent()?.to_owned();
    for c in Path::new(&val).components() {
        match c {
            Component::CurDir => (),
            Component::Normal(n) => local.push(n),
            Component::ParentDir if local.pop() => (),
            _ => return None,
        }
    }
    relatif(&local).then_some(local)
}
/// Le nom sous lequel le dossier connaît le fichier qu'un lien ouvre. macOS et Windows
/// ouvrent `billet.png` par `Billet.png`, macOS confond aussi les deux écritures d'un
/// accent : comparer les noms perdrait l'usage. `reel` interroge le disque, et seulement
/// quand le nom écrit n'est pas dans la liste.
fn nom_reel(
    lien: &Path,
    connu: impl Fn(&Path) -> bool,
    reel: impl FnOnce(&Path) -> Option<PathBuf>,
) -> Option<PathBuf> {
    if connu(lien) {
        return Some(lien.to_owned());
    }
    reel(lien).filter(|p| connu(p))
}
/// Le nom que le disque donne à un fichier, maillon par maillon, sans suivre de lien
/// symbolique.
fn sur_disque(base: &Path, rel: &Path) -> Option<PathBuf> {
    let mut reel = PathBuf::new();
    for c in rel.components() {
        let parent = base.join(&reel);
        let meta = fs::symlink_metadata(parent.join(c)).ok()?;
        if meta.is_symlink() {
            return None;
        }
        reel.push(nom_du_disque(&parent, Path::new(&c), &meta)?);
    }
    Some(reel)
}
/// Aucun système ne promet de rendre le nom enregistré quand on ouvre un fichier par un autre :
/// chercher dans le dossier l'entrée qui est ce fichier.
fn nom_du_disque(parent: &Path, nom: &Path, meta: &fs::Metadata) -> Option<std::ffi::OsString> {
    let entrees: Vec<_> = fs::read_dir(parent).ok()?.flatten().collect();
    entrees
        .iter()
        .find(|e| e.file_name() == nom)
        .or_else(|| entrees.iter().find(|e| meme_fichier(e, nom, meta)))
        .map(|e| e.file_name())
}
#[cfg(unix)]
fn meme_fichier(e: &fs::DirEntry, _: &Path, meta: &fs::Metadata) -> bool {
    use std::os::unix::fs::{DirEntryExt, MetadataExt};
    e.ino() == meta.ino()
}
/// Le fichier existe et aucune entrée ne porte ce nom exact : seule la casse les sépare.
#[cfg(not(unix))]
fn meme_fichier(e: &fs::DirEntry, nom: &Path, _: &fs::Metadata) -> bool {
    e.file_name().to_string_lossy().to_uppercase() == nom.to_string_lossy().to_uppercase()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Etat {
    ARevoir,
    Actuelle,
    Deplacee,
    Absente,
    Ambigue,
    Modifiee,
    Figee,
}
#[derive(Clone, Debug)]
pub struct Usage {
    pub document: PathBuf,
    pub reference: Reference,
    pub image: PathBuf,
    pub etat: Etat,
    pub retrouvee: Option<PathBuf>,
    pub alt: String,
    pub legende: String,
    pub choisi: bool,
    pub rattache: bool,
}
impl Usage {
    pub fn permis(&self) -> bool {
        match self.etat {
            Etat::Figee | Etat::Actuelle => false,
            Etat::ARevoir => true,
            _ => self.rattache,
        }
    }
}
pub struct Inventaire {
    pub base: PathBuf,
    pub usages: Vec<Usage>,
    pub documents: BTreeMap<PathBuf, String>,
    gardes: Empreintes,
    pub ignores: usize,
}
fn fichiers(base: &Path) -> Bilan<(Vec<PathBuf>, usize)> {
    let mut file = vec![PathBuf::new()];
    let mut resultat = vec![];
    let mut ignores = 0;
    let mut visites = 0;
    while let Some(parent) = file.pop() {
        for e in fs::read_dir(base.join(&parent)).map_err(|_| Refus::Source)? {
            visites += 1;
            if visites > 25000 {
                return Err(Refus::Limite);
            }
            let e = e.map_err(|_| Refus::Source)?;
            let p = parent.join(e.file_name());
            if !relatif(&p) {
                continue;
            }
            let ty = e.file_type().map_err(|_| Refus::Source)?;
            if ty.is_symlink() || fs::canonicalize(e.path()).ok().as_ref() != Some(&e.path()) {
                ignores += 1;
                continue;
            }
            if ty.is_dir() {
                if p.components().count() > 24 {
                    return Err(Refus::Limite);
                }
                file.push(p)
            } else if ty.is_file() && (md(&p) || extension(&p, "png")) {
                resultat.push(p);
            }
        }
    }
    resultat.sort();
    Ok((resultat, ignores))
}
fn empreinte_pixels(im: &ImageRvba) -> String {
    format!("{}x{}-{}", im.largeur(), im.hauteur(), hash(im.octets()))
}
pub fn chercher(
    base: &Path,
    avant: &ImageRvba,
    apres: &ImageRvba,
    prive: &Path,
) -> Bilan<Inventaire> {
    let base = racine(base)?;
    let (liste, mut ignores) = fichiers(&base)?;
    let (ancien, nouveau) = (empreinte_pixels(avant), empreinte_pixels(apres));
    let mut images = BTreeMap::new();
    let mut gardes = Empreintes::new();
    let mut correspondances = vec![];
    let mut documents = BTreeMap::new();
    let mut taille = 0;
    let mut connues = Empreintes::new();
    let mut actuelles = Empreintes::new();
    let mut preuves = BTreeSet::new();
    for (_, j) in historique(&base, prive)?
        .into_iter()
        .rev()
        .filter(|(_, j)| !j.annule)
    {
        for (f, h) in j.crees {
            if j.operation == "ticket" || j.operation == "complement" {
                preuves.insert(f.clone());
            }
            if extension(&f, "png") {
                if j.source == ancien {
                    connues.insert(f.clone(), h.clone());
                }
                if j.source == nouveau {
                    actuelles.insert(f, h);
                }
            }
        }
    }
    let mut pixels = 0u64;
    let presents: BTreeSet<_> = liste.iter().cloned().collect();
    for p in liste {
        let b = lire(&chemin(&base, &p)?, if md(&p) { 4 * MIO } else { 64 * MIO })?;
        taille += b.len();
        if taille > 512 * MIO {
            return Err(Refus::Limite);
        }
        if md(&p) {
            if documents.len() >= 2000 {
                return Err(Refus::Limite);
            }
            documents.insert(p, String::from_utf8(b).map_err(|_| Refus::Source)?);
        } else {
            if b.len() < 24 || !b.starts_with(b"\x89PNG\r\n\x1a\n") {
                if connues.contains_key(&p) {
                    gardes.insert(p.clone(), hash(&b));
                    images.insert(p, Etat::Modifiee);
                } else {
                    ignores += 1;
                }
                continue;
            }
            let w = u32::from_be_bytes(b[16..20].try_into().unwrap()) as u64;
            let h = u32::from_be_bytes(b[20..24].try_into().unwrap()) as u64;
            if w * h > 48 * 1024 * 1024 || pixels + w * h > 512 * 1024 * 1024 {
                return Err(Refus::Limite);
            }
            pixels += w * h;
            let empreinte = hash(&b);
            let identique = connues.get(&p) == Some(&empreinte);
            let identite = if (w, h) == (avant.largeur() as u64, avant.hauteur() as u64)
                || (w, h) == (apres.largeur() as u64, apres.hauteur() as u64)
            {
                ccraft_coeur::decoder_png(&b)
                    .ok()
                    .and_then(|d| opaque(d.image).ok())
                    .map(|i| empreinte_pixels(&i))
                    .unwrap_or_default()
            } else {
                String::new()
            };
            let etat = if identite == nouveau || actuelles.get(&p) == Some(&empreinte) {
                Some(Etat::Actuelle)
            } else if identique || identite == ancien {
                correspondances.push(p.clone());
                Some(Etat::ARevoir)
            } else if connues.contains_key(&p) {
                Some(Etat::Modifiee)
            } else {
                None
            };
            if let Some(etat) = etat {
                gardes.insert(p.clone(), empreinte);
                images.insert(p, etat);
            }
        }
    }
    let mut usages = vec![];
    for (p, s) in &documents {
        let nom = texte_nom(p)?.to_ascii_lowercase();
        let fige = preuves.contains(p)
            || nom == "ticket.md"
            || nom.starts_with("ticket-")
            || nom.starts_with("complement-");
        for r in references(s)? {
            let Some(lien) = resoudre(p, &r.url) else {
                ignores += 1;
                continue;
            };
            let img = nom_reel(&lien, |f| presents.contains(f), |f| sur_disque(&base, f));
            // Une image du dossier sans rapport avec les deux captures n'est pas un usage.
            if img.as_ref().is_some_and(|f| !images.contains_key(f)) {
                continue;
            }
            let img = img.unwrap_or(lien);
            let mut retrouvee = None;
            let mut etat = if let Some(etat) = images.get(&img) {
                *etat
            } else if manquante(&base, &img) {
                gardes.insert(img.clone(), String::new());
                // Sans preuve de la destination antérieure, un nom ressemblant
                // n'est pas une identité. Toute réparation exige un rattachement.
                if connues.contains_key(&img)
                    || correspondances
                        .iter()
                        .any(|v| v.file_name() == img.file_name())
                {
                    match correspondances.as_slice() {
                        [unique] => {
                            retrouvee = Some(unique.clone());
                            Etat::Deplacee
                        }
                        [] => Etat::Absente,
                        _ => Etat::Ambigue,
                    }
                } else {
                    Etat::Absente
                }
            } else {
                // Un fichier que l'analyse n'a pas pu rattacher à sa liste se compte.
                ignores += 1;
                continue;
            };
            if fige {
                etat = Etat::Figee
            }
            if usages.len() >= 4096 {
                return Err(Refus::Limite);
            }
            usages.push(Usage {
                document: p.clone(),
                image: img,
                etat,
                retrouvee,
                alt: r.alt.clone(),
                legende: r.legende(s).to_owned(),
                reference: r,
                choisi: false,
                rattache: false,
            });
        }
    }
    Ok(Inventaire {
        base,
        usages,
        documents,
        gardes,
        ignores,
    })
}

#[derive(Default)]
pub struct Plan {
    pub base: PathBuf,
    pub fichiers: BTreeMap<PathBuf, Vec<u8>>,
    gardes: Empreintes,
    source: String,
    operation: String,
    pub apercu: String,
    entrees: Vec<String>,
}
impl Plan {
    pub fn lier(&mut self, avant: &Image, apres: Option<&Image>) {
        self.entrees = std::iter::once(avant)
            .chain(apres)
            .map(|s| s.origine.clone())
            .collect()
    }
    fn ajouter(&mut self, rel: PathBuf, b: Vec<u8>) -> Bilan<()> {
        if self.fichiers.len() >= 256
            || self.fichiers.values().map(Vec::len).sum::<usize>() + b.len() > 256 * MIO
        {
            return Err(Refus::Limite);
        }
        if self.fichiers.insert(rel, b).is_some() {
            return Err(Refus::Conflit);
        }
        Ok(())
    }
    fn empreintes(&self) -> Empreintes {
        self.fichiers
            .iter()
            .map(|(f, b)| (f.clone(), hash(b)))
            .collect()
    }
    pub fn visa(&self) -> Bilan<String> {
        Ok(hash(&json(&(
            &self.base,
            &self.source,
            &self.operation,
            &self.entrees,
            &self.gardes,
            self.empreintes(),
            &self.apercu,
        ))?))
    }
    pub fn verifier(&self) -> Bilan<()> {
        if racine(&self.base)? != self.base {
            return Err(Refus::Conflit);
        }
        for (f, h) in &self.gardes {
            verifier_garde(&self.base, f, h)?;
        }
        for f in self.fichiers.keys() {
            if !absente(&chemin(&self.base, f)?) {
                return Err(Refus::Conflit);
            }
        }
        Ok(())
    }
}
/// Une image en commun par dossier, une révision par document, même si plusieurs
/// références de la même page sont retenues.
pub fn preparer(
    inv: &Inventaire,
    im: &ImageRvba,
    source: &ImageRvba,
    nom_image: &str,
) -> Bilan<Plan> {
    nom(nom_image)?;
    let mut plan = Plan {
        base: inv.base.clone(),
        operation: "revision".into(),
        source: empreinte_pixels(source),
        ..Plan::default()
    };
    let mut prises = BTreeMap::new();
    for u in inv.usages.iter().filter(|u| u.choisi) {
        if !u.permis() {
            return Err(Refus::Choix);
        }
        prises.entry(&u.document).or_insert_with(Vec::new).push(u);
        for p in [Some(&u.image), u.retrouvee.as_ref()].into_iter().flatten() {
            if let Some(h) = inv.gardes.get(p) {
                plan.gardes.insert(p.clone(), h.clone());
            }
        }
    }
    if prises.is_empty() {
        return Err(Refus::Choix);
    }
    let png = encoder_png(im).map_err(|_| Refus::Source)?;
    let mut partages = BTreeMap::new();
    let mut reserves: BTreeSet<_> = inv
        .gardes
        .iter()
        .filter(|(_, h)| h.is_empty())
        .map(|(f, _)| inv.base.join(f))
        .collect();
    for (p, usages) in prises {
        let s = &inv.documents[p];
        plan.gardes.insert(p.clone(), hash(s.as_bytes()));
        let parent = p.parent().ok_or(Refus::Source)?;
        let dossier = inv.base.join(parent);
        let fichier = if let Some(f) = partages.get(parent) {
            f
        } else {
            let chemin = date_nom(&dossier, &format!("{nom_image}-v2"), "png", &reserves)?;
            let nom = texte_nom(&chemin)?.to_owned();
            plan.ajouter(parent.join(&nom), png.clone())?;
            partages.entry(parent.to_owned()).or_insert(nom)
        };
        let changements = usages
            .iter()
            .map(|u| {
                (
                    &u.reference,
                    fichier.as_str(),
                    u.alt.as_str(),
                    u.legende.as_str(),
                )
            })
            .collect::<Vec<_>>();
        let suite = modifier(s, &changements)?;
        let stem = p.file_stem().and_then(|n| n.to_str()).ok_or(Refus::Nom)?;
        let dest = date_nom(&dossier, &format!("{stem}-v2"), "md", &reserves)?;
        reserves.insert(dest.clone());
        plan.ajouter(parent.join(texte_nom(&dest)?), suite.into_bytes())?;
    }
    plan.verifier()?;
    Ok(plan)
}
pub struct Description<'a> {
    pub alt: &'a str,
    pub complement: bool,
    pub en: bool,
}
pub fn depot(
    base: &Path,
    doc: Option<&Path>,
    im: &ImageRvba,
    source: &ImageRvba,
    d: &Destination,
    Description {
        alt,
        complement,
        en,
    }: Description<'_>,
) -> Bilan<Plan> {
    nom(&d.nom)?;
    texte(alt)?;
    let base = racine(base)?;
    let mut plan = Plan {
        base: base.clone(),
        source: empreinte_pixels(source),
        ..Plan::default()
    };
    let f = date_nom(&base, &d.nom, "png", &BTreeSet::new())?;
    let png = texte_nom(&f)?;
    plan.ajouter(
        PathBuf::from(png),
        encoder_png(im).map_err(|_| Refus::Source)?,
    )?;
    if d.cible == Cible::Markdown {
        if complement {
            return Err(Refus::Choix);
        }
        let doc = doc.ok_or(Refus::Source)?;
        if !md(doc) || fs::canonicalize(doc).ok() != Some(base.join(texte_nom(doc)?)) {
            return Err(Refus::Source);
        }
        let b = lire(doc, 4 * MIO)?;
        std::str::from_utf8(&b).map_err(|_| Refus::Source)?;
        plan.gardes.insert(PathBuf::from(texte_nom(doc)?), hash(&b));
        plan.operation = "depot".into();
        plan.apercu = lien(png, alt)?;
    } else {
        plan.operation = if complement { "complement" } else { "ticket" }.into();
        let nom = format!(
            "{}-{}-{}",
            plan.operation,
            d.cible.nom().to_lowercase(),
            d.nom
        );
        let sortie = date_nom(
            &base,
            &nom,
            if d.cible == Cible::Jira { "txt" } else { "md" },
            &BTreeSet::new(),
        )?;
        plan.apercu = ticket(d.cible, png, alt, complement, en)?;
        plan.ajouter(
            PathBuf::from(texte_nom(&sortie)?),
            plan.apercu.as_bytes().to_vec(),
        )?;
    }
    plan.verifier()?;
    Ok(plan)
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Journal {
    format: String,
    version: u8,
    pub date: u64,
    pub operation: String,
    pub source: String,
    pub crees: Empreintes,
    pub verifies: Empreintes,
    #[serde(skip)]
    pub annule: bool,
    nonce: String,
}
fn dossier_journal(base: &Path, prive: &Path) -> Bilan<PathBuf> {
    Ok(prive.join(hash(base.to_str().ok_or(Refus::Journal)?.as_bytes())))
}
fn lire_journal(d: &Path, id: &str) -> Bilan<Journal> {
    if id.len() != 64 || !id.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err(Refus::Journal);
    }
    let b = lire(&d.join(format!("{id}.json")), 4 * MIO)?;
    if hash(&b) != id {
        return Err(Refus::Journal);
    }
    let mut r: Journal = serde_json::from_slice(&b).map_err(|_| Refus::Journal)?;
    if r.format != "capture-craft/diffusion"
        || r.version != 1
        || r.crees.is_empty()
        || r.crees.len() > 256
        || r.crees
            .keys()
            .any(|p| !relatif(p) || !(md(p) || extension(p, "png") || extension(p, "txt")))
    {
        return Err(Refus::Journal);
    }
    r.annule = !absente(&d.join(format!("{id}.annule")));
    Ok(r)
}
pub fn historique(base: &Path, prive: &Path) -> Bilan<Vec<(String, Journal)>> {
    let d = dossier_journal(&racine(base)?, prive)?;
    if absente(&d) {
        return Ok(vec![]);
    }
    let mut lots = vec![];
    for e in fs::read_dir(&d).map_err(|_| Refus::Journal)? {
        let p = e.map_err(|_| Refus::Journal)?.path();
        if extension(&p, "json") {
            if lots.len() >= 4096 {
                return Err(Refus::Limite);
            }
            let id = p
                .file_stem()
                .and_then(|s| s.to_str())
                .ok_or(Refus::Journal)?;
            lots.push((id.to_owned(), lire_journal(&d, id)?));
        }
    }
    lots.sort_by(|a, b| b.1.date.cmp(&a.1.date).then(b.0.cmp(&a.0)));
    Ok(lots)
}
pub fn appliquer(plan: &Plan, prive: &Path, visa: &str) -> Bilan<String> {
    if plan.visa()? != visa {
        return Err(Refus::Accord);
    }
    plan.verifier()?;
    let d = dossier_journal(&plan.base, prive)?;
    prive_dir(&d)?;
    let t = maintenant();
    let j = Journal {
        format: "capture-craft/diffusion".into(),
        version: 1,
        date: (t / 1_000_000) as u64,
        nonce: format!("{}-{t}", std::process::id()),
        operation: plan.operation.clone(),
        source: plan.source.clone(),
        crees: plan.empreintes(),
        verifies: plan.gardes.clone(),
        annule: false,
    };
    let recu = json(&j)?;
    if recu.len() > 4 * MIO {
        return Err(Refus::Limite);
    }
    let id = hash(&recu);
    let mut temporaires = vec![];
    let mut publies = vec![];
    let r = (|| {
        for (rel, b) in &plan.fichiers {
            let p = chemin(&plan.base, rel)?;
            let temp = p.with_file_name(format!(".ccraft-{id}-{}", temporaires.len()));
            neuf(&temp, b)?;
            temporaires.push((temp, p, rel));
        }
        plan.verifier()?;
        // Rendre les images disponibles avant les documents. hard_link refuse un
        // nom déjà pris même entre le dernier contrôle et la publication.
        temporaires.sort_by_key(|(_, _, p)| !extension(p, "png"));
        for (temp, p, rel) in &temporaires {
            fs::hard_link(temp, p).map_err(|_| Refus::Conflit)?;
            publies.push((p.clone(), &j.crees[*rel]));
        }
        for (rel, h) in j.verifies.iter().chain(&j.crees) {
            verifier_garde(&plan.base, rel, h)?;
        }
        neuf(&d.join(format!("{id}.json")), &recu)
    })();
    if r.is_err() {
        for (p, h) in publies.iter().rev() {
            if lire(p, 64 * MIO).is_ok_and(|b| hash(&b) == **h) {
                let _ = fs::remove_file(p);
            }
        }
    }
    for (p, _, _) in temporaires {
        let _ = fs::remove_file(p);
    }
    r?;
    Ok(id)
}
/// Le retrait laisse une copie récupérable à côté des fichiers, sans écrasement.
/// Il ne peut supprimer un fichier désormais repris dans un autre document local, par une
/// image ou par un simple lien.
pub fn annuler(base: &Path, prive: &Path, id: &str, accord: Option<&str>) -> Bilan<String> {
    let base = racine(base)?;
    let d = dossier_journal(&base, prive)?;
    let j = lire_journal(&d, id)?;
    if j.annule {
        return Err(Refus::Journal);
    }
    for (r, h) in &j.crees {
        if &hash(&lire(&chemin(&base, r)?, 64 * MIO)?) != h {
            return Err(Refus::Conflit);
        }
    }
    for p in fichiers(&base)?
        .0
        .into_iter()
        .filter(|p| md(p) && !j.crees.contains_key(p))
    {
        let b = lire(&chemin(&base, &p)?, 4 * MIO)?;
        for url in cibles(std::str::from_utf8(&b).map_err(|_| Refus::Source)?)? {
            let url = url.split(['#', '?']).next().unwrap_or_default();
            if fichier_local(&p, url)
                .and_then(|f| nom_reel(&f, |f| j.crees.contains_key(f), |f| sur_disque(&base, f)))
                .is_some()
            {
                return Err(Refus::Conflit);
            }
        }
    }
    let visa = hash(&json(&("annuler", &base, id))?);
    if let Some(v) = accord {
        if v != visa {
            return Err(Refus::Accord);
        }
        let mut liens = vec![];
        let r = (|| {
            for (p, h) in &j.crees {
                let original = chemin(&base, p)?;
                let dest = original.with_file_name(format!(".ccraft-{id}-{}.retire", liens.len()));
                fs::hard_link(&original, &dest).map_err(|_| Refus::Destination)?;
                liens.push((original, dest, h));
            }
            liens.sort_by_key(|(p, _, _)| extension(p, "png"));
            for (p, q, h) in &liens {
                if hash(&lire(q, 64 * MIO)?) != **h || hash(&lire(p, 64 * MIO)?) != **h {
                    return Err(Refus::Conflit);
                }
                fs::remove_file(p).map_err(|_| Refus::Destination)?;
            }
            neuf(
                &d.join(format!("{id}.annule")),
                maintenant().to_string().as_bytes(),
            )
        })();
        if r.is_err() {
            for (p, q, h) in liens.iter().rev() {
                if fs::hard_link(q, p).is_ok() || lire(p, 64 * MIO).is_ok_and(|b| hash(&b) == **h) {
                    let _ = fs::remove_file(q);
                }
            }
        }
        r?;
    }
    Ok(visa)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Sous macOS et Windows, un lien `Billet.png` ouvre `billet.png` ; sous macOS, « é »
    /// s'écrit de deux façons. Le disque est simulé : le calcul se juge sur tout système.
    #[test]
    fn un_lien_retrouve_le_nom_que_le_disque_donne_au_fichier() {
        let liste = [Path::new("billet.png"), Path::new("img/caf\u{e9}.png")];
        let connu = |f: &Path| liste.contains(&f);
        let disque = |f: &Path| {
            let nom = f.to_str()?.to_lowercase().replace("e\u{301}", "\u{e9}");
            Some(PathBuf::from(nom))
        };
        for (lien, attendu) in [
            ("billet.png", Some("billet.png")),
            ("Billet.PNG", Some("billet.png")),
            ("img/cafe\u{301}.png", Some("img/caf\u{e9}.png")),
            // Présent sur le disque, inconnu de la liste : l'appelant le compte.
            ("alias/billet.png", None),
        ] {
            let nom = nom_reel(Path::new(lien), connu, disque);
            assert_eq!(nom.as_deref(), attendu.map(Path::new), "{lien}");
        }
        // Un nom connu n'interroge pas le disque.
        assert!(nom_reel(liste[0], connu, |_| panic!()).is_some());
    }
}
