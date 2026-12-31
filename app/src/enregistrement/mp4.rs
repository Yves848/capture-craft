//! Une vidéo MP4 — H.264, et AAC pour le son du bureau — écrite au fil de l'eau.
//!
//! Images et son partent dans le fichier par morceaux d'une seconde ; ne reste en mémoire que la
//! table de ce qui y est, une douzaine d'octets par image. La table s'écrit à la fin : un fichier
//! qu'on n'a pas fini ne se lit pas, et ne se range donc jamais.

use super::images::{Trame, en_rvba, taille_paire};
use super::rayon::Apercu;
use super::son::{CADENCE, VOIES};
use ccraft_coeur::ImageRvba;
use mp4::{Mp4Config, Mp4Reader, Mp4Sample, Mp4Track, Mp4Writer, TrackConfig};
use rusty_h264::{Decoder, Encoder, EncoderConfig, Preset};
use std::fs::File;
use std::io::{BufReader, Seek, Write};
use std::path::Path;

/// L'unité de temps du fichier et de ses deux pistes : celle du son. La bibliothèque additionne
/// des durées arrondies vers le bas dans l'unité du fichier ; une autre unité que celle des
/// pistes raccourcirait un enregistrement de dix minutes de plusieurs secondes.
const UNITE: u32 = CADENCE;

/// La finesse de l'image : les textes restent nets, un écran qui défile tient en quelques
/// mégaoctets par minute.
const QUANTIFICATION: u8 = 24;

/// Débit du son, en bits par seconde.
const DEBIT_DU_SON: u32 = 160_000;

/// Le plus grand côté, et la plus grande surface en blocs de 16 × 16, que lisent les décodeurs
/// matériels en H.264 : au-delà, la vidéo se réduit.
const COTE_MAX: u32 = 4096;
const BLOCS_MAX: u32 = 36_864;

/// La taille de la vidéo d'une région : la sienne, paire, réduite si aucun lecteur ne la lirait.
pub fn taille_de_la_video([l, h]: [u32; 2]) -> Option<[u32; 2]> {
    let blocs = |[l, h]: [u32; 2]| l.div_ceil(16) * h.div_ceil(16);
    let mut taille = [l, h];
    let mut echelle = (f64::from(COTE_MAX) / f64::from(l.max(h).max(1))).min(1.0);
    while echelle < 1.0 || blocs(taille) > BLOCS_MAX {
        taille = [l, h].map(|c| ((f64::from(c) * echelle).floor() as u32).max(2));
        if blocs(taille) <= BLOCS_MAX {
            break;
        }
        echelle *= 0.99;
    }
    taille_paire(taille)
}

/// Le niveau H.264 d'une vidéo de cette taille, à cette cadence : ce qu'un lecteur doit savoir
/// faire pour la lire.
fn niveau([l, h]: [u32; 2], cadence: u32) -> u8 {
    let blocs = l.div_ceil(16) * h.div_ceil(16);
    [
        (31, 3_600, 108_000),
        (40, 8_192, 245_760),
        (42, 8_704, 522_240),
        (50, 22_080, 589_824),
        (51, 36_864, 983_040),
    ]
    .into_iter()
    .find(|&(_, surface, debit)| blocs <= surface && blocs * cadence <= debit)
    .map_or(52, |(niveau, _, _)| niveau)
}

/// Une image codée, qui attend sa durée.
struct EnAttente {
    octets: Vec<u8>,
    cle: bool,
    debut: u64,
}

struct Son {
    encodeur: ruaac::AacEncoder,
    /// Ce que l'encodeur retarde : autant d'échantillons du début ne lui sont pas donnés, et le
    /// son tombe à sa place.
    a_sauter: usize,
    /// Moins d'une trame d'AAC, entrelacée.
    reste: Vec<f32>,
    recus: u64,
}

pub struct Ecrivain<W: Write + Seek> {
    mp4: Mp4Writer<W>,
    encodeur: Encoder,
    taille: [u32; 2],
    attente: Option<EnAttente>,
    son: Option<Son>,
}

