//! Les images d'un enregistrement : ce que rend une source, réduit et converti pour l'encodeur.

use rusty_h264::YuvFrame;

/// L'ordre des couleurs dans les octets que rend le système.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ordre {
    /// Rouge, vert, bleu.
    Rvb,
    /// Bleu, vert, rouge : ScreenCaptureKit, Windows Graphics Capture et Wayland.
    Bvr,
}

/// Une image de l'écran, opaque, quatre octets par pixel, sans bourrage en fin de ligne.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trame {
    pub taille: [u32; 2],
    pub ordre: Ordre,
    pub octets: Vec<u8>,
}

impl Trame {
    /// `None` si les octets ne font pas la taille annoncée : une image tronquée ne passe pas
    /// pour une image.
    pub fn nouvelle(taille: [u32; 2], ordre: Ordre, octets: Vec<u8>) -> Option<Trame> {
        let attendu = taille[0] as usize * taille[1] as usize * 4;
        (attendu > 0 && octets.len() == attendu).then_some(Trame {
            taille,
            ordre,
            octets,
        })
    }

    /// Le rectangle `[x, y, largeur, hauteur]` d'une image de `lignes` octets par ligne.
    // Sous Linux, le compositeur ne copie que la région.
    #[cfg_attr(all(target_os = "linux", not(test)), allow(dead_code))]
    pub fn decoupee(
        octets: &[u8],
        lignes: usize,
        ordre: Ordre,
        [x, y, l, h]: [u32; 4],
    ) -> Option<Trame> {
        let mut coupe = Vec::with_capacity(l as usize * h as usize * 4);
        let (debut, large) = (x as usize * 4, l as usize * 4);
        if debut + large > lignes {
            return None;
        }
        for rang in y as usize..(y + h) as usize {
            coupe.extend_from_slice(octets.get(rang * lignes + debut..)?.get(..large)?);
        }
        Trame::nouvelle([l, h], ordre, coupe)
    }

    /// Les mêmes pixels, en rouge, vert, bleu et opaques.
    pub fn en_rvba(mut self) -> Trame {
        for p in self.octets.as_chunks_mut::<4>().0 {
            if self.ordre == Ordre::Bvr {
                p.swap(0, 2);
            }
            p[3] = 255;
        }
        self.ordre = Ordre::Rvb;
        self
    }

    /// Réduite à `taille` : chaque pixel est la moyenne exacte de la surface qu'il couvre, à
    /// la fraction de pixel près — un rapport qui ne tombe pas juste ne hache pas le texte.
    pub fn reduite(&self, taille: [u32; 2]) -> Trame {
        if taille == self.taille || taille[0] > self.taille[0] || taille[1] > self.taille[1] {
            return self.clone();
        }
        let [l, h] = self.taille.map(|c| c as usize);
        let [lc, hc] = taille.map(|c| c as usize);
        let colonnes = poids(l, lc);
        let rangs = poids(h, hc);
        let mut octets = Vec::with_capacity(lc * hc * 4);
        // Une ligne réduite en largeur, sur seize bits, pour chaque ligne lue : on la pèse dans
        // les lignes qu'elle touche. Deux lignes de sortie au plus se partagent une ligne lue.
        let mut ligne = vec![0u32; lc * 3];
        let mut faite = usize::MAX;
        for (debut, parts) in &rangs {
            let mut somme = vec![0u64; lc * 3];
            for (i, &part) in parts.iter().enumerate() {
                let y = debut + i;
                if faite != y {
                    let source = &self.octets[y * l * 4..(y + 1) * l * 4];
                    for (x, (debut, parts)) in colonnes.iter().enumerate() {
                        let mut s = [0u32; 3];
                        for (p, &part) in source[debut * 4..]
                            .as_chunks::<4>()
                            .0
                            .iter()
                            .zip(parts.iter())
                        {
                            for c in 0..3 {
                                s[c] += u32::from(p[c]) * part;
                            }
                        }
                        ligne[x * 3..x * 3 + 3].copy_from_slice(&s);
                    }
                    faite = y;
                }
                for (s, &v) in somme.iter_mut().zip(&ligne) {
                    *s += u64::from(v) * u64::from(part);
                }
            }
            for p in somme.as_chunks::<3>().0 {
                let valeur = |v: u64| ((v + (1 << 31)) >> 32).min(255) as u8;
                octets.extend([valeur(p[0]), valeur(p[1]), valeur(p[2]), 255]);
            }
        }
        Trame {
            taille,
            ordre: self.ordre,
            octets,
        }
    }

