//! Une page contient uniquement ses pixels déjà aplatis. Un en-tête répété
//! vient du même rendu protégé. Les coupures sont communes à deux voisins.
use super::*;
use std::io::Write;
#[derive(Clone, Debug)]
pub struct Decoupe {
    x: Vec<u32>,
    y: Vec<u32>,
    gauche: u32,
    haut: u32,
}
fn limites(total: u32, max: u32, repete: u32) -> Resultat<Vec<u32>> {
    if total == 0 || max == 0 || repete >= max || repete >= total {
        return Err(Incident::Dimensions);
    }
    let mut positions = vec![0];
    let mut fin = 0u32;
    while fin < total {
        if positions.len() > 4096 {
            return Err(Incident::Budget);
        }
        fin = fin
            .saturating_add(if fin == 0 { max } else { max - repete })
            .min(total);
        positions.push(fin);
    }
    Ok(positions)
}
impl Decoupe {
    pub fn nouvelle([l, h]: [u32; 2], taille: [u32; 2], gauche: u32, haut: u32) -> Resultat<Self> {
        let x = limites(l, taille[0], gauche)?;
        let y = limites(h, taille[1], haut)?;
        if (x.len() - 1) * (y.len() - 1) > 4096 {
            return Err(Incident::Budget);
        }
        Ok(Self { x, y, gauche, haut })
    }
    pub fn rang(&self, x: u32, y: u32) -> usize {
        let col = self
            .x
            .partition_point(|a| *a <= x)
            .saturating_sub(1)
            .min(self.x.len() - 2);
        let ligne = self
            .y
            .partition_point(|a| *a <= y)
            .saturating_sub(1)
            .min(self.y.len() - 2);
        ligne * (self.x.len() - 1) + col
    }
    pub fn nombre(&self) -> usize {
        (self.x.len() - 1) * (self.y.len() - 1)
    }
    pub fn coupures(&self, horizontal: bool) -> &[u32] {
        let v = if horizontal { &self.x } else { &self.y };
        &v[1..v.len() - 1]
    }
    pub fn deplacer(&mut self, horizontal: bool, indice: usize, valeur: u32) -> bool {
        let (v, min) = if horizontal {
            (&mut self.x, self.gauche)
        } else {
            (&mut self.y, self.haut)
        };
        if indice >= v.len() - 2 || valeur <= v[indice].max(min) || valeur >= v[indice + 2] {
            return false;
        }
        v[indice + 1] = valeur;
        true
    }
    pub fn ajuster(&mut self, image: &ImageRvba) {
        if self.x.last() != Some(&image.largeur()) || self.y.last() != Some(&image.hauteur()) {
            return;
        }
        for horizontal in [false, true] {
            let l = if horizontal {
                image.hauteur()
            } else {
                image.largeur()
            };
            let h = if horizontal {
                image.largeur()
            } else {
                image.hauteur()
            };
            let get = |x, y| {
                if horizontal {
                    image.pixel(y, x)
                } else {
                    image.pixel(x, y)
                }
            };
            for i in 0..self.coupures(horizontal).len() {
                let actuel = self.coupures(horizontal)[i];
                let score = |y: u32| {
                    let mut cout = u64::from(y.abs_diff(actuel));
                    for x in (0..l).step_by((l / 256).max(1) as usize) {
                        if get(x, y - 1) != get(x, y) {
                            cout += 12
                        }
                        if get(x, y) != get(0, y) {
                            cout += 2
                        }
                    }
                    cout
                };
                if let Some(y) = (actuel.saturating_sub(40).max(1)
                    ..=actuel.saturating_add(40).min(h - 1))
                    .min_by_key(|y| score(*y))
                {
                    self.deplacer(horizontal, i, y);
                }
            }
        }
    }
    pub fn page(
        &self,
        i: usize,
        mut extraire: impl FnMut(RectPx) -> Resultat<ImageRvba>,
    ) -> Resultat<ImageRvba> {
        if i >= self.nombre() {
            return Err(Incident::Dimensions);
        }
        let col = i % (self.x.len() - 1);
        let ligne = i / (self.x.len() - 1);
        let (x, y) = (self.x[col], self.y[ligne]);
        let (g, h) = (
            if col > 0 { self.gauche } else { 0 },
            if ligne > 0 { self.haut } else { 0 },
        );
        let (w, t) = (self.x[col + 1] - x, self.y[ligne + 1] - y);
        let (l, b) = (g + w, h + t);
        if u64::from(l) * u64::from(b) > LIMITE_IMAGE {
            return Err(Incident::Budget);
        }
        let mut pixels = vec![0; l as usize * b as usize * 4];
        let mut densite = None;
        for (u, a, dx) in [(0, g, 0), (x, w, g)] {
            for (v, k, dy) in [(0, h, 0), (y, t, h)] {
                if a == 0 || k == 0 {
                    continue;
                }
                let image = extraire(RectPx {
                    x: u,
                    y: v,
                    largeur: a,
                    hauteur: k,
                })?;
                if image.largeur() != a || image.hauteur() != k {
                    return Err(Incident::Dimensions);
                }
                densite = image.densite();
                for (j, ligne) in image.octets().chunks_exact(a as usize * 4).enumerate() {
                    let n = ((dy as usize + j) * l as usize + dx as usize) * 4;
                    pixels[n..n + ligne.len()].copy_from_slice(ligne)
                }
            }
        }
        ImageRvba::new(l, b, pixels)
            .map(|p| p.avec_densite(densite))
            .map_err(|_| Incident::Dimensions)
    }
}
/// PDF 1.4, une seule image RVB opaque par page. Pas de police, texte OCR,
/// lien ou pièce jointe. Les octets de chaque flux ont une longueur exacte.
pub fn pdf(nombre: usize, mut page: impl FnMut(usize) -> Resultat<ImageRvba>) -> Resultat<Vec<u8>> {
    if !(1..=4096).contains(&nombre) {
        return Err(Incident::Dimensions);
    }
    let mut octets = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = vec![];
    let objet = |v: &mut Vec<u8>, o: &mut Vec<usize>| {
        o.push(v.len());
        writeln!(v, "{} 0 obj", o.len()).unwrap();
    };
    objet(&mut octets, &mut offsets);
    octets.extend(b"<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
    objet(&mut octets, &mut offsets);
    write!(octets, "<< /Type /Pages /Count {nombre} /Kids [").unwrap();
    for i in 0..nombre {
        write!(octets, "{} 0 R ", 3 + 3 * i).unwrap()
    }
    octets.extend(b"] >>\nendobj\n");
    for i in 0..nombre {
        let image = page(i)?;
        let (l, h) = (image.largeur(), image.hauteur());
        let taille = l as usize * h as usize * 3;
        if octets.len().saturating_add(taille) > 160 * 1024 * 1024 {
            return Err(Incident::Budget);
        }
        let k = (14_400. / f64::from(l.max(h))).min(72. / image.densite().map_or(96., |d| d.ppp()));
        let (w, b) = (k * l as f64, k * h as f64);
        objet(&mut octets, &mut offsets);
        writeln!(octets,"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w:.5} {b:.5}] /Resources << /XObject << /I {} 0 R >> >> /Contents {} 0 R >>\nendobj",4+3*i,5+3*i).unwrap();
        objet(&mut octets, &mut offsets);
        writeln!(octets,"<< /Type /XObject /Subtype /Image /Width {l} /Height {h} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Length {taille} >>\nstream").unwrap();
        for p in image.octets().chunks_exact(4) {
            for c in &p[..3] {
                octets.push(
                    ((u32::from(*c) * u32::from(p[3]) + 255 * (255 - u32::from(p[3])) + 127) / 255)
                        as u8,
                )
            }
        }
        octets.extend(b"\nendstream\nendobj\n");
        objet(&mut octets, &mut offsets);
        let flux = format!("q\n{w:.5} 0 0 {b:.5} 0 0 cm\n/I Do\nQ\n");
        writeln!(
            octets,
            "<< /Length {} >>\nstream\n{flux}endstream\nendobj",
            flux.len()
        )
        .unwrap();
    }
    let table = octets.len();
    let compte = offsets.len() + 1;
    writeln!(octets, "xref\n0 {compte}\n0000000000 65535 f ").unwrap();
    for n in offsets {
        writeln!(octets, "{n:010} 00000 n ").unwrap()
    }
    writeln!(
        octets,
        "trailer\n<< /Size {compte} /Root 1 0 R >>\nstartxref\n{table}\n%%EOF"
    )
    .unwrap();
    Ok(octets)
}
