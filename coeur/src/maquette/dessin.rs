use super::*;
use crate::{Point, illustration, texte::mettre_en_page};
use tiny_skia::{FillRule, Paint, Transform};
pub(super) type Pixel = [u8; 4];

/// Les positions du projet restent dans le repère du document. La lecture
/// d'un pixel, y compris au bord d'une gomme, passe par la vue protégée.
pub struct Scene {
    d: Document,
    origine: OrigineChargee,
    lecture: ImageRvba,
    interdits: Vec<RectPx>,
    pub(super) composants: std::sync::OnceLock<Vec<super::composants::Composant>>,
}
pub(super) fn pixel(c: Couleur) -> Pixel {
    [c.r, c.v, c.b, 255]
}
fn melanger(a: Pixel, b: Pixel, n: u32, d: u32) -> Pixel {
    std::array::from_fn(|i| {
        ((u64::from(a[i]) * u64::from(d - n) + u64::from(b[i]) * u64::from(n) + u64::from(d) / 2)
            / u64::from(d)) as u8
    })
}
pub(super) fn distance(a: Pixel, b: Pixel) -> u32 {
    (0..3).map(|i| u32::from(a[i].abs_diff(b[i]))).sum()
}
pub fn dimensions_texte(o: &Operation) -> Resultat<(u32, u32)> {
    let t = mettre_en_page(&o.texte, o.graisse).map_err(|_| Refus::Libelle)?;
    let (w, h) = t.dimensions(o.taille as f32);
    Ok((w.ceil() as u32, h.ceil() as u32))
}