const TRAME_AAC: usize = 1024;
const IMAGES: u32 = 1;
const SON: u32 = 2;

fn en_unites(ms: u64) -> u64 {
    ms * u64::from(UNITE) / 1000
}

impl<W: Write + Seek> Ecrivain<W> {
    /// Un fichier d'images de `taille`, paire, `cadence` images par seconde au plus.
    pub fn nouveau(sortie: W, taille: [u32; 2], cadence: u32, son: bool) -> Result<Self, String> {
        let e = |e: &dyn std::fmt::Display| format!("mp4:{e}");
        let mut c = EncoderConfig::baseline(taille[0] as usize, taille[1] as usize);
        c.preset = Preset::Fast;
        c.qp = QUANTIFICATION;
        c.level_idc = niveau(taille, cadence);
        // Les images clés se demandent : elles coûtent cinq images, et se cachent quand rien ne
        // bouge.
        c.gop_size = u32::MAX;
        c.scenecut = 0;
        c.lookahead = 0;
        let encodeur = Encoder::new(c).map_err(|x| e(&format!("{x:?}")))?;
        let marque = |m: &str| m.parse().map_err(|x: mp4::Error| e(&x));
        let config = Mp4Config {
            major_brand: marque("isom")?,
            minor_version: 512,
            compatible_brands: ["isom", "iso2", "avc1", "mp41"]
                .into_iter()
                .map(marque)
                .collect::<Result<_, _>>()?,
            timescale: UNITE,
        };
        let son = if son {
            let options = ruaac::EncoderOptions::new(CADENCE, VOIES).bitrate(DEBIT_DU_SON);
            let encodeur = ruaac::AacEncoder::new(&options).map_err(|x| e(&x))?;
            Some(Son {
                a_sauter: encodeur.priming(),
                encodeur,
                reste: Vec::new(),
                recus: 0,
            })
        } else {
            None
        };
        Ok(Ecrivain {
            mp4: Mp4Writer::write_start(sortie, &config).map_err(|x| e(&x))?,
            encodeur,
            taille,
            attente: None,
            son,
        })
    }

    /// Ajoute une image parue à `quand` millisecondes ; la première l'est à zéro. `cle` : une
    /// image d'où la lecture peut repartir.
    pub fn image(&mut self, image: &Trame, quand: u64, cle: bool) -> Result<(), String> {
        let yuv = (image.taille == self.taille)
            .then(|| image.en_yuv())
            .flatten()
            .ok_or("mp4:taille")?;
        if cle {
            self.encodeur.request_keyframe();
        }
        let brut = self
            .encodeur
            .try_encode(&yuv)
            .map_err(|e| format!("h264:{e:?}"))?;
        let mut octets = Vec::with_capacity(brut.len() + 16);
        let (mut sps, mut pps, mut cle) = (None, None, false);
        for nal in nals(&brut) {
            match nal[0] & 31 {
                7 => sps = Some(avec_les_couleurs(nal)),
                8 => pps = Some(nal.to_vec()),
                genre => {
                    cle |= genre == 5;
                    octets.extend_from_slice(&(nal.len() as u32).to_be_bytes());
                    octets.extend_from_slice(nal);
                }
            }
        }
        if octets.is_empty() {
            return Err("h264:image".into());
        }
        let debut = match &self.attente {
            None => {
                self.ouvrir_les_pistes(sps.ok_or("h264:sps")?, pps.ok_or("h264:pps")?)?;
                0
            }
            Some(_) => en_unites(quand),
        };
        self.ecrire_l_attente(debut)?;
        self.attente = Some(EnAttente { octets, cle, debut });
        Ok(())
    }

    fn ouvrir_les_pistes(&mut self, sps: Vec<u8>, pps: Vec<u8>) -> Result<(), String> {
        let mut video = TrackConfig::from(mp4::AvcConfig {
            width: self.taille[0] as u16,
            height: self.taille[1] as u16,
            seq_param_set: sps,
            pic_param_set: pps,
        });
        video.timescale = UNITE;
        self.mp4.add_track(&video).map_err(|e| e.to_string())?;
        if self.son.is_some() {
            let mut son = TrackConfig::from(mp4::AacConfig {
                bitrate: DEBIT_DU_SON,
                ..Default::default()
            });
            son.timescale = UNITE;
            self.mp4.add_track(&son).map_err(|e| e.to_string())?;
        }
        Ok(())
    }

