//! Un GIF écrit image par image, sans jamais en garder plus d'une.
//!
//! Chaque image ne porte que le rectangle qui a changé ; ce qui n'y a pas bougé est transparent.
//! C'est ce qui garde léger l'enregistrement d'une fenêtre où seul un menu s'ouvre. Jusqu'à 255
//! couleurs, l'image est exacte ; au-delà, une palette se calcule pour elle seule.

use super::images::Trame;
use super::rayon::Apercu;
use ccraft_coeur::ImageRvba;
use std::fs::File;
use std::io::{BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Une image attend sa durée : on ne la connaît qu'à la suivante.
struct EnAttente {
    image: gif::Frame<'static>,
    /// Quand elle paraît, en centièmes de seconde depuis le début.
    debut: u64,
}

pub struct Ecrivain<W: Write> {
    gif: gif::Encoder<W>,
    taille: [u32; 2],
    /// La dernière image donnée, telle que l'écran la montrait.
    precedente: Option<Vec<u8>>,
    attente: Option<EnAttente>,
}

/// La plus courte durée d'une image, en centièmes : en dessous, les navigateurs la jouent au
/// dixième de seconde.
const DELAI_MIN: u64 = 2;

impl<W: Write> Ecrivain<W> {
    pub fn nouveau(sortie: W, taille: [u32; 2]) -> Result<Self, String> {
        let [l, h] = taille.map(u16::try_from);
        let (Ok(l), Ok(h)) = (l, h) else {
            return Err("gif:65535".into());
        };
        let mut gif = gif::Encoder::new(sortie, l, h, &[]).map_err(|e| e.to_string())?;
        gif.set_repeat(gif::Repeat::Infinite)
            .map_err(|e| e.to_string())?;
        Ok(Ecrivain {
            gif,
            taille,
            precedente: None,
            attente: None,
        })
    }

    /// Ajoute `image`, parue à `quand` millisecondes. Une image identique à la précédente la
    /// prolonge ; une image trop proche d'elle attend : rend faux, et la suivante la remplacera.
    pub fn ajouter(&mut self, image: Trame, quand: u64) -> Result<bool, String> {
        if image.taille != self.taille {
            return Err("gif:taille".into());
        }
        let image = image.en_rvba().octets;
        let debut = (quand + 5) / 10;
        if let Some(attente) = &self.attente
            && debut < attente.debut + DELAI_MIN
        {
            return Ok(self.precedente.as_ref() == Some(&image));
        }
        let Some(difference) = difference(self.precedente.as_deref(), &image, self.taille) else {
            return Ok(true);
        };
        self.ecrire_l_attente(debut)?;
        self.attente = Some(EnAttente {
            image: difference,
            // La première paraît au début, quel qu'ait été le premier instant.
            debut: if self.precedente.is_none() { 0 } else { debut },
        });
        self.precedente = Some(image);
        Ok(true)
    }

    fn ecrire_l_attente(&mut self, fin: u64) -> Result<(), String> {
        let Some(EnAttente { mut image, debut }) = self.attente.take() else {
            return Ok(());
        };
        let mut reste = fin.saturating_sub(debut).max(DELAI_MIN);
        // Une durée tient sur seize bits : au-delà, un pixel transparent la prolonge.
        loop {
            let delai = reste.min(60_000);
            image.delay = delai as u16;
            self.gif.write_frame(&image).map_err(|e| e.to_string())?;
            reste -= delai;
            if reste == 0 {
                return Ok(());
            }
            image = gif::Frame::from_palette_pixels(1, 1, vec![0], vec![0; 6], Some(0));
            image.dispose = gif::DisposalMethod::Keep;
        }
    }

    /// Finit le fichier : la dernière image dure jusqu'à `quand`, en millisecondes.
    pub fn finir(mut self, quand: u64) -> Result<W, String> {
        self.ecrire_l_attente((quand + 5) / 10)?;
        self.gif.into_inner().map_err(|e| e.to_string())
    }
}

/// Un GIF qui se lit image par image, et recommence : une seule image tient en mémoire.
pub struct Lecteur {
    fichier: PathBuf,
    gif: gif::Decoder<BufReader<File>>,
    /// Ce que montre l'écran : les images déjà lues, l'une sur l'autre.
    toile: ImageDuGif,
}

/// Une image composée, et le temps qu'elle reste.
pub struct ImageDuGif {
    pub taille: [u32; 2],
    pub octets: Vec<u8>,
    pub duree: Duration,
}

fn ouvrir(fichier: &Path, decoder: bool) -> Result<gif::Decoder<BufReader<File>>, String> {
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    options.skip_frame_decoding(!decoder);
    let entree = BufReader::new(File::open(fichier).map_err(|e| e.to_string())?);
    options.read_info(entree).map_err(|e| e.to_string())
}

fn duree(image: &gif::Frame) -> Duration {
    Duration::from_millis(u64::from(image.delay) * 10)
}

impl Lecteur {
    pub fn ouvrir(fichier: &Path) -> Result<Lecteur, String> {
        let gif = ouvrir(fichier, true)?;
        let taille = [gif.width(), gif.height()].map(u32::from);
        Ok(Lecteur {
            fichier: fichier.to_path_buf(),
            gif,
            toile: ImageDuGif {
                taille,
                octets: vec![0; taille[0] as usize * taille[1] as usize * 4],
                duree: Duration::ZERO,
            },
        })
    }

    /// L'image suivante ; après la dernière, la première.
    pub fn suivante(&mut self) -> Result<&ImageDuGif, String> {
        let mut image = self.gif.read_next_frame().map_err(|e| e.to_string())?;
        if image.is_none() {
            self.gif = ouvrir(&self.fichier, true)?;
            self.toile.octets.fill(0);
            image = self.gif.read_next_frame().map_err(|e| e.to_string())?;
        }
        let image = image.ok_or("gif:vide")?;
        let [l, h] = self.toile.taille.map(|c| c as usize);
        let lignes = image
            .buffer
            .chunks_exact(usize::from(image.width).max(1) * 4);
        for (y, ligne) in lignes.enumerate() {
            for (x, p) in ligne.as_chunks::<4>().0.iter().enumerate() {
                let (x, y) = (x + usize::from(image.left), y + usize::from(image.top));
                if p[3] > 0 && x < l && y < h {
                    self.toile.octets[(y * l + x) * 4..][..4].copy_from_slice(p);
                }
            }
        }
        // Un délai nul se joue au dixième de seconde, comme dans un navigateur.
        self.toile.duree = duree(image);
        if self.toile.duree < Duration::from_millis(20) {
            self.toile.duree = Duration::from_millis(100);
        }
        Ok(&self.toile)
    }
}

/// La première image d'un GIF ; sa durée se lit dans les en-têtes des images, sans les décoder.
pub fn apercu(fichier: &Path) -> Result<Apercu, String> {
    let mut lecteur = Lecteur::ouvrir(fichier)?;
    let premiere = lecteur.suivante()?;
    let [l, h] = premiere.taille;
    let image = ImageRvba::new(l, h, premiere.octets.clone()).map_err(|e| e.to_string())?;
    let mut entetes = ouvrir(fichier, false)?;
    let mut total = Duration::ZERO;
    // Un fichier coupé garde ce qui se lit.
    while let Ok(Some(image)) = entetes.read_next_frame() {
        total += duree(image);
    }
    Ok(Apercu {
        image,
        taille: [l, h],
        duree: total,
    })
}

/// Ce qui change entre `avant` et `image`, en image GIF ; `None` si rien ne change.
fn difference(avant: Option<&[u8]>, image: &[u8], taille: [u32; 2]) -> Option<gif::Frame<'static>> {
    let [l, h] = taille.map(|c| c as usize);
    let pixels = image.as_chunks::<4>().0;
    let anciens = avant.map(|a| a.as_chunks::<4>().0);
    let change = |i: usize| anciens.is_none_or(|a| a[i] != pixels[i]);
    let (x0, y0, x1, y1) = match anciens {
        None => (0, 0, l, h),
        Some(anciens) => {
            let differe = |y: usize| anciens[y * l..][..l] != pixels[y * l..][..l];
            let y0 = (0..h).find(|&y| differe(y))?;
            let y1 = (y0..h).rfind(|&y| differe(y))? + 1;
            let (mut x0, mut x1) = (l, 0);
            for y in y0..y1 {
                if let Some(x) = (0..x0).find(|x| change(y * l + x)) {
                    x0 = x;
                }
                if let Some(x) = (x1..l).rfind(|x| change(y * l + x)) {
                    x1 = x + 1;
                }
            }
            (x0, y0, x1, y1)
        }
    };
    let changes = || {
        (y0..y1)
            .flat_map(move |y| (y * l + x0)..(y * l + x1))
            .filter(|&i| change(i))
            .map(|i| pixels[i])
    };
    let palette = Palette::de(changes);
    let transparent = palette.couleurs.len() as u8;
    let mut indices = Vec::with_capacity((x1 - x0) * (y1 - y0));
    let mut cache = Cache::default();
    for y in y0..y1 {
        for i in (y * l + x0)..(y * l + x1) {
            indices.push(if change(i) {
                palette.indice(pixels[i], &mut cache)
            } else {
                transparent
            });
        }
    }
    let mut couleurs: Vec<u8> = palette.couleurs.concat();
    couleurs.extend([0, 0, 0]);
    let mut f = gif::Frame::from_palette_pixels(
        (x1 - x0) as u16,
        (y1 - y0) as u16,
        indices,
        couleurs,
        anciens.map(|_| transparent),
    );
    f.left = x0 as u16;
    f.top = y0 as u16;
    f.dispose = gif::DisposalMethod::Keep;
    Some(f)
}