    /// Pour H.264 : BT.709, plage vidéo, une couleur pour quatre pixels. Une largeur ou une
    /// hauteur impaire perd sa dernière colonne ou sa dernière ligne.
    pub fn en_yuv(&self) -> Option<YuvFrame> {
        let ligne = self.taille[0] as usize * 4;
        let [l, h] = taille_paire(self.taille)?.map(|c| c as usize);
        let mut yuv = YuvFrame::black(l, h);
        let (r, b) = match self.ordre {
            Ordre::Rvb => (0, 2),
            Ordre::Bvr => (2, 0),
        };
        for y in 0..h / 2 {
            let haut = &self.octets[2 * y * ligne..][..l * 4];
            let bas = &self.octets[(2 * y + 1) * ligne..][..l * 4];
            let (y_haut, y_bas) = yuv.y[2 * y * l..][..2 * l].split_at_mut(l);
            for (source, luma) in [(haut, y_haut), (bas, y_bas)] {
                for (p, v) in source.as_chunks::<4>().0.iter().zip(luma) {
                    let (r, g, b) = (u32::from(p[r]), u32::from(p[1]), u32::from(p[b]));
                    *v = ((11966 * r + 40254 * g + 4064 * b + (16 << 16) + 32768) >> 16) as u8;
                }
            }
            let quatre = haut
                .as_chunks::<8>()
                .0
                .iter()
                .zip(bas.as_chunks::<8>().0.iter());
            let u = &mut yuv.u[y * l / 2..][..l / 2];
            let v = &mut yuv.v[y * l / 2..][..l / 2];
            for (((a, c), u), v) in quatre.zip(u).zip(v) {
                let somme = |i: usize| {
                    i32::from(a[i]) + i32::from(a[i + 4]) + i32::from(c[i]) + i32::from(c[i + 4])
                };
                let (r, g, b) = (somme(r), somme(1), somme(b));
                let place = |v: i32| ((v + (128 << 18) + (1 << 17)) >> 18).clamp(0, 255) as u8;
                *u = place(-6596 * r - 22189 * g + 28785 * b);
                *v = place(28785 * r - 26145 * g - 2640 * b);
            }
        }
        Some(yuv)
    }
}

/// Une image H.264 en couleurs d'écran : l'inverse de [`Trame::en_yuv`].
pub fn en_rvba(yuv: &YuvFrame) -> Vec<u8> {
    let (l, h) = (yuv.width, yuv.height);
    let mut octets = Vec::with_capacity(l * h * 4);
    for y in 0..h {
        for x in 0..l {
            let couleur = y / 2 * l.div_ceil(2) + x / 2;
            let luma = 1.164_384 * (f32::from(yuv.y[y * l + x]) - 16.0);
            let u = f32::from(yuv.u[couleur]) - 128.0;
            let v = f32::from(yuv.v[couleur]) - 128.0;
            let rvb = [
                luma + 1.792_741 * v,
                luma - 0.213_249 * u - 0.532_909 * v,
                luma + 2.112_402 * u,
            ];
            octets.extend(rvb.map(|c| c.round().clamp(0.0, 255.0) as u8));
            octets.push(255);
        }
    }
    octets
}

/// La taille d'une vidéo de cette région : paire, ce qu'exige une couleur pour quatre pixels.
pub fn taille_paire([l, h]: [u32; 2]) -> Option<[u32; 2]> {
    (l >= 2 && h >= 2).then_some([l & !1, h & !1])
}