    fn ecrire_l_attente(&mut self, fin: u64) -> Result<(), String> {
        let Some(EnAttente { octets, cle, debut }) = self.attente.take() else {
            return Ok(());
        };
        self.mp4
            .write_sample(
                IMAGES,
                &Mp4Sample {
                    start_time: debut,
                    duration: fin.saturating_sub(debut).max(1) as u32,
                    rendering_offset: 0,
                    is_sync: cle,
                    bytes: octets.into(),
                },
            )
            .map_err(|e| e.to_string())
    }

    /// Ajoute du son, à la suite de celui qui précède ; le premier échantillon s'entend avec la
    /// première image, qui doit déjà être là.
    pub fn son(&mut self, echantillons: &[f32]) -> Result<(), String> {
        let Some(son) = &mut self.son else {
            return Ok(());
        };
        son.recus += (echantillons.len() / VOIES) as u64;
        let saut = son.a_sauter.min(echantillons.len() / VOIES);
        son.a_sauter -= saut;
        son.reste.extend_from_slice(&echantillons[saut * VOIES..]);
        let entieres = son.reste.len() / (TRAME_AAC * VOIES);
        let mut separees = vec![0.0; TRAME_AAC * VOIES];
        let mut paquet = Vec::new();
        for n in 0..entieres {
            let trame = &son.reste[n * TRAME_AAC * VOIES..][..TRAME_AAC * VOIES];
            for (i, p) in trame.as_chunks::<VOIES>().0.iter().enumerate() {
                for (voie, v) in p.iter().enumerate() {
                    separees[voie * TRAME_AAC + i] = v.clamp(-1.0, 1.0);
                }
            }
            if son
                .encodeur
                .encode(&separees, &mut paquet)
                .map_err(|e| format!("aac:{e}"))?
            {
                ecrire_le_son(&mut self.mp4, std::mem::take(&mut paquet))?;
            }
        }
        son.reste.drain(..entieres * TRAME_AAC * VOIES);
        Ok(())
    }

    /// Finit le fichier : la dernière image et le son durent jusqu'à `quand`, en millisecondes.
    pub fn finir(mut self, quand: u64) -> Result<W, String> {
        if self.attente.is_none() {
            return Err("mp4:image".into());
        }
        self.ecrire_l_attente(en_unites(quand))?;
        if let Some(son) = &self.son {
            // Du silence jusqu'au bout, et de quoi remplir la dernière trame.
            let manque = en_unites(quand).saturating_sub(son.recus) as usize;
            self.son(&vec![0.0; (manque + TRAME_AAC) * VOIES])?;
        }
        if let Some(mut son) = self.son.take() {
            let mut paquet = Vec::new();
            while son
                .encodeur
                .finish(&mut paquet)
                .map_err(|e| format!("aac:{e}"))?
            {
                ecrire_le_son(&mut self.mp4, std::mem::take(&mut paquet))?;
            }
        }
        self.mp4.write_end().map_err(|e| e.to_string())?;
        Ok(self.mp4.into_writer())
    }
}

fn ecrire_le_son<W: Write + Seek>(mp4: &mut Mp4Writer<W>, paquet: Vec<u8>) -> Result<(), String> {
    mp4.write_sample(
        SON,
        &Mp4Sample {
            start_time: 0,
            duration: TRAME_AAC as u32,
            rendering_offset: 0,
            is_sync: true,
            bytes: paquet.into(),
        },
    )
    .map_err(|e| e.to_string())
}

/// Le début d'un flux H.264 : de quoi lire les images de `piste`, avec leurs délimiteurs.
fn entete(piste: &Mp4Track) -> Result<Vec<u8>, String> {
    let mut flux = Vec::new();
    for bloc in [
        piste.sequence_parameter_set(),
        piste.picture_parameter_set(),
    ] {
        flux.extend([0, 0, 0, 1]);
        flux.extend_from_slice(bloc.map_err(|e| e.to_string())?);
    }
    Ok(flux)
}