/// Les couleurs d'une image : 255 au plus, la dernière place revient au transparent.
struct Palette {
    couleurs: Vec<[u8; 3]>,
    /// Pour chaque couleur à cinq bits par canal, sa place dans la palette. Vide si la palette
    /// est exacte.
    places: Vec<u8>,
    exactes: std::collections::HashMap<[u8; 3], u8>,
}

/// La dernière couleur cherchée : un aplat se lit une fois.
#[derive(Default)]
struct Cache(Option<([u8; 4], u8)>);

const MAX: usize = 255;

/// La case d'une couleur parmi les 32 768 de l'histogramme.
fn case(p: [u8; 3]) -> usize {
    (usize::from(p[0]) >> 3) << 10 | (usize::from(p[1]) >> 3) << 5 | usize::from(p[2]) >> 3
}

/// Ce que contient une case ou une boîte : combien de pixels, leur somme et la somme de leurs
/// carrés par canal.
#[derive(Clone, Copy, Default)]
struct Poids {
    nombre: u64,
    somme: [u64; 3],
    carres: [u64; 3],
}

impl Poids {
    fn ajouter(&mut self, autre: &Poids) {
        self.nombre += autre.nombre;
        for c in 0..3 {
            self.somme[c] += autre.somme[c];
            self.carres[c] += autre.carres[c];
        }
    }