/// Pour chaque pixel réduit : le premier pixel lu, et le poids de chacun de ceux qu'il couvre.
/// Les poids font `1 << 16`.
fn poids(de: usize, a: usize) -> Vec<(usize, Vec<u32>)> {
    (0..a)
        .map(|i| {
            // En fractions de `1 / a` de pixel lu : tout reste entier.
            let (debut, fin) = (i * de, (i + 1) * de);
            let premier = debut / a;
            let dernier = fin.div_ceil(a);
            let mut parts: Vec<u32> = (premier..dernier)
                .map(|p| {
                    let couvert = fin.min((p + 1) * a) - debut.max(p * a);
                    ((couvert as u64 * 65536 + de as u64 / 2) / de as u64) as u32
                })
                .collect();
            // Le reste des arrondis va au plus lourd : un aplat garde sa couleur exacte.
            let somme: i64 = parts.iter().map(|&p| i64::from(p)).sum();
            if let Some(max) = parts.iter_mut().max() {
                *max = (i64::from(*max) + 65536 - somme) as u32;
            }
            (premier, parts)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unie(taille: [u32; 2], pixel: [u8; 4]) -> Trame {
        let octets = pixel.repeat((taille[0] * taille[1]) as usize);
        Trame::nouvelle(taille, Ordre::Rvb, octets).unwrap()
    }

    #[test]
    fn une_trame_tronquee_est_refusee() {
        assert!(Trame::nouvelle([2, 2], Ordre::Rvb, vec![0; 15]).is_none());
        assert!(Trame::nouvelle([0, 2], Ordre::Rvb, vec![]).is_none());
        assert!(Trame::decoupee(&[0; 32], 16, Ordre::Rvb, [0, 1, 4, 2]).is_none());
        assert!(Trame::decoupee(&[0; 32], 16, Ordre::Rvb, [1, 0, 4, 1]).is_none());
    }

    #[test]
    fn la_decoupe_saute_le_bourrage_des_lignes() {
        // Deux pixels par ligne, puis quatre octets de bourrage.
        let octets: Vec<u8> = (0..24).collect();
        let t = Trame::decoupee(&octets, 12, Ordre::Bvr, [1, 0, 1, 2]).unwrap();
        assert_eq!(t.octets, [4, 5, 6, 7, 16, 17, 18, 19]);
        assert_eq!(t.en_rvba().octets, [6, 5, 4, 255, 18, 17, 16, 255]);
    }

    #[test]
    fn la_reduction_garde_un_aplat_et_pese_les_fractions_de_pixel() {
        let grise = unie([7, 5], [200, 100, 3, 255]);
        assert_eq!(grise.reduite([3, 2]), unie([3, 2], [200, 100, 3, 255]));
        // Trois pixels en deux : chacun prend un pixel entier et la moitié du milieu.
        let t = Trame::nouvelle(
            [3, 1],
            Ordre::Rvb,
            vec![0, 0, 0, 255, 90, 90, 90, 255, 240, 240, 240, 255],
        )
        .unwrap();
        assert_eq!(
            t.reduite([2, 1]).octets,
            [30, 30, 30, 255, 190, 190, 190, 255]
        );
        // Jamais agrandie.
        assert_eq!(t.reduite([6, 1]), t);
    }

    #[test]
    fn les_couleurs_de_la_video_sont_celles_de_bt709() {
        for (pixel, attendu) in [
            ([0, 0, 0, 255], [16, 128, 128]),
            ([255, 255, 255, 255], [235, 128, 128]),
            ([255, 0, 0, 255], [63, 102, 240]),
            ([0, 255, 0, 255], [173, 42, 26]),
            ([0, 0, 255, 255], [32, 240, 118]),
        ] {
            let t = unie([4, 2], pixel);
            let yuv = t.en_yuv().unwrap();
            assert_eq!([yuv.y[0], yuv.u[0], yuv.v[0]], attendu, "{pixel:?}");
            let mut bvr = t.clone();
            for p in bvr.octets.as_chunks_mut::<4>().0 {
                p.swap(0, 2);
            }
            bvr.ordre = Ordre::Bvr;
            assert_eq!(bvr.en_yuv().unwrap().u, yuv.u);
        }
    }

    #[test]
    fn une_region_impaire_perd_son_bord_et_rien_d_autre() {
        assert_eq!(taille_paire([5, 3]), Some([4, 2]));
        assert_eq!(taille_paire([1, 9]), None);
        let mut t = unie([5, 3], [255, 255, 255, 255]);
        for rang in 0..3 {
            t.octets[rang * 20 + 16..rang * 20 + 20].fill(0);
        }
        let yuv = t.en_yuv().unwrap();
        assert_eq!((yuv.width, yuv.height), (4, 2));
        assert!(yuv.y.iter().all(|&y| y == 235));
    }
}