/// Ajoute à `flux` une image du fichier : chaque bloc y est précédé de sa longueur, un délimiteur
/// la remplace.
fn ajouter_l_image(flux: &mut Vec<u8>, mut image: &[u8]) {
    while let Some((longueur, reste)) = image.split_first_chunk::<4>() {
        let (bloc, suite) = reste.split_at(reste.len().min(u32::from_be_bytes(*longueur) as usize));
        flux.extend([0, 0, 0, 1]);
        flux.extend_from_slice(bloc);
        image = suite;
    }
}

/// La première image d'une vidéo, et sa durée.
pub fn apercu(fichier: &Path) -> Result<Apercu, String> {
    let e = |e: &dyn std::fmt::Display| e.to_string();
    let entree = File::open(fichier).map_err(|x| e(&x))?;
    let octets = entree.metadata().map_err(|x| e(&x))?.len();
    let mut lecteur = Mp4Reader::read_header(BufReader::new(entree), octets).map_err(|x| e(&x))?;
    let (piste, mut flux) = lecteur
        .tracks()
        .iter()
        .find_map(|(n, piste)| Some((*n, entete(piste).ok()?)))
        .ok_or("mp4:h264")?;
    let premiere = lecteur
        .read_sample(piste, 1)
        .map_err(|x| e(&x))?
        .ok_or("mp4:vide")?;
    ajouter_l_image(&mut flux, &premiere.bytes);
    let image = Decoder::new()
        .decode(&flux)
        .map_err(|x| format!("mp4:{x:?}"))?
        .ok_or("mp4:vide")?;
    let taille = [image.width as u32, image.height as u32];
    Ok(Apercu {
        image: ImageRvba::new(taille[0], taille[1], en_rvba(&image)).map_err(|x| e(&x))?,
        taille,
        duree: lecteur.duration(),
    })
}

/// Les blocs d'une suite Annex B, sans leurs délimiteurs.
pub fn nals(b: &[u8]) -> Vec<&[u8]> {
    let mut debut = None;
    let mut blocs = vec![];
    let mut i = 0;
    while i + 3 <= b.len() {
        if b[i..i + 3] != [0, 0, 1] {
            i += 1;
            continue;
        }
        if let Some(a) = debut {
            let fin = if b[i - 1] == 0 { i - 1 } else { i };
            if a < fin {
                blocs.push(&b[a..fin]);
            }
        }
        i += 3;
        debut = Some(i);
    }
    if let Some(a) = debut
        && a < b.len()
    {
        blocs.push(&b[a..]);
    }
    blocs
}

/// Le SPS, auquel s'ajoute ce que l'encodeur ne dit pas : les couleurs sont celles de BT.709,
/// avec la courbe de sRGB. Sans cela, chaque lecteur devine d'après la taille de l'image, et une
/// petite région sortirait avec d'autres couleurs qu'une grande.
fn avec_les_couleurs(sps: &[u8]) -> Vec<u8> {
    // Les octets d'échappement — 3 après deux zéros — ne font pas partie du contenu.
    let mut contenu = Vec::with_capacity(sps.len());
    for &o in sps {
        if o == 3 && contenu.ends_with(&[0, 0]) {
            continue;
        }
        contenu.push(o);
    }
    let mut bits: Vec<bool> = contenu
        .iter()
        .flat_map(|o| (0..8).rev().map(move |i| o >> i & 1 == 1))
        .collect();
    // Le bit d'arrêt, puis, juste avant lui, « pas d'information de présentation ».
    let Some(arret) = bits.iter().rposition(|&b| b) else {
        return sps.to_vec();
    };
    if arret == 0 || bits[arret - 1] {
        return sps.to_vec();
    }
    bits.truncate(arret - 1);
    let mut ecrire = |valeur: u32, longueur: u32| {
        bits.extend((0..longueur).rev().map(|i| valeur >> i & 1 == 1));
    };
    ecrire(1, 1); // vui_parameters_present_flag
    ecrire(0, 2); // proportions des pixels, surbalayage : rien à dire
    ecrire(1, 1); // video_signal_type_present_flag
    ecrire(5, 3); // video_format : non précisé
    ecrire(0, 1); // plage vidéo
    ecrire(1, 1); // colour_description_present_flag
    ecrire(1, 8); // primaires de BT.709
    ecrire(13, 8); // courbe de sRGB
    ecrire(1, 8); // matrice de BT.709
    ecrire(0, 6); // chrominance, horloge, HRD (2), structure, restrictions : absents
    ecrire(1, 1); // bit d'arrêt
    bits.resize(bits.len().next_multiple_of(8), false);
    let mut sortie = Vec::with_capacity(bits.len() / 8 + 2);
    for octet in bits.as_chunks::<8>().0 {
        let o = octet.iter().fold(0u8, |o, &b| o << 1 | u8::from(b));
        if o <= 3 && sortie.ends_with(&[0, 0]) {
            sortie.push(3);
        }
        sortie.push(o);
    }
    sortie
}

