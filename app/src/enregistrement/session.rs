//! Un enregistrement en cours : le fil qui prend les images, les code et les écrit.
//!
//! Le fichier s'écrit sous un nom provisoire, et ne prend sa place dans la bibliothèque qu'une
//! fois complet. Abandonné, en échec ou interrompu, il ne reste rien de lui.

use super::depot::{Commande, Depot};
use super::images::{Ordre, Trame};
use super::son::{CADENCE, Piste, VOIES};
use super::source::Flux;
use super::{Format, Reglages, gif, mp4};
use crate::langue::tr;
use ccraft_coeur::ImageRvba;
use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Ce que le panneau montre pendant l'enregistrement.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Avancement {
    pub duree: Duration,
    pub octets: u64,
    /// Le plus fort du son depuis la dernière nouvelle, de 0 à 1.
    pub niveau: f32,
    /// Le son s'est perdu en route : la suite est muette, et il faut le dire.
    pub son_perdu: Option<String>,
    /// L'enregistrement s'achève : plus rien ne s'y ajoute.
    pub finition: bool,
}

/// Un enregistrement complet, à sa place.
#[derive(Clone, Debug)]
pub struct Fini {
    pub fichier: PathBuf,
    pub format: Format,
    pub duree: Duration,
    pub octets: u64,
    pub taille: [u32; 2],
    /// La première image, réduite, pour la vignette.
    pub affiche: ImageRvba,
    /// Ce qu'il faut savoir de ce fichier : arrêté faute de place, son perdu, écran débranché.
    pub a_dire: Option<String>,
}

/// Où va le fichier une fois complet : reçoit le nom provisoire, rend le définitif.
pub type Ranger = Box<dyn FnOnce(&Path) -> Result<PathBuf, String> + Send>;

pub struct Session {
    depot: Depot,
    avancement: Arc<Mutex<Avancement>>,
    fil: Option<std::thread::JoinHandle<Result<Option<Fini>, String>>>,
}

/// La première image doit venir vite : au-delà, l'écran ne se laisse pas prendre.
const ATTENTE_DE_LA_PREMIERE: Duration = Duration::from_secs(5);
/// Une vidéo reçoit au moins une image dans ce délai, même si rien ne bouge.
const IMAGE_FIXE: u64 = 1_000;
/// Une image d'où la lecture repart : de préférence quand rien ne bouge, sinon plus tard.
const CLE_SOUHAITEE: u64 = 5_000;
const CLE_EXIGEE: u64 = 15_000;
/// Ce qu'une source de son peut avoir de retard avant qu'on comble de silence.
const RETARD_DU_SON: Duration = Duration::from_millis(500);
/// En dessous, l'enregistrement s'arrête et se garde : plein, le disque n'accepterait plus la
/// table de la vidéo, et tout serait perdu.
const PLACE_MIN: u64 = 200 << 20;