    /// L'erreur commise en montrant ces pixels sous leur couleur moyenne, par canal.
    fn erreurs(&self) -> [f64; 3] {
        std::array::from_fn(|c| {
            let s = self.somme[c] as f64;
            self.carres[c] as f64 - s * s / self.nombre.max(1) as f64
        })
    }

    fn moyenne(&self) -> [u8; 3] {
        self.somme
            .map(|s| ((s + self.nombre / 2) / self.nombre.max(1)) as u8)
    }
}

impl Palette {
    fn de<I: Iterator<Item = [u8; 4]>>(pixels: impl Fn() -> I) -> Palette {
        let mut exactes = std::collections::HashMap::new();
        let mut couleurs = Vec::new();
        let mut derniere = None;
        let mut trop = false;
        for [r, v, b, _] in pixels() {
            let p = [r, v, b];
            if derniere == Some(p) {
                continue;
            }
            derniere = Some(p);
            if !exactes.contains_key(&p) {
                if couleurs.len() == MAX {
                    trop = true;
                    break;
                }
                exactes.insert(p, couleurs.len() as u8);
                couleurs.push(p);
            }
        }
        if !trop {
            return Palette {
                couleurs,
                places: Vec::new(),
                exactes,
            };
        }
        // Au-delà : la boîte dont la couleur moyenne trahit le plus de pixels se coupe en deux,
        // là où l'erreur baisse le plus. Un aplat, qui pèse beaucoup, garde ainsi sa couleur.
        let mut cases = vec![Poids::default(); 1 << 15];
        for [r, v, b, _] in pixels() {
            let p = [r, v, b];
            let c = &mut cases[case(p)];
            c.nombre += 1;
            for (i, v) in p.into_iter().enumerate() {
                c.somme[i] += u64::from(v);
                c.carres[i] += u64::from(v) * u64::from(v);
            }
        }
        let pleines: Vec<u16> = (0..cases.len() as u16)
            .filter(|&i| cases[usize::from(i)].nombre > 0)
            .collect();
        let peser = |boite: &[u16]| {
            let mut p = Poids::default();
            for &i in boite {
                p.ajouter(&cases[usize::from(i)]);
            }
            p
        };
        let total = peser(&pleines);
        let mut boites = vec![(pleines, total)];
        while boites.len() < MAX {
            let pire = boites
                .iter()
                .enumerate()
                .filter(|(_, (cases, _))| cases.len() > 1)
                .map(|(i, (_, p))| (i, p.erreurs().iter().sum::<f64>()))
                .max_by(|a, b| a.1.total_cmp(&b.1));
            let Some((i, _)) = pire else {
                break;
            };
            let (mut boite, poids) = boites.swap_remove(i);
            let erreurs = poids.erreurs();
            // L'axe où les cases diffèrent vraiment, et où l'erreur est la plus grande.
            let composante = |i: u16, axe: usize| (i >> (10 - 5 * axe)) & 31;
            let axe = (0..3)
                .filter(|&a| {
                    boite
                        .iter()
                        .any(|&i| composante(i, a) != composante(boite[0], a))
                })
                .max_by(|&a, &b| erreurs[a].total_cmp(&erreurs[b]))
                .unwrap_or(0);
            boite.sort_unstable_by_key(|&i| composante(i, axe));
            let mut gauche = Poids::default();
            let mut meilleure = (f64::INFINITY, 1);
            for k in 1..boite.len() {
                gauche.ajouter(&cases[usize::from(boite[k - 1])]);
                let mut droite = poids;
                droite.nombre -= gauche.nombre;
                for c in 0..3 {
                    droite.somme[c] -= gauche.somme[c];
                    droite.carres[c] -= gauche.carres[c];
                }
                let erreur =
                    gauche.erreurs().iter().sum::<f64>() + droite.erreurs().iter().sum::<f64>();
                if erreur < meilleure.0 {
                    meilleure = (erreur, k);
                }
            }
            let droite = boite.split_off(meilleure.1);
            let (pg, pd) = (peser(&boite), peser(&droite));
            boites.push((boite, pg));
            boites.push((droite, pd));
        }
        let mut places = vec![0; 1 << 15];
        let mut couleurs = Vec::with_capacity(boites.len());
        for (cases, poids) in boites {
            for i in cases {
                places[usize::from(i)] = couleurs.len() as u8;
            }
            couleurs.push(poids.moyenne());
        }
        Palette {
            couleurs,
            places,
            exactes: std::collections::HashMap::new(),
        }
    }