#[cfg(test)]
mod tests {
    use super::super::images::Ordre;
    use super::*;
    use std::io::Cursor;

    fn unie(taille: [u32; 2], n: u8) -> Trame {
        let octets = [n, n, n, 255].repeat((taille[0] * taille[1]) as usize);
        Trame::nouvelle(taille, Ordre::Bvr, octets).unwrap()
    }

    /// Les images d'une vidéo : leur début et leur fin en millisecondes, et leur gris.
    fn relire(octets: &[u8]) -> (Vec<(u64, u64, u8)>, u64) {
        let mut lecteur =
            mp4::Mp4Reader::read_header(Cursor::new(octets), octets.len() as u64).unwrap();
        let piste = &lecteur.tracks()[&IMAGES];
        assert_eq!(piste.timescale(), UNITE);
        let nombre = piste.sample_count();
        let mut brut = entete(piste).unwrap();
        let mut decodeur = Decoder::new();
        let mut images = Vec::new();
        for n in 1..=nombre {
            let e = lecteur.read_sample(IMAGES, n).unwrap().unwrap();
            ajouter_l_image(&mut brut, &e.bytes);
            let f = decodeur.decode(&brut).unwrap().unwrap();
            brut.clear();
            let ms = |t: u64| t * 1000 / u64::from(UNITE);
            images.push((
                ms(e.start_time),
                ms(e.start_time + u64::from(e.duration)),
                f.y[0],
            ));
        }
        let duree = lecteur.moov.mvhd.duration * 1000 / u64::from(lecteur.moov.mvhd.timescale);
        (images, duree)
    }

    #[test]
    fn les_images_se_relisent_a_leur_heure_et_la_derniere_dure_jusqu_a_l_arret() {
        let mut e = Ecrivain::nouveau(Cursor::new(Vec::new()), [34, 18], 30, false).unwrap();
        e.image(&unie([34, 18], 0), 3, true).unwrap();
        e.image(&unie([34, 18], 255), 400, false).unwrap();
        e.image(&unie([34, 18], 0), 1500, true).unwrap();
        let octets = e.finir(4000).unwrap().into_inner();
        let (images, duree) = relire(&octets);
        assert_eq!(images, [(0, 400, 16), (400, 1500, 235), (1500, 4000, 16)]);
        assert_eq!(duree, 4000);
    }

    /// Les durées s'additionnent sans arrondi : dans une autre unité que celle des pistes,
    /// chaque image en perdrait un peu, et dix minutes en feraient neuf minutes cinquante.
    #[test]
    fn les_durees_s_additionnent_sans_arrondi() {
        let mut e = Ecrivain::nouveau(Cursor::new(Vec::new()), [16, 16], 30, true).unwrap();
        let noire = unie([16, 16], 0);
        for n in 0..600u64 {
            e.image(&noire, n * 1000 / 30, n == 0).unwrap();
        }
        let octets = e.finir(20_000).unwrap().into_inner();
        let lecteur =
            mp4::Mp4Reader::read_header(Cursor::new(&octets), octets.len() as u64).unwrap();
        for (piste, tolerance) in [(IMAGES, 0), (SON, 45)] {
            let t = &lecteur.tracks()[&piste].trak;
            let ms = |d: u64| d * 1000 / u64::from(UNITE);
            for duree in [ms(t.tkhd.duration), ms(t.mdia.mdhd.duration)] {
                assert!(duree.abs_diff(20_000) <= tolerance, "{piste} : {duree}");
            }
        }
    }

