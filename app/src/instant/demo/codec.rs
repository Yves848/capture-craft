//! Seules les images déjà aplaties et approuvées entrent ici. L'aperçu
//! relit les octets qui seront écrits. Aucun sous-processus ni fichier de travail.
use super::super::*;
use ccraft_coeur::instant::demo::Vue;
use rusty_h264::{Decoder, Encoder, EncoderConfig, YuvFrame};
use std::io::Cursor;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum Format {
    #[default]
    Gif,
    Mp4,
}
impl Format {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Gif => "gif",
            Self::Mp4 => "mp4",
        }
    }
}

pub(super) struct Animation {
    pub octets: Vec<u8>,
    pub images: Vec<ImageRvba>,
    pub temps: Vec<u64>,
}

pub(super) struct Codage {
    pub format: Format,
    pub couleurs: u16,
    pub boucles: u16,
    pub qp: u8,
}

impl Codage {
    pub fn encoder(
        &self,
        images: Vec<ImageRvba>,
        plan: &[Vue],
        stop: &AtomicBool,
    ) -> Option<Animation> {
        let [w, h] = taille(images.first()?);
        if w < 2
            || h < 2
            || w > 1920
            || h > 1920 + super::rendu::HAUTEUR_BANDEAU
            || plan.len() != images.len()
            || images.iter().any(|i| taille(i) != [w, h])
        {
            return None;
        }
        let (octets, temps) = match self.format {
            Format::Gif => self.gif(&images, plan, stop)?,
            Format::Mp4 => self.mp4(&images, plan, stop)?,
        };
        drop(images);
        let images = match self.format {
            Format::Gif => relire_gif(&octets, &temps, stop)?,
            Format::Mp4 => relire_mp4(&octets, &temps, stop)?,
        };
        (images.len() == plan.len() && images.iter().all(|i| taille(i) == [w, h])).then_some(
            Animation {
                octets,
                images,
                temps,
            },
        )
    }
    fn gif(
        &self,
        images: &[ImageRvba],
        plan: &[Vue],
        stop: &AtomicBool,
    ) -> Option<(Vec<u8>, Vec<u64>)> {
        let [w, h] = taille(&images[0]).map(|v| v as u16);
        let mut gif = gif::Encoder::new(vec![], w, h, &[]).ok()?;
        if self.boucles != 1 {
            gif.set_repeat(if self.boucles == 0 {
                gif::Repeat::Infinite
            } else {
                gif::Repeat::Finite(self.boucles - 1)
            })
            .ok()?;
        }
        let mut temps = vec![0];
        let mut horloge = 0;
        for (i, v) in images.iter().zip(plan) {
            if stop.load(Ordering::Acquire) {
                return None;
            }
            // Arrondir les bornes, pas les durées, pour éviter la dérive.
            let fin = (v.debut + v.duree + 5) / 10;
            let delai = fin.checked_sub(horloge)?;
            if delai < 2 {
                return None;
            }
            let palette = color_quant::NeuQuant::new(8, self.couleurs as usize, i.octets());
            let indices: Vec<u8> = i
                .octets()
                .as_chunks::<4>()
                .0
                .iter()
                .map(|p| palette.index_of(p) as u8)
                .collect();
            let mut f =
                gif::Frame::from_palette_pixels(w, h, indices, palette.color_map_rgb(), None);
            f.delay = u16::try_from(delai).ok()?;
            gif.write_frame(&f).ok()?;
            horloge = fin;
            temps.push(fin * 10);
        }
        Some((gif.into_inner().ok()?, temps))
    }
    fn mp4(
        &self,
        images: &[ImageRvba],
        plan: &[Vue],
        stop: &AtomicBool,
    ) -> Option<(Vec<u8>, Vec<u64>)> {
        let [w, h] = taille(&images[0]);
        if w % 2 != 0 || h % 2 != 0 {
            return None;
        }
        let mut cfg = EncoderConfig::baseline(w as usize, h as usize);
        cfg.qp = self.qp;
        cfg.gop_size = 30;
        cfg.level_idc = 42;
        let mut encodeur = Encoder::new(cfg).ok()?;
        let config = mp4::Mp4Config {
            major_brand: "isom".parse().ok()?,
            minor_version: 512,
            compatible_brands: vec![
                "isom".parse().ok()?,
                "iso2".parse().ok()?,
                "avc1".parse().ok()?,
                "mp41".parse().ok()?,
            ],
            timescale: 1000,
        };
        let mut writer = mp4::Mp4Writer::write_start(Cursor::new(vec![]), &config).ok()?;
        let mut temps = vec![0];
        for (n, (image, v)) in images.iter().zip(plan).enumerate() {
            if stop.load(Ordering::Acquire) {
                return None;
            }
            let brut = encodeur.try_encode(&vers_yuv(image)).ok()?;
            let mut paquet = Vec::new();
            let mut cle = false;
            let mut sps = None;
            let mut pps = None;
            for bloc in nals(&brut) {
                match bloc.first()? & 31 {
                    7 => sps = Some(bloc.to_vec()),
                    8 => pps = Some(bloc.to_vec()),
                    typ @ (1 | 5) => {
                        cle |= typ == 5;
                        paquet.extend((bloc.len() as u32).to_be_bytes());
                        paquet.extend_from_slice(bloc);
                    }
                    _ => {}
                }
            }
            if paquet.is_empty() {
                return None;
            }
            if n == 0 {
                writer
                    .add_track(&mp4::TrackConfig::from(mp4::AvcConfig {
                        width: w as u16,
                        height: h as u16,
                        seq_param_set: sps?,
                        pic_param_set: pps?,
                    }))
                    .ok()?;
            }
            writer
                .write_sample(
                    1,
                    &mp4::Mp4Sample {
                        start_time: v.debut,
                        duration: v.duree.try_into().ok()?,
                        rendering_offset: 0,
                        is_sync: cle,
                        bytes: paquet.into(),
                    },
                )
                .ok()?;
            temps.push(v.debut + v.duree);
        }
        if !encodeur.flush().is_empty() {
            return None;
        }
        writer.write_end().ok()?;
        Some((writer.into_writer().into_inner(), temps))
    }
}

