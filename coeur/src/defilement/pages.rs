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
/// Au-delà, une découpe n'est plus un document qu'on relit.
const MORCEAUX_MAX: usize = 4096;
fn limites(total: u32, max: u32, repete: u32) -> Resultat<Vec<u32>> {
    if total == 0 || max == 0 || repete >= max || repete >= total {
        return Err(Incident::Dimensions);
    }
    let mut positions = vec![0];
    let mut fin = 0u32;
    while fin < total {
        if positions.len() > MORCEAUX_MAX {
            return Err(Incident::Morceaux);
        }
        fin = fin
            .saturating_add(if fin == 0 { max } else { max - repete })
            .min(total);
        positions.push(fin);
    }
    Ok(positions)
}
/// Ce qu'on regarde de part et d'autre d'une coupure, en pixels : une lettre ordinaire y
/// change de forme, un trait de tableau non.
const VOISINAGE: u32 = 16;

/// Le rectangle qui s'étend `le_long` d'une coupure, et `en_travers` d'elle.
fn bande(horizontal: bool, le_long: [u32; 2], en_travers: [u32; 2]) -> RectPx {
    let (x, y) = if horizontal {
        (en_travers, le_long)
    } else {
        (le_long, en_travers)
    };
    RectPx {
        x: x[0],
        y: y[0],
        largeur: x[1] - x[0],
        hauteur: y[1] - y[0],
    }
}

/// Les bords du contenu autour d'une coupure, ligne par ligne parallèle à elle, sans ceux
/// des traits droits qui la traversent.
struct Bords {
    l: usize,
    h: usize,
    vus: Vec<bool>,
    portee: usize,
}
impl Bords {
    fn de(image: &ImageRvba, horizontal: bool) -> Self {
        // En largeur, on regarde un peu plus loin : entre deux lettres d'un mot, un ou deux
        // pixels sont vides.
        let (l, h, portee) = if horizontal {
            (image.hauteur(), image.largeur(), 3)
        } else {
            (image.largeur(), image.hauteur(), 1)
        };
        let bord = |x: u32, y: u32| {
            x > 0
                && if horizontal {
                    image.pixel(y, x) != image.pixel(y, x - 1)
                } else {
                    image.pixel(x, y) != image.pixel(x - 1, y)
                }
        };
        let mut vus: Vec<bool> = (0..h)
            .flat_map(|y| (0..l).map(move |x| (x, y)))
            .map(|(x, y)| bord(x, y))
            .collect();
        let (l, h) = (l as usize, h as usize);
        for x in 0..l {
            // Un trait croisé par un autre reste un trait : trois lignes sur quatre suffisent.
            if (0..h).filter(|y| vus[y * l + x]).count() * 4 >= h * 3 {
                (0..h).for_each(|y| vus[y * l + x] = false);
            }
        }
        Self { l, h, vus, portee }
    }
    /// Du contenu passe-t-il d'un côté à l'autre de la coupure ? Il en passe là où chaque
    /// côté montre un bord, au même endroit à deux pixels près.
    fn traverse(&self, coupure: u32) -> bool {
        let coupure = (coupure as usize).min(self.h);
        let bords = |lignes: std::ops::Range<usize>| -> Vec<bool> {
            (0..self.l)
                .map(|x| lignes.clone().any(|y| self.vus[y * self.l + x]))
                .collect()
        };
        let avant = bords(coupure.saturating_sub(self.portee)..coupure);
        let apres = bords(coupure..(coupure + self.portee).min(self.h));
        (0..self.l)
            .filter(|&x| avant[x])
            .any(|x| apres[x.saturating_sub(2)..(x + 3).min(self.l)].contains(&true))
    }
}

