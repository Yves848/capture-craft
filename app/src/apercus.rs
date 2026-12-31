//! Les aperçus du gestionnaire de bibliothèque (issue #10) : chaque image visible, lue,
//! réduite et chargée en texture hors du fil de l'interface.
//!
//! Une bibliothèque qui dure grossit sans fin, et Snagit s'y est montré lent au-delà de
//! quelques milliers de captures (`docs/analyse/snagit.md`). Ici, trois choses tiennent le
//! coût : on ne demande que les aperçus que la fenêtre montre ; des fils à part les lisent,
//! **le plus récemment demandé d'abord** — celui qu'on regarde après avoir fait défiler —, et
//! laissent tomber ceux qui ne sont plus à l'écran ; et seules les textures vues depuis peu
//! restent en mémoire.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

use ccraft_coeur::{ImageRvba, decoder_png};
use eframe::egui::{self, TextureHandle, TextureOptions};

use crate::bibliotheque::Signature;
use crate::selection::verrou;

/// L'aperçu d'une capture dans la bibliothèque, en pixels : deux par point de la plus grande case
/// où il s'affiche, pour rester net sur un écran Retina. Une image plus petite donne un aperçu plus
/// petit.
pub const CADRE: [u32; 2] = [480, 300];
/// Celui de l'accueil, dont les cases sont deux fois plus petites : réduit de plus de deux fois par
/// la carte graphique, un aperçu se hache.
pub const PETIT_CADRE: [u32; 2] = [240, 150];
/// L'image d'une étape dans l'aperçu d'un guide : entière, à deux pixels par point de la largeur du
/// dialogue. La hauteur laisse à une capture défilante de quoi rester lisible.
const ENTIERE: [u32; 2] = [1600, 6400];
/// Au-delà, les textures vues il y a le plus longtemps sont rendues.
const TEXTURES_MAX: usize = 240;
/// Une demande qu'aucune image n'a renouvelée depuis ce nombre d'images n'est plus à
/// l'écran : on ne la lit pas.
const OUBLI: u64 = 90;

struct Demande {
    chemin: PathBuf,
    signature: Signature,
    vue: u64,
}

#[derive(Default)]
struct File {
    demandes: Vec<Demande>,
    en_cours: HashSet<PathBuf>,
    fini: bool,
}

struct Partage {
    file: Mutex<File>,
    signal: Condvar,
    /// Le numéro de l'image que la fenêtre dessine.
    image: AtomicU64,
}

struct Recu {
    chemin: PathBuf,
    signature: Signature,
    resultat: Result<TextureHandle, String>,
}

#[derive(Default)]
struct Etat {
    texture: Option<TextureHandle>,
    echec: Option<String>,
    /// La version du fichier que montre la texture, ou dont la lecture a échoué.
    lue: Option<Signature>,
    /// La version demandée aux fils, pas encore reçue.
    demandee: Option<Signature>,
    vue: u64,
}