// Les délimiteurs Annex B à trois ou quatre octets deviennent des tailles AVCC.
fn nals(b: &[u8]) -> Vec<&[u8]> {
    let mut debut = None;
    let mut blocs = vec![];
    for (i, p) in b.windows(3).enumerate() {
        if p != [0, 0, 1] {
            continue;
        }
        if let Some(a) = debut {
            let fin = if b[i - 1] == 0 { i - 1 } else { i };
            if a < fin {
                blocs.push(&b[a..fin])
            }
        }
        debut = Some(i + 3);
    }
    if let Some(a) = debut {
        blocs.push(&b[a..])
    }
    blocs
}
fn relire_gif(octets: &[u8], temps: &[u64], stop: &AtomicBool) -> Option<Vec<ImageRvba>> {
    let mut opt = gif::DecodeOptions::new();
    opt.set_color_output(gif::ColorOutput::RGBA);
    let mut lecteur = opt.read_info(octets).ok()?;
    let mut images = vec![];
    while let Some(f) = lecteur.read_next_frame().ok()? {
        let n = images.len();
        if stop.load(Ordering::Acquire) || temps.get(n + 1)? - temps[n] != u64::from(f.delay) * 10 {
            return None;
        }
        images.push(ImageRvba::new(f.width.into(), f.height.into(), f.buffer.to_vec()).ok()?);
    }
    Some(images)
}
fn relire_mp4(octets: &[u8], temps: &[u64], stop: &AtomicBool) -> Option<Vec<ImageRvba>> {
    let mut lecteur = mp4::Mp4Reader::read_header(Cursor::new(octets), octets.len() as u64).ok()?;
    let piste = lecteur.tracks().get(&1)?;
    if piste.sample_count() as usize + 1 != temps.len() || piste.timescale() != 1000 {
        return None;
    }
    let mut images = vec![];
    let mut decodeur = Decoder::new();
    let mut brut = vec![];
    for h in [
        piste.sequence_parameter_set().ok()?,
        piste.picture_parameter_set().ok()?,
    ] {
        brut.extend([0, 0, 0, 1]);
        brut.extend_from_slice(h)
    }
    for n in 1..temps.len() {
        if stop.load(Ordering::Acquire) {
            return None;
        }
        let e = lecteur.read_sample(1, n as u32).ok()??;
        if e.duration as u64 != temps[n] - temps[n - 1] || e.start_time != temps[n - 1] {
            return None;
        }
        let mut reste = &e.bytes[..];
        while !reste.is_empty() {
            let l = u32::from_be_bytes(reste.get(..4)?.try_into().ok()?) as usize;
            brut.extend([0, 0, 0, 1]);
            brut.extend_from_slice(reste.get(4..4 + l)?);
            reste = &reste[4 + l..];
        }
        let frame = decodeur.decode(&brut).ok()??;
        images.push(depuis_yuv(frame)?);
        brut.clear();
    }
    Some(images)
}