impl Decoupe {
    pub fn nouvelle([l, h]: [u32; 2], taille: [u32; 2], gauche: u32, haut: u32) -> Resultat<Self> {
        let x = limites(l, taille[0], gauche)?;
        let y = limites(h, taille[1], haut)?;
        if (x.len() - 1) * (y.len() - 1) > MORCEAUX_MAX {
            return Err(Incident::Morceaux);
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
    /// D'où à où une coupure se déplace : entre ses voisines, et au-delà de la bande répétée.
    pub fn marge(&self, horizontal: bool, indice: usize) -> Option<std::ops::RangeInclusive<u32>> {
        let (v, min) = if horizontal {
            (&self.x, self.gauche)
        } else {
            (&self.y, self.haut)
        };
        let marge = v.get(indice)?.max(&min) + 1..=v.get(indice + 2)?.saturating_sub(1);
        (!marge.is_empty()).then_some(marge)
    }
    pub fn deplacer(&mut self, horizontal: bool, indice: usize, valeur: u32) -> bool {
        let permis = self.marge(horizontal, indice);
        if permis.is_none_or(|m| !m.contains(&valeur)) {
            return false;
        }
        let v = if horizontal { &mut self.x } else { &mut self.y };
        v[indice + 1] = valeur;
        true
    }
    /// Rapproche chaque coupure de l'espace libre le plus proche, à 40 px au plus. `extraire`
    /// rend un morceau du rendu : un assemblage n'a pas à tenir entier en mémoire.
    pub fn ajuster(&mut self, mut extraire: impl FnMut(RectPx) -> Resultat<ImageRvba>) {
        let (largeur, hauteur) = (self.x[self.x.len() - 1], self.y[self.y.len() - 1]);
        for horizontal in [false, true] {
            let (l, h) = if horizontal {
                (hauteur, largeur)
            } else {
                (largeur, hauteur)
            };
            for i in 0..self.coupures(horizontal).len() {
                let actuel = self.coupures(horizontal)[i];
                let debut = actuel.saturating_sub(40).max(1);
                let fin = actuel.saturating_add(40).min(h - 1);
                let Ok(bande) = extraire(bande(horizontal, [0, l], [debut - 1, fin + 1])) else {
                    continue;
                };
                let bords = Bords::de(&bande, horizontal);
                let get = |x: u32, y: u32| {
                    let y = y + 1 - debut;
                    if horizontal {
                        bande.pixel(y, x)
                    } else {
                        bande.pixel(x, y)
                    }
                };
                let score = |y: u32| {
                    let mut cout = u64::from(y.abs_diff(actuel));
                    // Entre deux lettres, la colonne est vide et le mot coupé quand même.
                    if bords.traverse(y + 1 - debut) {
                        cout += 400
                    }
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
                if let Some(y) = (debut..=fin).min_by_key(|y| score(*y)) {
                    self.deplacer(horizontal, i, y);
                }
            }
        }
    }
    /// La page `i` est-elle coupée à travers du contenu, en bas puis à droite ? Seul compte
    /// un bord qu'une autre page continue.
    pub fn tranche(
        &self,
        i: usize,
        mut extraire: impl FnMut(RectPx) -> Resultat<ImageRvba>,
    ) -> Resultat<[bool; 2]> {
        if i >= self.nombre() {
            return Err(Incident::Dimensions);
        }
        let (col, ligne) = (i % (self.x.len() - 1), i / (self.x.len() - 1));
        let mut tranche = [false; 2];
        for (horizontal, v, rang, w, autre, repete) in [
            (false, &self.y, ligne, &self.x, col, self.gauche),
            (true, &self.x, col, &self.y, ligne, self.haut),
        ] {
            if rang + 2 >= v.len() {
                continue;
            }
            let (coupure, total) = (v[rang + 1], v[v.len() - 1]);
            let debut = coupure.saturating_sub(VOISINAGE);
            let fin = coupure.saturating_add(VOISINAGE).min(total);
            // La bande répétée se coupe au même endroit que la page.
            let repete = if autre > 0 { repete } else { 0 };
            for etendue in [[0, repete], [w[autre], w[autre + 1]]] {
                if etendue[0] >= etendue[1] {
                    continue;
                }
                let image = extraire(bande(horizontal, etendue, [debut, fin]))?;
                tranche[usize::from(horizontal)] |=
                    Bords::de(&image, horizontal).traverse(coupure - debut);
            }
        }
        Ok(tranche)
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
            return Err(Incident::Surface);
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
    if !(1..=MORCEAUX_MAX).contains(&nombre) {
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
            return Err(Incident::PdfTropLourd);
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