fn ecrire(buf: &mut [u8], l: u32, x: u32, y: u32, c: Pixel) {
    let n = 4 * (y as usize * l as usize + x as usize);
    buf[n..n + 4].copy_from_slice(&c)
}
fn libelle(pixels: &mut [u8], l: u32, o: &Operation) -> Resultat<()> {
    let z = o.destination;
    let (w, h) = dimensions_texte(o)?;
    if o.texte.trim().is_empty() || w > z.largeur || h > z.hauteur {
        return Err(Refus::Libelle);
    }
    let x = match o.alignement {
        Alignement::Gauche => 0,
        Alignement::Centre => (z.largeur - w) / 2,
        Alignement::Droite => z.largeur - w,
    };
    let position = Point::new(x as f32, ((z.hauteur - h) / 2) as f32);
    let chemin = mettre_en_page(&o.texte, o.graisse)
        .map_err(|_| Refus::Libelle)?
        .chemin_aligne(position, o.taille as f32, o.alignement)
        .map_err(|_| Refus::Libelle)?
        .ok_or(Refus::Libelle)?;
    let b = chemin.bounds();
    if b.left() < -0.5
        || b.top() < -0.5
        || b.right() > z.largeur as f32 + 0.5
        || b.bottom() > z.hauteur as f32 + 0.5
    {
        return Err(Refus::Libelle);
    }
    let mut toile = tiny_skia::Pixmap::new(z.largeur, z.hauteur).ok_or(Refus::Rendu)?;
    let mut peinture = Paint::default();
    peinture.set_color_rgba8(o.encre.r, o.encre.v, o.encre.b, 255);
    toile.fill_path(
        &chemin,
        &peinture,
        FillRule::Winding,
        Transform::identity(),
        None,
    );
    for (n, c) in toile.data().chunks_exact(4).enumerate() {
        if c[3] == 0 {
            continue;
        }
        let (x, y) = (z.x + n as u32 % z.largeur, z.y + n as u32 / z.largeur);
        let i = 4 * (y as usize * l as usize + x as usize);
        let a = pixels[i..i + 4].try_into().unwrap();
        ecrire(
            pixels,
            l,
            x,
            y,
            melanger(a, pixel(o.encre), u32::from(c[3]), 255),
        );
    }
    Ok(())
}
impl Scene {
    pub fn nouvelle(d: &Document, o: OrigineChargee) -> Resultat<Self> {
        d.valider().map_err(|_| Refus::Fichier)?;
        o.verifier_pour(d).map_err(|_| Refus::Source)?;
        if d.illustration
            .as_ref()
            .is_some_and(|i| i.autonome || !i.validee(d))
        {
            return Err(Refus::Protection);
        }
        let lecture = illustration::analyse(d, &o).map_err(|_| Refus::Rendu)?;
        let mut interdits: Vec<_> = masques(d).collect();
        if let Some(i) = &d.illustration {
            interdits.extend(i.objets.iter().filter(|o| !o.conserve).map(|o| o.cadre));
        }
        Ok(Self {
            d: d.clone(),
            origine: o,
            lecture,
            interdits,
            composants: Default::default(),
        })
    }
    pub fn document(&self) -> &Document {
        &self.d
    }
    pub fn protegee(&self) -> &ImageRvba {
        &self.lecture
    }
    pub fn observee(&self) -> Resultat<ImageRvba> {
        self.origine.aplatir(&self.d).map_err(|_| Refus::Rendu)
    }
    pub fn zone(&self) -> RectPx {
        self.d.zone_gardee()
    }
    pub fn libre(&self, z: RectPx) -> bool {
        z.largeur > 0
            && z.hauteur > 0
            && z.x.checked_add(z.largeur).is_some()
            && z.y.checked_add(z.hauteur).is_some()
            && contient(self.zone(), z)
            && !self.interdits.iter().any(|m| touche(z, *m))
    }
    /// L'opération reste-t-elle hors des zones protégées ?
    pub fn permet(&self, o: &Operation) -> bool {
        self.libre(o.source) && self.libre(o.destination)
    }
    pub(super) fn lire(&self, x: u32, y: u32) -> Option<Pixel> {
        let z = self.zone();
        if !self.libre(RectPx {
            x,
            y,
            largeur: 1,
            hauteur: 1,
        }) {
            return None;
        }
        let p = self.lecture.pixel(x - z.x, y - z.y);
        (p[3] == 255).then_some(p)
    }
    /// Deux côtés opposés permettent de prolonger une bordure ou un
    /// dégradé. On classe les axes selon les ruptures et la distance des
    /// couleurs, et on refuse les textures ambiguës.
    fn bord(&self, z: RectPx, horizontal: bool) -> Option<(u64, Vec<(Pixel, Pixel)>)> {
        let n = if horizontal { z.hauteur } else { z.largeur };
        let mut lignes = Vec::new();
        let mut bruit = 0u64;
        let mut continuite = false;
        let mut ecart = 0u64;
        for i in 0..n {
            let (a, b) = if horizontal {
                (
                    self.lire(z.x.checked_sub(1)?, z.y + i)?,
                    self.lire(z.x + z.largeur, z.y + i)?,
                )
            } else {
                (
                    self.lire(z.x + i, z.y.checked_sub(1)?)?,
                    self.lire(z.x + i, z.y + z.hauteur)?,
                )
            };
            if let Some(&(c, d)) = lignes.last() {
                // Une rupture concordante sur les deux côtés révèle un séparateur.
                continuite |= distance(a, c) > 60
                    && distance(b, d) > 60
                    && (distance(a, b) < 32 || distance(c, d) < 32);
                bruit += u64::from(distance(a, c) > 60) + u64::from(distance(b, d) > 60)
            }
            ecart += u64::from(distance(a, b));
            lignes.push((a, b));
        }
        if bruit > 4 + u64::from(n) / 6 || ecart > u64::from(n) * 380 {
            return None;
        }
        Some((
            ecart / u64::from(n) + bruit * 4 + if continuite { 0 } else { 512 },
            lignes,
        ))
    }
    fn effacer(&self, buf: &mut [u8], z: RectPx, fond: Option<Couleur>) -> Resultat<()> {
        let l = self.d.origine.largeur;
        if let Some(c) = fond {
            for y in z.y..z.y + z.hauteur {
                for x in z.x..z.x + z.largeur {
                    ecrire(buf, l, x, y, pixel(c));
                }
            }
            return Ok(());
        }
        let (horizontal, (_, lignes)) = [true, false]
            .into_iter()
            .filter_map(|h| Some((h, self.bord(z, h)?)))
            .min_by_key(|(_, p)| p.0)
            .ok_or(Refus::Fond)?;
        for (i, (a, b)) in lignes.into_iter().enumerate() {
            let n = if horizontal { z.largeur } else { z.hauteur };
            for j in 0..n {
                let (x, y) = if horizontal {
                    (j, i as u32)
                } else {
                    (i as u32, j)
                };
                ecrire(buf, l, z.x + x, z.y + y, melanger(a, b, j + 1, n + 1));
            }
        }
        Ok(())
    }
    fn coller(&self, buf: &mut [u8], o: &Operation) -> Resultat<()> {
        let (s, z) = (o.source, o.destination);
        let l = self.d.origine.largeur;
        let aspect = o.action == Action::Aspect;
        let repeint = match o.fond.filter(|_| aspect) {
            Some(f) => Some(self.repeindre(s, f)?),
            None => None,
        };
        // La page visible dans les coins d'un bouton arrondi ne prend pas son état.
        let page = if aspect && matches!(o.etat, Etat::Actif | Etat::Desactive) {
            self.coins(s)?
        } else {
            vec![]
        };
        for y in 0..z.hauteur {
            for x in 0..z.largeur {
                let sx = s.x + (u64::from(x) * u64::from(s.largeur) / u64::from(z.largeur)) as u32;
                let sy = s.y + (u64::from(y) * u64::from(s.hauteur) / u64::from(z.hauteur)) as u32;
                let mut couleur = self.lire(sx, sy).ok_or(Refus::Protection)?;
                if aspect {
                    let ici = ((sy - s.y) * s.largeur + sx - s.x) as usize;
                    let bord = x.min(z.largeur - 1 - x).min(y.min(z.hauteur - 1 - y)) < 2;
                    let c = pixel(o.encre);
                    if let Some(repeint) = &repeint {
                        couleur = repeint[ici]
                    }
                    couleur = match o.etat {
                        _ if page.get(ici) == Some(&true) => couleur,
                        Etat::Desactive => melanger(couleur, [245, 245, 245, 255], 2, 3),
                        Etat::Selectionne if bord => c,
                        Etat::Actif => melanger(couleur, c, 1, 5),
                        _ => couleur,
                    };
                    let k = z.hauteur.min(z.largeur) / 2;
                    let (u, v) = (x as i64 - i64::from(k), y as i64 - i64::from(z.hauteur / 2));
                    let taille = i64::from(k) * 2 / 3;
                    if u.abs() <= taille
                        && v.abs() <= taille
                        && match o.icone {
                            Icone::Plus => u.abs() <= 1 || v.abs() <= 1,
                            Icone::Moins => v.abs() <= 1,
                            Icone::Coche => (v - (taille / 2 - (u + taille / 4).abs())).abs() <= 1,
                            Icone::Aucune => false,
                        }
                    {
                        couleur = c
                    }
                }
                ecrire(buf, l, z.x + x, z.y + y, couleur)
            }
        }
        Ok(())
    }
    /// Une retouche peut-elle se rendre, vu les `cibles` de celles d'avant ?
    fn verifier(&self, op: &Operation, cibles: &[RectPx], budget: &mut u64) -> Resultat<()> {
        if !op.valide() {
            return Err(Refus::Libelle);
        }
        if !self.permet(op) {
            return Err(Refus::Protection);
        }
        let aire = |z: RectPx| u64::from(z.largeur) * u64::from(z.hauteur);
        *budget = budget
            .checked_sub(op.zones().map(aire).sum())
            .ok_or(Refus::Selection)?;
        if !op.superposer && op.zones().any(|z| cibles.iter().any(|&a| touche(a, z))) {
            return Err(Refus::Collision);
        }
        Ok(())
    }
    fn appliquer(&self, buf: &mut [u8], op: &Operation) -> Resultat<()> {
        if !matches!(op.action, Action::Dupliquer | Action::Aspect) {
            self.effacer(buf, op.source, op.fond)?
        }
        match op.action {
            Action::Effacer => Ok(()),
            Action::Libelle => {
                if op.destination != op.source {
                    self.effacer(buf, op.destination, op.fond)?
                }
                libelle(buf, self.d.origine.largeur, op)
            }
            _ => self.coller(buf, op),
        }
    }
    fn budget(&self) -> u64 {
        let image = self.origine.image();
        u64::from(image.largeur()) * u64::from(image.hauteur()) * 16
    }
    /// Les pixels retouchés, sous les annotations et les masques du document.
    fn finir(&self, buf: Vec<u8>, sans_cadre: bool) -> Resultat<ImageRvba> {
        let image = self.origine.image();
        let base = ImageRvba::new(image.largeur(), image.hauteur(), buf)
            .map_err(|_| Refus::Rendu)?
            .avec_densite(image.densite());
        let mut d = self.d.clone();
        if sans_cadre {
            d.cadre = None
        }
        crate::rendu::rendre(&d, &base).map_err(|_| Refus::Rendu)
    }
    /// Le rendu qui se valide et qui sort : une seule retouche refusée le refuse en entier.
    pub fn rendre(&self, e: &EtatPrive, sans_cadre: bool) -> Resultat<ImageRvba> {
        let mut buf = self.origine.image().octets().to_vec();
        let (mut cibles, mut budget) = (vec![], self.budget());
        for op in e.operations.iter().filter(|o| o.active) {
            self.verifier(op, &cibles, &mut budget)?;
            cibles.extend(op.zones());
            self.appliquer(&mut buf, op)?;
        }
        self.finir(buf, sans_cadre)
    }
    /// La vue de travail, sans cadre : les retouches valables, et pour chaque autre son rang et
    /// ce qui la retient. Une retouche qui en chevauche une autre se montre quand même, pour
    /// qu'on voie où. Rien d'ici ne se valide ni ne sort : c'est l'affaire de
    /// [`Scene::rendre`].
    pub fn apercu(&self, e: &EtatPrive) -> Resultat<(ImageRvba, Vec<(usize, Refus)>)> {
        let mut buf = self.origine.image().octets().to_vec();
        let (mut cibles, mut budget) = (vec![], self.budget());
        let mut refus = vec![];
        for (i, op) in e.operations.iter().enumerate().filter(|(_, o)| o.active) {
            match self.verifier(op, &cibles, &mut budget) {
                Ok(()) => {
                    // Un élément recouvert est accepté avec la variante.
                    if e.accord.is_none() && !op.superposer && self.recouvre(e, i).is_some() {
                        refus.push((i, Refus::Recouvrement))
                    }
                }
                Err(Refus::Collision) => refus.push((i, Refus::Collision)),
                Err(r) => {
                    refus.push((i, r));
                    continue;
                }
            }
            let avant = [op.source, op.destination].map(|z| (z, self.morceau(&buf, z)));
            match self.appliquer(&mut buf, op) {
                Ok(()) => cibles.extend(op.zones()),
                // Arrêtée en route, elle a pu effacer sans rien poser.
                Err(r) => {
                    for (z, octets) in avant {
                        self.remettre(&mut buf, z, &octets)
                    }
                    refus.retain(|(j, _)| *j != i);
                    refus.push((i, r));
                }
            }
        }
        Ok((self.finir(buf, true)?, refus))
    }
    fn rangees(&self, z: RectPx) -> impl Iterator<Item = std::ops::Range<usize>> {
        let l = self.d.origine.largeur as usize;
        (z.y..z.y + z.hauteur).map(move |y| {
            let debut = 4 * (y as usize * l + z.x as usize);
            debut..debut + 4 * z.largeur as usize
        })
    }
    fn morceau(&self, buf: &[u8], z: RectPx) -> Vec<u8> {
        self.rangees(z).flat_map(|r| buf[r].to_vec()).collect()
    }
    fn remettre(&self, buf: &mut [u8], z: RectPx, octets: &[u8]) {
        for (r, o) in self
            .rangees(z)
            .zip(octets.chunks_exact(4 * z.largeur as usize))
        {
            buf[r].copy_from_slice(o)
        }
    }
}