// Matrice BT.601, plage vidéo. La chrominance représente quatre pixels.
fn vers_yuv(image: &ImageRvba) -> YuvFrame {
    let [w, h] = taille(image).map(|n| n as usize);
    let mut yuv = YuvFrame::black(w, h);
    for y in (0..h).step_by(2) {
        for x in (0..w).step_by(2) {
            let mut u = 0;
            let mut v = 0;
            for j in [
                y * w + x,
                y * w + x + 1,
                (y + 1) * w + x,
                (y + 1) * w + x + 1,
            ] {
                let p = &image.octets()[j * 4..];
                let (r, g, b) = (i32::from(p[0]), i32::from(p[1]), i32::from(p[2]));
                yuv.y[j] = (((66 * r + 129 * g + 25 * b + 128) >> 8) + 16) as u8;
                u += -38 * r - 74 * g + 112 * b;
                v += 112 * r - 94 * g - 18 * b;
            }
            let a = (y / 2) * (w / 2) + x / 2;
            yuv.u[a] = (((u + 512) >> 10) + 128) as u8;
            yuv.v[a] = (((v + 512) >> 10) + 128) as u8;
        }
    }
    yuv
}
fn depuis_yuv(f: YuvFrame) -> Option<ImageRvba> {
    let mut p = Vec::with_capacity(f.width * f.height * 4);
    for (n, y) in f.y.iter().enumerate() {
        let j = n / f.width / 2 * (f.width / 2) + (n % f.width) / 2;
        let (y, u, v) = (
            (i32::from(*y) - 16) * 298,
            i32::from(f.u[j]) - 128,
            i32::from(f.v[j]) - 128,
        );
        for c in [y + 409 * v, y - 100 * u - 208 * v, y + 516 * u] {
            p.push(((c + 128) >> 8).clamp(0, 255) as u8)
        }
        p.push(255);
    }
    ImageRvba::new(f.width as u32, f.height as u32, p).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relecture_des_deux_formats_aux_vrais_horaires() {
        let plan = [400, 1200, 900]
            .into_iter()
            .enumerate()
            .scan(0, |t, (i, duree)| {
                let v = Vue {
                    indice: i,
                    source: *t,
                    debut: *t,
                    duree,
                    geste: None,
                };
                *t += duree;
                Some(v)
            })
            .collect::<Vec<_>>();
        for format in [Format::Gif, Format::Mp4] {
            let images = [30, 225, 65]
                .into_iter()
                .map(|n| ImageRvba::new(66, 38, [n, 30, 65, 255].repeat(66 * 38)).unwrap())
                .collect();
            let c = Codage {
                format,
                couleurs: 64,
                boucles: 0,
                qp: 21,
            };
            let a = c.encoder(images, &plan, &AtomicBool::new(false)).unwrap();
            assert_eq!(a.temps, [0, 400, 1600, 2500]);
            assert_eq!(a.images.len(), 3);
            assert!(a.images[1].pixel(10, 10)[0] > 180);
            assert!(a.images[0].pixel(10, 10)[0] < 70);
            assert!(a.octets.len() > 100);
        }
    }
}