impl Session {
    /// Lance l'enregistrement de ce que `flux` donne à `depot`, d'abord dans `provisoire`.
    /// `reveiller` est appelé à chaque nouvelle du panneau, et à la fin.
    pub fn lancer(
        reglages: Reglages,
        depot: Depot,
        flux: Flux,
        provisoire: PathBuf,
        ranger: Ranger,
        reveiller: impl Fn() + Send + 'static,
    ) -> Result<Session, String> {
        let avancement = Arc::new(Mutex::new(Avancement::default()));
        let fil = std::thread::Builder::new()
            .name("enregistrement".into())
            .spawn({
                let (depot, avancement) = (depot.clone(), Arc::clone(&avancement));
                move || {
                    let menage = Provisoire(provisoire);
                    let resultat = enregistrer(
                        reglages,
                        &depot,
                        flux,
                        &menage.0,
                        ranger,
                        &avancement,
                        &reveiller,
                    );
                    drop(menage);
                    reveiller();
                    resultat
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Session {
            depot,
            avancement,
            fil: Some(fil),
        })
    }

    pub fn avancement(&self) -> Avancement {
        self.avancement
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Arrête, et garde le fichier.
    pub fn arreter(&self) {
        self.depot.commander(Commande::Arreter(Instant::now()));
    }

    /// Arrête, et ne garde rien.
    pub fn abandonner(&self) {
        self.depot.commander(Commande::Abandonner);
    }

    /// Le résultat, une fois le fil fini : `Ok(None)` après un abandon. `None` tant qu'il dure.
    pub fn resultat(&mut self) -> Option<Result<Option<Fini>, String>> {
        if !self.fil.as_ref()?.is_finished() {
            return None;
        }
        Some(self.attendre())
    }

    /// Attend la fin du fil : l'application se ferme.
    pub fn attendre(&mut self) -> Result<Option<Fini>, String> {
        match self.fil.take().map(std::thread::JoinHandle::join) {
            Some(Ok(resultat)) => resultat,
            _ => Err(tr().enregistrement.interrompu.into()),
        }
    }
}

/// L'application se ferme sans qu'on ait choisi : le fil finit le fichier, il ne le laisse pas
/// à moitié écrit.
impl Drop for Session {
    fn drop(&mut self) {
        if self.fil.is_some() {
            self.arreter();
            let _ = self.attendre();
        }
    }
}

/// Le fichier provisoire, effacé quoi qu'il arrive ; rangé, il n'est déjà plus là.
struct Provisoire(PathBuf);

impl Drop for Provisoire {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// Compte ce qui s'écrit : c'est le poids que montre le panneau.
struct Compteur {
    fichier: BufWriter<File>,
    position: u64,
    octets: Arc<AtomicU64>,
}

impl Write for Compteur {
    fn write(&mut self, octets: &[u8]) -> std::io::Result<usize> {
        let n = self.fichier.write(octets)?;
        self.position += n as u64;
        self.octets.fetch_max(self.position, Ordering::Relaxed);
        Ok(n)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.fichier.flush()
    }
}

impl Seek for Compteur {
    fn seek(&mut self, vers: SeekFrom) -> std::io::Result<u64> {
        self.position = self.fichier.seek(vers)?;
        Ok(self.position)
    }
}

impl Compteur {
    /// Tout sur le disque, pour de bon : un disque plein ne se dit parfois qu'ici.
    fn fermer(self) -> Result<(), String> {
        let fichier = self.fichier.into_inner().map_err(|e| e.to_string())?;
        fichier.sync_all().map_err(|e| e.to_string())
    }
}

enum Ecrivain {
    Gif(gif::Ecrivain<Compteur>),
    // L'encodeur vidéo pèse mille fois l'autre.
    Mp4(Box<mp4::Ecrivain<Compteur>>),
}

/// La taille du fichier d'une région de `taille` pixels.
pub fn taille_du_fichier(reglages: &Reglages, taille: [u32; 2]) -> Option<[u32; 2]> {
    match reglages.format {
        Format::Mp4 => mp4::taille_de_la_video(taille),
        Format::Gif => {
            let [l, h] = taille;
            let large = reglages.largeur.map_or(l, |max| max.min(l)).max(1);
            let haut = (f64::from(h) * f64::from(large) / f64::from(l)).round() as u32;
            Some([large, haut.max(1)])
        }
    }
}

fn enregistrer(
    reglages: Reglages,
    depot: &Depot,
    flux: Flux,
    provisoire: &Path,
    ranger: Ranger,
    avancement: &Mutex<Avancement>,
    reveiller: &dyn Fn(),
) -> Result<Option<Fini>, String> {
    let t = &tr().enregistrement;
    let ecriture = |e: String| (t.ecriture_impossible)(&e);
    let mut pris = depot.prendre(Instant::now() + ATTENTE_DE_LA_PREMIERE, true);
    if pris.commande == Commande::Abandonner {
        return Ok(None);
    }
    let Some((premiere, origine)) = pris.image.take() else {
        return Err(pris.panne.unwrap_or_else(|| t.aucune_image.into()));
    };
    let source = premiere.taille;
    let taille = taille_du_fichier(&reglages, source).ok_or(t.region_trop_petite)?;
    let octets = Arc::new(AtomicU64::new(0));
    let fichier = File::create_new(provisoire).map_err(|e| ecriture(e.to_string()))?;
    // Dit au ménage du démarrage que ce fichier s'écrit encore (`rayon::balayer`). Un disque qui
    // ne verrouille rien n'y perd que ce ménage.
    let _ = fichier.try_lock();
    let sortie = Compteur {
        fichier: BufWriter::with_capacity(1 << 18, fichier),
        position: 0,
        octets: Arc::clone(&octets),
    };
    let cadence = reglages.cadence.clamp(1, 60);
    let avec_son = reglages.format == Format::Mp4 && reglages.son;
    let mut ecrivain = match reglages.format {
        Format::Gif => Ecrivain::Gif(gif::Ecrivain::nouveau(sortie, taille).map_err(ecriture)?),
        Format::Mp4 => Ecrivain::Mp4(Box::new(
            mp4::Ecrivain::nouveau(sortie, taille, cadence, avec_son).map_err(ecriture)?,
        )),
    };
    let mut piste = Piste::nouvelle(origine);
    let mut pcm = Vec::new();
    let mut derniere = premiere.reduite(taille);
    let affiche = affiche(&derniere);
    // Les instants écrits, en millisecondes depuis l'origine.
    let (mut ecrite, mut cle) = (0, 0);
    match &mut ecrivain {
        Ecrivain::Gif(g) => {
            g.ajouter(derniere.clone(), 0).map_err(ecriture)?;
        }
        Ecrivain::Mp4(m) => m.image(&derniere, 0, true).map_err(ecriture)?,
    }
    let intervalle = Duration::from_secs(1) / cadence;
    let mut pas = 1u32;
    // Une image que le GIF trouve trop proche de la précédente : elle attend le pas suivant.
    let mut en_reste: Option<Trame> = None;
    let mut a_dire = None;
    let mut dit = Instant::now();
    let mut niveau = 0f32;
    let fin = loop {
        let echeance = origine + intervalle * pas;
        // Un encodeur en retard ne rattrape pas les pas manqués : il reprend au prochain.
        let maintenant = Instant::now();
        pas = pas.max(
            (maintenant.saturating_duration_since(origine).as_nanos() / intervalle.as_nanos())
                as u32,
        ) + 1;
        let pris = depot.prendre(echeance, false);
        let maintenant = match pris.commande {
            Commande::Abandonner => return Ok(None),
            Commande::Arreter(quand) => quand,
            Commande::Continuer => Instant::now(),
        };
        let ms = |i: Instant| i.saturating_duration_since(origine).as_millis() as u64;
        if avec_son {
            for bloc in &pris.sons {
                niveau = bloc.echantillons.iter().fold(niveau, |n, v| n.max(v.abs()));
                piste.placer(bloc, &mut pcm);
            }
            if let Some(quand) = maintenant.checked_sub(RETARD_DU_SON) {
                piste.combler(quand, &mut pcm);
            }
        }
        let nouvelle = pris.image.is_some();
        if let Some((image, quand)) = pris.image {
            if image.taille != source {
                return Err(t.ecran_change.into());
            }
            derniere = image.reduite(taille);
            let quand = ms(quand).clamp(ecrite + 1, ms(maintenant).max(ecrite + 1));
            match &mut ecrivain {
                Ecrivain::Gif(g) => {
                    en_reste = (!g.ajouter(derniere.clone(), quand).map_err(ecriture)?)
                        .then(|| derniere.clone());
                }
                Ecrivain::Mp4(m) => {
                    let la_cle = quand - cle >= CLE_EXIGEE;
                    m.image(&derniere, quand, la_cle).map_err(ecriture)?;
                    cle = if la_cle { quand } else { cle };
                }
            }
            ecrite = quand;
        }
        let ici = ms(maintenant);
        match &mut ecrivain {
            Ecrivain::Gif(g) => {
                if let Some(image) = en_reste.take()
                    && !nouvelle
                    && !g.ajouter(image.clone(), ici).map_err(ecriture)?
                {
                    en_reste = Some(image);
                }
            }
            Ecrivain::Mp4(m) => {
                if !nouvelle && ici >= ecrite + IMAGE_FIXE {
                    let la_cle = ici - cle >= CLE_SOUHAITEE;
                    m.image(&derniere, ici, la_cle).map_err(ecriture)?;
                    cle = if la_cle { ici } else { cle };
                    ecrite = ici;
                }
                // À l'arrêt, ce qui est venu après l'instant choisi se coupe d'abord.
                if pris.commande == Commande::Continuer {
                    m.son(&pcm).map_err(ecriture)?;
                    pcm.clear();
                }
            }
        }
        let mut finir = matches!(pris.commande, Commande::Arreter(_));
        if let Some(panne) = pris.panne {
            // Ce qui est pris se garde : l'écran est parti, pas les dix minutes d'avant.
            a_dire = Some((t.arrete_par_une_panne)(&panne));
            finir = true;
        }
        if dit.elapsed() >= Duration::from_millis(200) || finir {
            dit = Instant::now();
            if !finir && super::disque::place_libre(provisoire).is_some_and(|p| p < PLACE_MIN) {
                a_dire = Some(t.arrete_faute_de_place.into());
                finir = true;
            }
            let mut a = avancement.lock().unwrap_or_else(PoisonError::into_inner);
            a.duree = Duration::from_millis(ici);
            a.octets = octets.load(Ordering::Relaxed);
            a.niveau = std::mem::take(&mut niveau).min(1.0);
            if avec_son && a.son_perdu.is_none() {
                a.son_perdu.clone_from(&pris.panne_du_son);
            }
            a.finition = finir;
            drop(a);
            reveiller();
        }
        if finir {
            break maintenant;
        }
    };
    let duree = fin
        .saturating_duration_since(origine)
        .max(Duration::from_millis(ecrite + 20));
    if avec_son {
        // Le son des derniers instants arrive après eux.
        let limite = Instant::now() + RETARD_DU_SON;
        let voulus = (duree.as_millis() as u64 * u64::from(CADENCE) / 1000) as usize;
        while piste.places() < voulus as u64 && Instant::now() < limite {
            std::thread::sleep(Duration::from_millis(20));
            let pris = depot.prendre(Instant::now(), false);
            for bloc in &pris.sons {
                piste.placer(bloc, &mut pcm);
            }
            if pris.commande == Commande::Abandonner {
                return Ok(None);
            }
        }
        let trop = (piste.places() as usize).saturating_sub(voulus) * VOIES;
        pcm.truncate(pcm.len().saturating_sub(trop));
    }
    drop(flux);
    let ms = duree.as_millis() as u64;
    match ecrivain {
        Ecrivain::Gif(mut g) => {
            if let Some(image) = en_reste {
                g.ajouter(image, ms).map_err(ecriture)?;
            }
            g.finir(ms)
        }
        Ecrivain::Mp4(mut m) => m.son(&pcm).and_then(|()| m.finir(ms)),
    }
    .and_then(Compteur::fermer)
    .map_err(ecriture)?;
    if a_dire.is_none() {
        let a = avancement.lock().unwrap_or_else(PoisonError::into_inner);
        a_dire = a.son_perdu.as_deref().map(t.son_perdu);
    }
    let fichier = ranger(provisoire).map_err(ecriture)?;
    Ok(Some(Fini {
        octets: std::fs::metadata(&fichier).map_or(0, |m| m.len()),
        fichier,
        format: reglages.format,
        duree,
        taille,
        affiche,
        a_dire,
    }))
}

/// La première image, assez grande pour la vignette.
fn affiche(image: &Trame) -> ImageRvba {
    let [l, h] = image.taille;
    let echelle = (720.0 / f64::from(l.max(h))).min(1.0);
    let taille = [l, h].map(|c| ((f64::from(c) * echelle).round() as u32).max(1));
    let image = image.reduite(taille).en_rvba();
    debug_assert_eq!(image.ordre, Ordre::Rvb);
    ImageRvba::new(taille[0], taille[1], image.octets).expect("une trame a tous ses octets")
}

#[cfg(test)]
mod tests {
    use super::super::son::Bloc;
    use super::super::{Preferences, mp4};
    use super::*;

    struct Essai {
        dossier: PathBuf,
        depot: Depot,
        session: Session,
    }

    fn lancer(nom: &str, format: Format, provisoire: impl Fn(&Path)) -> Essai {
        let dossier = std::env::temp_dir().join(format!("cc-session-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dossier);
        std::fs::create_dir_all(&dossier).unwrap();
        let (en_cours, fini) = (dossier.join("en-cours"), dossier.join("fini"));
        provisoire(&en_cours);
        let depot = Depot::default();
        let reglages = Preferences {
            son: true,
            ..Preferences::default()
        }
        .pour(format);
        let session = Session::lancer(
            reglages,
            depot.clone(),
            Flux::vide(),
            en_cours,
            Box::new(move |p| {
                std::fs::rename(p, &fini).map_err(|e| e.to_string())?;
                Ok(fini)
            }),
            || {},
        )
        .unwrap();
        Essai {
            dossier,
            depot,
            session,
        }
    }

    /// Une image par vingtième de seconde, chacune d'une autre couleur, et son son.
    fn nourrir(depot: &Depot, images: u8, son: bool) {
        for n in 0..images {
            let bruit = (0..64 * 48).flat_map(|i: u32| {
                let v = (i.wrapping_mul(2_654_435_761).rotate_left(u32::from(n)) >> 24) as u8;
                [v, v.wrapping_add(n), n.wrapping_mul(9), 255]
            });
            let trame = Trame::nouvelle([64, 48], Ordre::Rvb, bruit.collect()).unwrap();
            let quand = Instant::now();
            depot.image(trame, quand);
            if son {
                depot.son(Bloc {
                    quand,
                    echantillons: vec![0.25; VOIES * CADENCE as usize / 20],
                });
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    impl Essai {
        /// Jusqu'au fait lui-même : sur une machine chargée, l'encodeur tarde.
        fn nourrir_jusqu_a(&self, son: bool, vu: impl Fn(&Avancement) -> bool) -> Avancement {
            let debut = Instant::now();
            loop {
                nourrir(&self.depot, 1, son);
                let a = self.session.avancement();
                if vu(&a) {
                    return a;
                }
                assert!(debut.elapsed() < Duration::from_secs(30), "{a:?}");
            }
        }

        #[cfg(target_os = "linux")]
        fn reste(&self) -> Vec<String> {
            std::fs::read_dir(&self.dossier)
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect()
        }
    }

    /// Un disque qui refuse d'écrire : l'échec se dit, et rien ne reste.
    #[cfg(target_os = "linux")]
    #[test]
    fn un_disque_plein_se_dit_et_ne_laisse_rien() {
        for format in [Format::Gif, Format::Mp4] {
            let mut essai = lancer(&format!("plein-{}", format.extension()), format, |p| {
                std::os::unix::fs::symlink("/dev/full", p).unwrap();
            });
            nourrir(&essai.depot, 12, false);
            essai.session.arreter();
            let refus = essai.session.attendre().unwrap_err();
            let debut = (tr().enregistrement.ecriture_impossible)("");
            assert_eq!(
                refus.split(" : ").next(),
                debut.split(" : ").next(),
                "{refus}"
            );
            assert_eq!(essai.reste(), Vec::<String>::new());
            std::fs::remove_dir_all(&essai.dossier).unwrap();
        }
    }

    /// L'écran se débranche en route : ce qui est pris se garde, et se dit.
    #[test]
    fn une_panne_garde_ce_qui_est_pris_et_le_dit() {
        let mut essai = lancer("panne", Format::Mp4, |_| {});
        essai.nourrir_jusqu_a(true, |a| a.duree >= Duration::from_millis(300));
        essai.depot.panne("débranché".into());
        let fini = essai.session.attendre().unwrap().unwrap();
        let dit = (tr().enregistrement.arrete_par_une_panne)("débranché");
        assert_eq!(fini.a_dire, Some(dit));
        assert!(mp4::apercu(&fini.fichier).unwrap().duree >= Duration::from_millis(300));
        std::fs::remove_dir_all(&essai.dossier).unwrap();
    }

    /// Le son se perd en route : le panneau le dit aussitôt, et la carte à la fin.
    #[test]
    fn un_son_perdu_en_route_se_dit_pendant_et_apres() {
        let mut essai = lancer("muette", Format::Mp4, |_| {});
        let a = essai.nourrir_jusqu_a(true, |a| a.niveau > 0.2);
        assert_eq!(a.son_perdu, None);
        essai.depot.panne_du_son("coupé".into());
        let a = essai.nourrir_jusqu_a(false, |a| a.son_perdu.is_some());
        assert_eq!(a.son_perdu.as_deref(), Some("coupé"));
        essai.session.arreter();
        let fini = essai.session.attendre().unwrap().unwrap();
        assert_eq!(fini.a_dire, Some((tr().enregistrement.son_perdu)("coupé")));
        std::fs::remove_dir_all(&essai.dossier).unwrap();
    }

    /// L'application se ferme sans rien demander : le fichier s'achève.
    #[test]
    fn une_session_lachee_acheve_son_fichier() {
        let essai = lancer("lachee", Format::Gif, |_| {});
        nourrir(&essai.depot, 6, false);
        let Essai {
            dossier, session, ..
        } = essai;
        drop(session);
        assert!(gif::apercu(&dossier.join("fini")).is_ok());
        std::fs::remove_dir_all(&dossier).unwrap();
    }

    /// L'encodeur en retard saute des images : elles ne s'accumulent pas.
    #[test]
    fn le_depot_ne_garde_qu_une_image() {
        let depot = Depot::default();
        let faible: Vec<_> = (0..50u8)
            .map(|n| {
                let trame = Trame::nouvelle([1, 1], Ordre::Rvb, vec![n; 4]).unwrap();
                depot.image(trame, Instant::now());
            })
            .collect();
        assert_eq!(faible.len(), 50);
        let pris = depot.prendre(Instant::now(), true);
        assert_eq!(pris.image.unwrap().0.octets, [49; 4]);
        assert!(depot.prendre(Instant::now(), true).image.is_none());
    }
}