/// Ce qu'on peut montrer d'une image, à cet instant.
pub enum Apercu<'a> {
    /// Pas encore lue. La texture d'une version précédente, s'il y en a une, en attendant.
    Attente(Option<&'a TextureHandle>),
    Pret(&'a TextureHandle),
    Echec(&'a str),
}

pub struct Apercus {
    partage: Arc<Partage>,
    recus: Receiver<Recu>,
    etats: HashMap<PathBuf, Etat>,
    image: u64,
}

impl Apercus {
    /// `fenetre` : celle qui montre les aperçus, que les fils réveillent. `cadre` : leur taille, en
    /// pixels.
    pub fn lancer(ctx: &egui::Context, fenetre: egui::ViewportId, cadre: [u32; 2]) -> Apercus {
        Self::demarrer(ctx, fenetre, move |image| cadrer(image, cadre))
    }

    /// Des images entières, réduites au besoin : relire une étape demande de la voir jusqu'au bord.
    pub fn entiers(ctx: &egui::Context) -> Apercus {
        Self::demarrer(ctx, ctx.viewport_id(), |image| {
            reduire_lisse(image, ENTIERE)
        })
    }

    fn demarrer(
        ctx: &egui::Context,
        fenetre: egui::ViewportId,
        reduire: impl Fn(&ImageRvba) -> ImageRvba + Clone + Send + 'static,
    ) -> Apercus {
        let partage = Arc::new(Partage {
            file: Mutex::new(File::default()),
            signal: Condvar::new(),
            image: AtomicU64::new(0),
        });
        let (envoi, recus) = mpsc::channel();
        let fils = thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(2)
            .clamp(1, 3);
        for rang in 0..fils {
            let partage = Arc::clone(&partage);
            let envoi = envoi.clone();
            let ctx = ctx.clone();
            let reduire = reduire.clone();
            thread::Builder::new()
                .name(format!("apercus-{rang}"))
                .spawn(move || travailler(&partage, &envoi, &ctx, fenetre, &reduire))
                .expect("un fil des aperçus démarre");
        }
        Apercus {
            partage,
            recus,
            etats: HashMap::new(),
            image: 0,
        }
    }

    /// À appeler une fois par image, avant d'en demander : reçoit ce que les fils ont lu,
    /// et rend les textures qu'on n'a pas vues depuis longtemps.
    pub fn nouvelle_image(&mut self) {
        self.image += 1;
        self.partage.image.store(self.image, Ordering::Relaxed);
        for recu in self.recus.try_iter() {
            let etat = self.etats.entry(recu.chemin).or_default();
            if etat.demandee == Some(recu.signature) {
                etat.demandee = None;
            }
            etat.lue = Some(recu.signature);
            match recu.resultat {
                Ok(texture) => {
                    etat.texture = Some(texture);
                    etat.echec = None;
                }
                Err(e) => {
                    etat.texture = None;
                    etat.echec = Some(e);
                }
            }
        }
        let chargees = self.etats.values().filter(|e| e.texture.is_some()).count();
        if chargees > TEXTURES_MAX {
            let mut vues: Vec<u64> = self
                .etats
                .values()
                .filter(|e| e.texture.is_some())
                .map(|e| e.vue)
                .collect();
            vues.sort_unstable();
            let seuil = vues[chargees - TEXTURES_MAX * 3 / 4];
            for etat in self.etats.values_mut() {
                if etat.texture.is_some() && etat.vue < seuil {
                    etat.texture = None;
                    etat.lue = None;
                }
            }
        }
    }

    /// L'aperçu de l'image `chemin` dans sa version `signature` : demandé s'il ne l'est pas
    /// encore, et marqué comme vu à cette image.
    pub fn apercu(&mut self, chemin: &Path, _signature: Signature) -> Apercu<'_> {
        let image = self.image;
        // Une nouvelle protection révoque immédiatement la texture précédente.
        let Some(signature) = signature_protegee(chemin) else {
            return Apercu::Echec(crate::langue::tr().classement.indisponible);
        };
        let etat = self.etats.entry(chemin.to_path_buf()).or_default();
        etat.vue = image;
        if etat.lue != Some(signature) {
            let mut file = verrou(&self.partage.file);
            match file.demandes.iter().position(|d| d.chemin == chemin) {
                Some(i) => {
                    // Toujours à l'écran : en tête de file.
                    let mut demande = file.demandes.remove(i);
                    demande.signature = signature;
                    demande.vue = image;
                    file.demandes.push(demande);
                }
                None if etat.demandee != Some(signature) || !file.en_cours.contains(chemin) => {
                    file.demandes.push(Demande {
                        chemin: chemin.to_path_buf(),
                        signature,
                        vue: image,
                    });
                    self.partage.signal.notify_one();
                }
                None => {}
            }
            etat.demandee = Some(signature);
        }
        match (&etat.texture, &etat.echec) {
            (Some(texture), _) if etat.lue == Some(signature) => Apercu::Pret(texture),
            (_, Some(echec)) if etat.lue == Some(signature) => Apercu::Echec(echec),
            _ => Apercu::Attente(None),
        }
    }
}

impl Drop for Apercus {
    fn drop(&mut self) {
        verrou(&self.partage.file).fini = true;
        self.partage.signal.notify_all();
    }
}

fn travailler(
    partage: &Partage,
    envoi: &Sender<Recu>,
    ctx: &egui::Context,
    fenetre: egui::ViewportId,
    reduire: &impl Fn(&ImageRvba) -> ImageRvba,
) {
    loop {
        let demande = {
            let mut file = verrou(&partage.file);
            loop {
                if file.fini {
                    return;
                }
                let maintenant = partage.image.load(Ordering::Relaxed);
                // Ce qui n'a pas été redemandé depuis un moment a quitté l'écran.
                file.demandes.retain(|d| d.vue + OUBLI >= maintenant);
                if let Some(demande) = file.demandes.pop() {
                    file.en_cours.insert(demande.chemin.clone());
                    break demande;
                }
                file = partage
                    .signal
                    .wait(file)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
        };
        let resultat = protegee(&demande.chemin).map(|image| {
            let image = reduire(&image);
            ctx.load_texture(
                format!("apercu:{}", demande.chemin.display()),
                egui::ColorImage::from_rgba_unmultiplied(
                    [image.largeur() as usize, image.hauteur() as usize],
                    image.octets(),
                ),
                TextureOptions::LINEAR,
            )
        });
        // Envoyé avant de quitter `en_cours` : la fenêtre ne redemande pas une image dont la
        // lecture est déjà en route vers elle.
        let parti = envoi.send(Recu {
            chemin: demande.chemin.clone(),
            signature: demande.signature,
            resultat,
        });
        verrou(&partage.file).en_cours.remove(&demande.chemin);
        if parti.is_err() {
            return;
        }
        ctx.request_repaint_of(fenetre);
    }
}

/// L'arrivée d'un document ou d'un original suffit à invalider la miniature,
/// même si le PNG visible n'a pas changé.
pub fn signature_protegee(chemin: &Path) -> Option<Signature> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let s = crate::bibliotheque::signature(chemin)?;
    s.hash(&mut h);
    crate::bibliotheque::signature(&chemin.with_extension("json")).hash(&mut h);
    for doc in crate::bibliotheque::documents_possibles(chemin) {
        crate::bibliotheque::signature(&doc).hash(&mut h);
        crate::bibliotheque::signature(&doc.with_extension("png")).hash(&mut h);
    }
    Some((h.finish(), s.1))
}
pub fn protegee(chemin: &Path) -> Result<ImageRvba, String> {
    // Un enregistrement n'a pas de document : rien ne s'y masque (issue #317).
    if crate::enregistrement::format_de(chemin).is_some() {
        return crate::enregistrement::apercu(chemin).map(|a| a.image);
    }
    if let Some((r, f)) = crate::bibliotheque::localiser(chemin) {
        return f
            .securiser(&r)
            .and_then(|_| f.rendu())
            .map(|(_, i)| i)
            .map_err(|e| e.to_string());
    }
    if chemin
        .components()
        .any(|c| c.as_os_str().eq_ignore_ascii_case(".originaux"))
        || crate::bibliotheque::documents_possibles(chemin)
            .iter()
            .any(|d| d.is_file() || d.with_extension("png").is_file())
        || chemin.with_extension("json").try_exists().unwrap_or(true)
    {
        return Err(crate::langue::tr().classement.protection.into());
    }
    let octets = std::fs::read(chemin).map_err(|e| e.to_string())?;
    Ok(decoder_png(&octets).map_err(|e| e.to_string())?.image)
}

/// L'aperçu d'une image : elle remplit `cadre`, et ce qui en dépasse — à droite ou en bas — n'y est
/// pas. Une capture se reconnaît à son coin haut gauche, et des cases pleines se parcourent mieux
/// que des bandes de formes différentes. Jamais agrandie : une petite image reste entière.
fn cadrer(image: &ImageRvba, cadre: [u32; 2]) -> ImageRvba {
    let (l, h) = (image.largeur(), image.hauteur());
    let echelle = (f64::from(cadre[0]) / f64::from(l))
        .max(f64::from(cadre[1]) / f64::from(h))
        .min(1.0);
    let cote = |c: u32, max: u32| ((f64::from(c) / echelle).round() as u32).clamp(1, max);
    let (largeur, hauteur) = (cote(cadre[0], l), cote(cadre[1], h));
    let octets: Vec<u8> = image
        .octets()
        .chunks_exact(l as usize * 4)
        .take(hauteur as usize)
        .flat_map(|ligne| &ligne[..largeur as usize * 4])
        .copied()
        .collect();
    let coin = ImageRvba::new(largeur, hauteur, octets).expect("le coin garde ses lignes entières");
    // À la taille du cadre, pas à un pixel près : deux arrondis de suite en perdraient un.
    reduire_a(&coin, [cadre[0].min(l), cadre[1].min(h)])
}

/// Réduit une image pour qu'elle tienne dans `cadre`, sans la déformer ni l'agrandir, en
/// faisant la moyenne de chaque bloc de pixels — pas en prenant l'un d'eux : une capture est
/// faite de texte et de filets fins, qu'un échantillonnage au plus proche hache ou efface.
pub fn reduire_lisse(image: &ImageRvba, cadre: [u32; 2]) -> ImageRvba {
    let (l, h) = (u64::from(image.largeur()), u64::from(image.hauteur()));
    let echelle = (cadre[0] as f64 / l as f64)
        .min(cadre[1] as f64 / h as f64)
        .min(1.0);
    if echelle >= 1.0 {
        return image.clone();
    }
    let cote = |c: u64| ((c as f64 * echelle).round() as u32).max(1);
    reduire_a(image, [cote(l), cote(h)])
}

/// L'image à cette taille, plus petite que la sienne ou égale.
fn reduire_a(image: &ImageRvba, taille: [u32; 2]) -> ImageRvba {
    let (l, h) = (u64::from(image.largeur()), u64::from(image.hauteur()));
    let (lc, hc) = (u64::from(taille[0]), u64::from(taille[1]));
    if (lc, hc) == (l, h) {
        return image.clone();
    }
    let source = image.octets();
    let mut octets = Vec::with_capacity((lc * hc * 4) as usize);
    for y in 0..hc {
        let (y0, y1) = (y * h / hc, ((y + 1) * h / hc).max(y * h / hc + 1));
        for x in 0..lc {
            let (x0, x1) = (x * l / lc, ((x + 1) * l / lc).max(x * l / lc + 1));
            let mut somme = [0u64; 4];
            for sy in y0..y1 {
                let ligne = (sy * l) as usize * 4;
                for sx in x0..x1 {
                    let i = ligne + sx as usize * 4;
                    let alpha = u64::from(source[i + 3]);
                    // Pondéré par l'opacité : un pixel transparent ne teinte pas ses voisins.
                    for c in 0..3 {
                        somme[c] += u64::from(source[i + c]) * alpha;
                    }
                    somme[3] += alpha;
                }
            }
            let n = (y1 - y0) * (x1 - x0);
            let alpha = somme[3];
            for valeur in &somme[..3] {
                // Tout transparent : la couleur ne compte pas.
                octets.push((valeur + alpha / 2).checked_div(alpha).unwrap_or(0) as u8);
            }
            octets.push(((alpha + n / 2) / n) as u8);
        }
    }
    ImageRvba::new(lc as u32, hc as u32, octets).expect("la réduction garde la taille du tampon")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unie(l: u32, h: u32, pixel: [u8; 4]) -> ImageRvba {
        ImageRvba::new(l, h, pixel.repeat((l * h) as usize)).unwrap()
    }

    #[test]
    fn un_apercu_tient_dans_son_cadre_sans_se_deformer_ni_grandir() {
        let r = reduire_lisse(&unie(5120, 2880, [1, 2, 3, 255]), [344, 216]);
        assert_eq!((r.largeur(), r.hauteur()), (344, 194));
        let r = reduire_lisse(&unie(400, 1600, [1, 2, 3, 255]), [344, 216]);
        assert_eq!((r.largeur(), r.hauteur()), (54, 216));
        let petite = unie(30, 20, [1, 2, 3, 255]);
        assert_eq!(reduire_lisse(&petite, [344, 216]), petite);
        let fil = reduire_lisse(&unie(9000, 1, [1, 2, 3, 255]), [344, 216]);
        assert_eq!((fil.largeur(), fil.hauteur()), (344, 1));
    }

    /// L'aperçu remplit son cadre depuis le coin haut gauche, sans déformer l'image : une capture
    /// large perd sa droite, une haute son bas. Une petite reste entière.
    #[test]
    fn un_apercu_remplit_son_cadre_depuis_le_coin() {
        let taille = |l, h| {
            let r = cadrer(&unie(l, h, [1, 2, 3, 255]), CADRE);
            [r.largeur(), r.hauteur()]
        };
        for (l, h) in [
            (5120, 2880),
            (2880, 1800),
            (800, 9000),
            (9000, 310),
            (481, 301),
        ] {
            assert_eq!(taille(l, h), CADRE, "{l} × {h}");
        }
        assert_eq!(taille(300, 900), [300, 300]);
        assert_eq!(taille(30, 20), [30, 20]);

        // À gauche noire, à droite blanche : d'une image trois fois trop large, on voit le noir.
        let (l, h) = (2400u32, 500u32);
        let pixel = |x: u32| if x < 1000 { [0, 0, 0, 255] } else { [255; 4] };
        let octets = (0..h).flat_map(|_| (0..l).flat_map(pixel)).collect();
        let r = cadrer(&ImageRvba::new(l, h, octets).unwrap(), CADRE);
        assert_eq!(r.pixel(0, 0), [0, 0, 0, 255]);
        assert_eq!(r.pixel(CADRE[0] - 1, CADRE[1] - 1), [0, 0, 0, 255]);
    }

    /// 117.5 : l'aperçu d'un guide montre chaque image jusqu'à son bord droit, là où l'écran de la
    /// bibliothèque la recadre.
    #[test]
    fn l_image_d_un_guide_se_montre_entiere() {
        let dossier = std::env::temp_dir().join(format!("ccraft-entiere-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let ctx = egui::Context::default();
        for (rang, (l, h)) in [(1920, 1080), (1000, 560), (2560, 700)]
            .into_iter()
            .enumerate()
        {
            let chemin = dossier.join(format!("{rang}.png"));
            let png = ccraft_coeur::encoder_png(&unie(l, h, [1, 2, 3, 255])).unwrap();
            std::fs::write(&chemin, png).unwrap();
            let mut entiers = Apercus::entiers(&ctx);
            let signature = signature_protegee(&chemin).unwrap();
            let taille = (0..500).find_map(|_| {
                std::thread::sleep(std::time::Duration::from_millis(10));
                entiers.nouvelle_image();
                match entiers.apercu(&chemin, signature) {
                    Apercu::Pret(t) => Some(t.size_vec2()),
                    _ => None,
                }
            });
            let taille = taille.expect("l'image se lit");
            let (vu, vrai) = (taille.x / taille.y, l as f32 / h as f32);
            assert!((vu - vrai).abs() < 0.01, "{l} × {h} montrée en {taille:?}");
        }
        ctx.run_ui(Default::default(), |_| {})
            .textures_delta
            .clear();
        std::fs::remove_dir_all(&dossier).unwrap();
    }

    /// Un filet d'un pixel dans une image réduite au quart ne disparaît pas : il pâlit.
    /// L'échantillonnage au plus proche le perdrait trois fois sur quatre.
    #[test]
    fn un_filet_fin_survit_a_la_reduction() {
        let (l, h) = (1376, 864);
        let mut octets = [255u8, 255, 255, 255].repeat((l * h) as usize);
        for y in 0..h {
            let i = ((y * l + 1) * 4) as usize; // la colonne 1
            octets[i..i + 3].copy_from_slice(&[0, 0, 0]);
        }
        let image = ImageRvba::new(l, h, octets).unwrap();
        let r = reduire_lisse(&image, [344, 216]);
        assert_eq!((r.largeur(), r.hauteur()), (344, 216));
        let [v, _, _, a] = r.pixel(0, 100);
        assert_eq!(a, 255);
        assert!(
            (150..=200).contains(&v),
            "le filet a disparu ou noirci : {v}"
        );
    }

    #[test]
    fn la_transparence_ne_teinte_pas_les_voisins() {
        // Deux pixels : un rouge opaque, un noir transparent ; réduits à un seul.
        let image = ImageRvba::new(2, 1, vec![255, 0, 0, 255, 0, 0, 0, 0]).unwrap();
        let r = reduire_lisse(&image, [1, 1]);
        assert_eq!(r.pixel(0, 0), [255, 0, 0, 128]);
    }
}