    fn indice(&self, pixel: [u8; 4], cache: &mut Cache) -> u8 {
        if let Some((p, i)) = cache.0
            && p == pixel
        {
            return i;
        }
        let [r, v, b, _] = pixel;
        let i = if self.places.is_empty() {
            self.exactes.get(&[r, v, b]).copied().unwrap_or_default()
        } else {
            self.places[case([r, v, b])]
        };
        cache.0 = Some((pixel, i));
        i
    }
}

#[cfg(test)]
mod tests {
    use super::super::images::Ordre;
    use super::*;

    fn trame(taille: [u32; 2], f: impl Fn(u32, u32) -> [u8; 3]) -> Trame {
        let octets = (0..taille[1])
            .flat_map(|y| (0..taille[0]).map(move |x| (x, y)))
            .flat_map(|(x, y)| {
                let [r, v, b] = f(x, y);
                [r, v, b, 255]
            })
            .collect();
        Trame::nouvelle(taille, Ordre::Rvb, octets).unwrap()
    }

    /// Ce qu'un lecteur montre : chaque image composée sur les précédentes, et sa durée.
    fn relire(octets: &[u8]) -> (Vec<(Vec<u8>, u64)>, gif::Repeat, Vec<[u16; 4]>) {
        let mut options = gif::DecodeOptions::new();
        options.set_color_output(gif::ColorOutput::RGBA);
        let mut lecteur = options.read_info(octets).unwrap();
        let l = usize::from(lecteur.width());
        let mut ecran = vec![0; l * usize::from(lecteur.height()) * 4];
        let (mut images, mut cadres) = (Vec::new(), Vec::new());
        while let Some(f) = lecteur.read_next_frame().unwrap() {
            for (y, ligne) in f.buffer.chunks(usize::from(f.width) * 4).enumerate() {
                for (x, p) in ligne.as_chunks::<4>().0.iter().enumerate() {
                    if p[3] > 0 {
                        let i = ((y + usize::from(f.top)) * l + x + usize::from(f.left)) * 4;
                        ecran[i..i + 4].copy_from_slice(p);
                    }
                }
            }
            images.push((ecran.clone(), u64::from(f.delay) * 10));
            cadres.push([f.left, f.top, f.width, f.height]);
        }
        let repete = lecteur.repeat();
        (images, repete, cadres)
    }