    #[test]
    fn le_son_tombe_a_sa_place() {
        let mut e = Ecrivain::nouveau(Cursor::new(Vec::new()), [16, 16], 30, true).unwrap();
        e.image(&unie([16, 16], 0), 0, true).unwrap();
        // Une seconde de silence, puis un son franc, donné par morceaux inégaux.
        let mut pcm = vec![0.0; 48_000 * VOIES];
        pcm.extend((0..24_000).flat_map(|n| [(n as f32 * 0.3).sin() * 0.8; VOIES]));
        for morceau in pcm.chunks(7_314) {
            e.son(morceau).unwrap();
        }
        let octets = e.finir(2000).unwrap().into_inner();
        let mut lecteur =
            mp4::Mp4Reader::read_header(Cursor::new(&octets), octets.len() as u64).unwrap();
        // La configuration que lira un lecteur : AAC-LC, 48 kHz, deux voies.
        let config = ruaac::AudioSpecificConfig::parse(&[0x11, 0x90]).unwrap();
        let mut decodeur = ruaac::AacDecoder::new(&config).unwrap();
        let mut gauche = Vec::new();
        let mut trame = vec![0.0; TRAME_AAC * VOIES];
        for n in 1..=lecteur.tracks()[&SON].sample_count() {
            let e = lecteur.read_sample(SON, n).unwrap().unwrap();
            decodeur.decode(&e.bytes, &mut trame).unwrap();
            gauche.extend_from_slice(&trame[..TRAME_AAC]);
        }
        let debut = gauche.iter().position(|v| v.abs() > 0.4).unwrap();
        assert!(debut.abs_diff(48_000) < 240, "{debut}");
        let fin = gauche.iter().rposition(|v| v.abs() > 0.4).unwrap();
        assert!(fin.abs_diff(72_000) < 240, "{fin}");
    }

    #[test]
    fn les_couleurs_s_ajoutent_au_sps_sans_rien_y_changer_d_autre() {
        // Sans information de présentation, bit d'arrêt compris : 1010 0|1 00.
        let avec = avec_les_couleurs(&[0x67, 0b1010_0100]);
        // …1010 | 1 00 1 101 0 1 00000001 00001101 00000001 000000 1
        assert_eq!(
            avec,
            [
                0x67,
                0b1010_1001,
                0b1010_1000,
                0b0000_1000,
                0b0110_1000,
                0b0000_1000,
                0b0001_0000
            ]
        );
        // L'échappement des zéros s'enlève et se remet.
        let avec = avec_les_couleurs(&[0x67, 0, 0, 3, 1, 0b1010_0100]);
        assert_eq!(avec[..6], [0x67, 0, 0, 3, 1, 0b1010_1001]);
        // Un SPS qui en a déjà une ne change pas.
        assert_eq!(avec_les_couleurs(&[0x67, 0b1010_1100]), [0x67, 0b1010_1100]);
    }

    #[test]
    fn une_region_plus_grande_que_ce_qui_se_lit_se_reduit() {
        assert_eq!(taille_de_la_video([1921, 1081]), Some([1920, 1080]));
        assert_eq!(taille_de_la_video([3840, 2400]), Some([3840, 2400]));
        let [l, h] = taille_de_la_video([5120, 2880]).unwrap();
        assert!(l <= 4096 && l.div_ceil(16) * h.div_ceil(16) <= BLOCS_MAX && l > 3900);
        assert_eq!(taille_de_la_video([1, 500]), None);
        assert_eq!(niveau([1280, 720], 30), 31);
        assert_eq!(niveau([1920, 1080], 30), 40);
        assert_eq!(niveau([3840, 2160], 30), 51);
    }
}