    #[test]
    fn une_petite_palette_est_exacte_et_seul_le_change_s_ecrit() {
        let fond = |x: u32, y: u32| [(x * 5) as u8, (y * 7) as u8, 40];
        let a = trame([12, 10], fond);
        let b = trame([12, 10], |x, y| {
            if (3..6).contains(&x) && (4..9).contains(&y) {
                [250, 10, 10]
            } else {
                fond(x, y)
            }
        });
        let mut e = Ecrivain::nouveau(Vec::new(), [12, 10]).unwrap();
        for (image, quand) in [(&a, 0), (&a, 100), (&b, 200), (&b, 300), (&a, 404)] {
            assert!(e.ajouter(image.clone(), quand).unwrap());
        }
        let (images, repete, cadres) = relire(&e.finir(1000).unwrap());
        assert_eq!(repete, gif::Repeat::Infinite);
        assert_eq!(
            images,
            [
                (a.octets.clone(), 200),
                (b.octets.clone(), 200),
                (a.octets.clone(), 600)
            ]
        );
        assert_eq!(cadres, [[0, 0, 12, 10], [3, 4, 3, 5], [3, 4, 3, 5]]);
    }

    #[test]
    fn au_dela_de_255_couleurs_un_aplat_reste_exact_et_le_reste_proche() {
        // Un dégradé de 4096 couleurs, et un aplat qui occupe les trois quarts de l'image.
        let image = trame([128, 128], |x, y| {
            if y < 96 {
                [37, 41, 53]
            } else {
                [(x * 2) as u8, ((y - 96) * 8) as u8, 128]
            }
        });
        let mut e = Ecrivain::nouveau(Vec::new(), [128, 128]).unwrap();
        assert!(e.ajouter(image.clone(), 0).unwrap());
        let (images, _, _) = relire(&e.finir(100).unwrap());
        let rendue = &images[0].0;
        assert_eq!(rendue[..4], [37, 41, 53, 255]);
        let pire = rendue
            .iter()
            .zip(&image.octets)
            .map(|(a, b)| a.abs_diff(*b))
            .max();
        assert!(pire.unwrap() <= 16, "{pire:?}");
    }

    #[test]
    fn un_gif_se_relit_en_boucle() {
        let fichier = std::env::temp_dir().join(format!("cc-boucle-{}.gif", std::process::id()));
        let [a, b] = [[10, 20, 30], [200, 20, 30]].map(|p| {
            trame(
                [6, 4],
                move |x, y| if (x, y) == (3, 2) { p } else { [9, 9, 9] },
            )
        });
        let sortie = File::create(&fichier).unwrap();
        let mut e = Ecrivain::nouveau(sortie, [6, 4]).unwrap();
        e.ajouter(a.clone(), 0).unwrap();
        e.ajouter(b.clone(), 300).unwrap();
        e.finir(800).unwrap();
        let mut lecteur = Lecteur::ouvrir(&fichier).unwrap();
        for (image, ms) in [(&a, 300), (&b, 500), (&a, 300), (&b, 500)] {
            let lue = lecteur.suivante().unwrap();
            assert_eq!(lue.octets, image.octets);
            assert_eq!(lue.duree.as_millis(), ms);
        }
        std::fs::remove_file(fichier).unwrap();
    }

    #[test]
    fn les_durees_ne_derivent_pas_et_une_image_trop_proche_attend() {
        let couleur = |n: u8| trame([4, 4], |_, _| [n, n, n]);
        let mut e = Ecrivain::nouveau(Vec::new(), [4, 4]).unwrap();
        // Quinze images par seconde : 66,67 ms chacune.
        for n in 0..30u64 {
            assert!(e.ajouter(couleur(n as u8), n * 1000 / 15).unwrap());
        }
        // Dix millisecondes plus tard : trop tôt, elle reviendra.
        assert!(!e.ajouter(couleur(99), 29 * 1000 / 15 + 10).unwrap());
        let (images, _, _) = relire(&e.finir(2000).unwrap());
        assert_eq!(images.len(), 30);
        assert_eq!(images.iter().map(|(_, d)| d).sum::<u64>(), 2000);
    }

    #[test]
    fn une_image_fixe_plus_longue_que_seize_bits_garde_sa_duree() {
        let a = trame([4, 4], |x, _| [x as u8, 0, 0]);
        let mut e = Ecrivain::nouveau(Vec::new(), [4, 4]).unwrap();
        e.ajouter(a.clone(), 0).unwrap();
        let (images, _, _) = relire(&e.finir(1_500_000).unwrap());
        assert_eq!(images.iter().map(|(_, d)| d).sum::<u64>(), 1_500_000);
        assert!(images.iter().all(|(i, _)| *i == a.octets));
    }
}
