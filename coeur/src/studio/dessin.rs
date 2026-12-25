use super::*;
use crate::{Graisse, Point, cadre::rectangle_arrondi, texte::mettre_en_page};
use tiny_skia::{FillRule, FilterQuality, Mask, Paint, Path, Pixmap, PixmapPaint, Rect, Transform};
fn peinture(c: Couleur) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(c.r, c.v, c.b, c.a);
    p
}
fn arrondi(z: RectPx, rayon: u32) -> Option<Path> {
    let r = Rect::from_xywh(z.x as f32, z.y as f32, z.largeur as f32, z.hauteur as f32)?;
    if rayon == 0 {
        return Some(tiny_skia::PathBuilder::from_rect(r));
    }
    rectangle_arrondi(r, rayon.min(z.largeur.min(z.hauteur) / 2) as f32)
}
fn aplat(t: &mut Pixmap, z: RectPx, r: u32, c: Couleur) {
    if let Some(p) = arrondi(z, r) {
        t.fill_path(
            &p,
            &peinture(c),
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
}
fn reduire(z: RectPx, x: u32, y: u32) -> Result<RectPx, Incident> {
    if z.largeur <= 2 * x || z.hauteur <= 2 * y {
        return Err(Incident::Illisible);
    }
    Ok(RectPx {
        x: z.x + x,
        y: z.y + y,
        largeur: z.largeur - 2 * x,
        hauteur: z.hauteur - 2 * y,
    })
}
fn boite(z: RectPx, l: u32, h: u32) -> RectPx {
    let k = (z.largeur as f64 / l as f64).min(z.hauteur as f64 / h as f64);
    let largeur = ((l as f64 * k).round() as u32).clamp(1, z.largeur);
    let hauteur = ((h as f64 * k).round() as u32).clamp(1, z.hauteur);
    RectPx {
        x: z.x + (z.largeur - largeur) / 2,
        y: z.y + (z.hauteur - hauteur) / 2,
        largeur,
        hauteur,
    }
}
/// Une image posée dans un visuel : où tombe chacun de ses pixels.
#[derive(Clone, Copy, Debug)]
pub struct Projection {
    /// Le coin de l'image, en pixels du visuel. Une image recadrée peut en sortir.
    origine: [f32; 2],
    /// Les pixels du visuel par pixel de la source.
    echelle: f32,
}
impl Projection {
    fn nouvelle(cible: RectPx, z: RectPx, remplir: bool) -> Self {
        let (a, b) = (
            z.largeur as f32 / cible.largeur as f32,
            z.hauteur as f32 / cible.hauteur as f32,
        );
        let echelle = if remplir { a.max(b) } else { a.min(b) };
        Self {
            origine: [
                z.x as f32 + (z.largeur as f32 - echelle * cible.largeur as f32) * 0.5,
                z.y as f32 + (z.hauteur as f32 - echelle * cible.hauteur as f32) * 0.5,
            ],
            echelle,
        }
    }
    /// Un point de la source, dans le visuel, et l'inverse.
    pub fn vers_le_visuel(&self, p: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|i| self.origine[i] + p[i] * self.echelle)
    }
    pub fn vers_la_source(&self, p: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|i| (p[i] - self.origine[i]) / self.echelle)
    }
}
fn image(
    t: &mut Pixmap,
    s: &Source,
    cible: RectPx,
    z: RectPx,
    remplir: bool,
    rayon: u32,
) -> Result<(), Incident> {
    if !contient(s.zone(), cible) || cible.largeur == 0 || cible.hauteur == 0 {
        return Err(Incident::Cible);
    }
    let normal = crate::rendu::vers_toile(&s.image).map_err(|_| Incident::Source)?;
    let extrait = if cible == s.zone() {
        normal
    } else {
        normal
            .clone_rect(
                tiny_skia::IntRect::from_xywh(
                    cible.x as i32,
                    cible.y as i32,
                    cible.largeur,
                    cible.hauteur,
                )
                .ok_or(Incident::Cible)?,
            )
            .ok_or(Incident::Cible)?
    };
    let p = Projection::nouvelle(cible, z, remplir);
    let (k, [x, y]) = (p.echelle, p.origine);
    let mut masque = Mask::new(t.width(), t.height()).ok_or(Incident::Format)?;
    masque.fill_path(
        &arrondi(z, rayon).ok_or(Incident::Format)?,
        FillRule::Winding,
        true,
        Transform::identity(),
    );
    let p = PixmapPaint {
        quality: FilterQuality::Bilinear,
        ..Default::default()
    };
    t.draw_pixmap(
        0,
        0,
        extrait.as_ref(),
        &p,
        Transform::from_row(k, 0., 0., k, x, y),
        Some(&masque),
    );
    Ok(())
}
fn fond(
    t: &mut Pixmap,
    c: &Charte,
    images: &Images,
    s: &Composition,
    utilises: &mut Vec<String>,
) -> Result<(), Incident> {
    let z = RectPx {
        x: 0,
        y: 0,
        largeur: t.width(),
        hauteur: t.height(),
    };
    let [a, b, ..] = c.couleurs;
    match c.fond {
        Fond::Transparent => {}
        Fond::Uni => aplat(t, z, 0, a),
        Fond::Image(id) => {
            let papier = s.assurer(id, images)?;
            if !s
                .ressources
                .iter()
                .any(|r| r.id == id && r.usage == Usage::Papier)
            {
                return Err(Incident::Ressource);
            }
            utilises.push(papier.empreinte.clone());
            image(t, &papier, papier.zone(), z, true, 0)?
        }
        Fond::Degrade | Fond::Texture => {
            let n = z.largeur + z.hauteur - 2;
            for (i, p) in t.pixels_mut().iter_mut().enumerate() {
                let x = i as u32 % z.largeur;
                let y = i as u32 / z.largeur;
                let u = x + y;
                let grain = if c.fond == Fond::Texture {
                    let q = (i as u32).wrapping_mul(2654435761);
                    ((q ^ (q >> 13)) % 17) as i32 - 8
                } else {
                    0
                };
                let m = |a: u8, b: u8, g: i32| {
                    (((u32::from(a) * (n - u) + u32::from(b) * u + n / 2) / n) as i32 + g)
                        .clamp(0, 255) as u8
                };
                *p = tiny_skia::ColorU8::from_rgba(
                    m(a.r, b.r, grain),
                    m(a.v, b.v, grain),
                    m(a.b, b.b, grain),
                    m(a.a, b.a, 0),
                )
                .premultiply();
            }
        }
    }
    Ok(())
}
fn texte(
    t: &mut Pixmap,
    z: RectPx,
    s: &str,
    corps: u32,
    c: Couleur,
    gras: bool,
) -> Result<(), Incident> {
    if s.trim().is_empty() {
        return Err(Incident::Traduction);
    }
    let mise = mettre_en_page(
        s,
        if gras {
            Graisse::Grasse
        } else {
            Graisse::Normale
        },
    )
    .map_err(|_| Incident::Police)?;
    let (l, h) = mise.dimensions(corps as f32);
    if l > z.largeur as f32 || h > z.hauteur as f32 {
        return Err(Incident::Debordement);
    }
    let position = Point::new(z.x as f32, z.y as f32 + (z.hauteur as f32 - h) * 0.5);
    let p = mise
        .chemin(position, corps as f32)
        .map_err(|_| Incident::Police)?
        .ok_or(Incident::Traduction)?;
    let b = p.bounds();
    if b.left() + 1. < z.x as f32
        || b.top() + 1. < z.y as f32
        || b.right() > (z.x + z.largeur) as f32 + 1.
        || b.bottom() > (z.y + z.hauteur) as f32 + 1.
    {
        return Err(Incident::Debordement);
    }
    t.fill_path(
        &p,
        &peinture(c),
        FillRule::Winding,
        Transform::identity(),
        None,
    );
    Ok(())
}
fn decor(
    t: &mut Pixmap,
    b: &Bloc,
    z: RectPx,
    c: &Charte,
    s: &Source,
    cible: RectPx,
) -> Result<(), Incident> {
    if b.nature == Nature::Logo {
        return image(t, s, cible, z, false, 0);
    }
    let genre = b.decor;
    let pose = poser_l_image(b, z, c, cible)?;
    let mut ecran = pose.conteneur;
    let surface = b.teinte.unwrap_or(c.couleurs[3]);
    let encre = surface.encre_lisible();
    let r = pose.rayon;
    let ombre = c.ombre.min(128);
    if ombre > 0 {
        for i in (0..=12).rev() {
            let d = ombre * i / 12;
            let z = RectPx {
                x: ecran.x.saturating_sub(d),
                y: (ecran.y + ombre / 2).saturating_sub(d),
                largeur: ecran.largeur + 2 * d,
                hauteur: ecran.hauteur + 2 * d,
            };
            aplat(
                t,
                z,
                r + d,
                Couleur {
                    r: 14,
                    v: 24,
                    b: 48,
                    a: ((13 - i) * 2) as u8,
                },
            );
        }
    }
    if genre == Decor::Ordinateur {
        let pied = ecran.hauteur - pose.ecran.hauteur;
        ecran = pose.ecran;
        aplat(
            t,
            RectPx {
                x: ecran.x + ecran.largeur * 2 / 5,
                y: ecran.y + ecran.hauteur - 2,
                largeur: ecran.largeur / 5,
                hauteur: pied,
            },
            3,
            surface,
        );
        aplat(
            t,
            RectPx {
                x: ecran.x + ecran.largeur / 3,
                y: ecran.y + ecran.hauteur + pied - 4,
                largeur: ecran.largeur / 3,
                hauteur: 4,
            },
            2,
            encre,
        );
    }
    if genre != Decor::Aucun || c.bord > 0 {
        aplat(t, ecran, r, surface);
    }
    if let Some(barre) = pose.barre {
        let zone = pose.interieur;
        let y = zone.y + barre / 2;
        for i in 0..3 {
            let x = if genre == Decor::Macos || genre == Decor::Navigateur {
                zone.x + 14 + 18 * i
            } else {
                zone.x + zone.largeur - 66 + 18 * i
            };
            let teinte = if genre == Decor::Macos {
                [
                    Couleur::opaque(240, 92, 81),
                    Couleur::opaque(247, 181, 54),
                    Couleur::opaque(68, 178, 101),
                ][i as usize]
            } else {
                encre
            };
            let hauteur = if genre == Decor::Windows && i == 0 {
                2
            } else {
                10
            };
            aplat(
                t,
                RectPx {
                    x,
                    y: y - hauteur / 2,
                    largeur: 10,
                    hauteur,
                },
                if genre == Decor::Windows { 0 } else { 5 },
                teinte,
            );
        }
        if genre == Decor::Navigateur && !b.adresse.is_empty() {
            texte(
                t,
                RectPx {
                    x: zone.x + 82,
                    y: zone.y,
                    largeur: zone.largeur - 96,
                    hauteur: barre,
                },
                &b.adresse,
                14,
                encre,
                false,
            )?;
        }
    }
    image(
        t,
        s,
        cible,
        pose.image,
        b.remplir,
        if b.remplir { pose.coins } else { 0 },
    )
}
/// Les cadres emboîtés d'un habillage, de l'appareil à l'image.
struct Pose {
    conteneur: RectPx,
    ecran: RectPx,
    interieur: RectPx,
    barre: Option<u32>,
    rayon: u32,
    coins: u32,
    image: RectPx,
}
fn poser_l_image(b: &Bloc, z: RectPx, c: &Charte, cible: RectPx) -> Result<Pose, Incident> {
    let genre = b.decor;
    let conteneur = match genre {
        Decor::Tablette => boite(z, 3, 4),
        Decor::Telephone => boite(z, 9, 19),
        Decor::Ordinateur => boite(z, 16, 11),
        _ if b.remplir => z,
        _ => boite(
            z,
            cible.largeur,
            cible.hauteur
                + if b.barre && genre != Decor::Aucun {
                    36
                } else {
                    0
                },
        ),
    };
    let mut ecran = conteneur;
    let rayon = c.coins.min(ecran.hauteur.min(ecran.largeur) / 2);
    if genre == Decor::Ordinateur {
        ecran.hauteur -= ecran.hauteur / 10;
    }
    let bord = c.bord
        + if matches!(
            genre,
            Decor::Tablette | Decor::Telephone | Decor::Ordinateur
        ) {
            (ecran.largeur.min(ecran.hauteur) / 36).max(5)
        } else {
            0
        };
    let interieur = reduire(ecran, bord, bord)?;
    let mut image = interieur;
    let mut barre = None;
    if b.barre
        && matches!(
            genre,
            Decor::Macos | Decor::Linux | Decor::Windows | Decor::Navigateur
        )
    {
        let hauteur = (image.hauteur / 10).clamp(24, 44);
        if image.largeur < 106 || image.hauteur <= hauteur + 16 {
            return Err(Incident::Illisible);
        }
        image.y += hauteur;
        image.hauteur -= hauteur;
        barre = Some(hauteur);
    }
    if image.largeur.min(image.hauteur) < 14 {
        return Err(Incident::Illisible);
    }
    // L'ajustement intégral réserve les coins du décor hors de l'image.
    let coins = rayon.saturating_sub(bord);
    if !b.remplir && coins > 0 {
        let retrait = (coins * 3).div_ceil(10);
        image = reduire(image, retrait, retrait)?;
    }
    Ok(Pose {
        conteneur,
        ecran,
        interieur,
        barre,
        rayon,
        coins,
        image,
    })
}
impl Composition {
    /// Où tombe, dans le visuel `k`, chaque pixel de la capture `id`.
    pub fn projeter(&self, k: &Cle, id: Id, images: &Images) -> Option<Projection> {
        let places = self.places(k).ok()?;
        let (b, z) = places
            .into_iter()
            .find(|(b, _)| b.id == id && b.nature == Nature::Capture)?;
        let source = self
            .assurer(b.contenu(&k.langue)?.ressource?, images)
            .ok()?;
        let cible = source.zone();
        let pose = poser_l_image(b, z, &self.charte, cible).ok()?;
        Some(Projection::nouvelle(cible, pose.image, b.remplir))
    }
    /// La cible d'un agrandissement dans ce visuel, corrigée ou non.
    pub fn cible(&self, k: &Cle, b: &Bloc) -> Option<RectPx> {
        self.correction(k, b.id)
            .and_then(|c| c.cible)
            .or_else(|| b.contenu(&k.langue)?.cible)
    }
    pub fn rendre(&self, k: &Cle, images: &Images) -> Result<Rendu, Incident> {
        if !self.valide() || !self.langues.contains(&k.langue) {
            return Err(Incident::Format);
        }
        let f = self
            .formats
            .iter()
            .find(|f| f.nom == k.format)
            .ok_or(Incident::Format)?;
        let c = &self.charte;
        let v = self.variante(k);
        let mut t = Pixmap::new(f.largeur, f.hauteur).ok_or(Incident::Format)?;
        let cadre = RectPx {
            x: 0,
            y: 0,
            largeur: f.largeur,
            hauteur: f.hauteur,
        };
        let emplacements = self.emplacements(k)?;
        let places: Vec<_> = emplacements.iter().map(|e| (e.bloc, e.place)).collect();
        let mut alertes = vec![];
        let mut dependances = vec![];
        if c.police != "Inter" {
            alertes.push((0, Incident::Police))
        }
        if let Err(e) = fond(&mut t, c, images, self, &mut dependances) {
            alertes.push((0, e))
        }
        if places.is_empty() {
            alertes.push((0, Incident::Vide))
        }
        for (i, &(b, z)) in places.iter().enumerate() {
            if z.largeur < 4 || z.hauteur < 4 || !contient(cadre, z) {
                alertes.push((b.id, Incident::Debordement));
                continue;
            }
            if places[..i].iter().any(|(a, r)| {
                touche(z, *r) && a.nature != Nature::Forme && b.nature != Nature::Forme
            }) {
                alertes.push((b.id, Incident::Collision))
            }
            if b.remplir {
                alertes.push((b.id, Incident::Coupe));
            }
            let correction = self.correction(k, b.id);
            let verifier = |s: &str| crate::maquette::Operation::texte_sensible(s);
            let mut poser = || -> Result<(), Incident> {
                if b.nature == Nature::Forme {
                    aplat(&mut t, z, c.coins, b.teinte.unwrap_or(c.couleurs[4]));
                    return Ok(());
                }
                let contenu = b.contenu(&k.langue).ok_or(Incident::Traduction)?;
                let est_detail = matches!(b.nature, Nature::Detail(_));
                if verifier(&b.adresse)
                    || verifier(&contenu.texte)
                    || verifier(&contenu.alternatif)
                    || b.adresse.contains(['?', '@', '#', '\\'])
                    || b.adresse.starts_with('/')
                    || b.adresse.to_ascii_lowercase().starts_with("file:")
                {
                    return Err(Incident::Protection);
                }
                if !contenu.confirme {
                    if est_detail {
                        return Err(Incident::Cible);
                    }
                    alertes.push((b.id, Incident::Relecture));
                }
                let effet = correction.and_then(|c| c.effet(emplacements[i].case));
                dependances.push(empreinte_sha256(
                    &serde_json::to_vec(&(b.id, b.nature, contenu, z, effet))
                        .map_err(|_| Incident::Format)?,
                ));
                if b.nature.texte() {
                    let gras = b.nature == Nature::Titre;
                    let corps = correction
                        .and_then(|r| r.corps)
                        .or(b.corps)
                        .unwrap_or(if gras { c.titre } else { c.legende });
                    if corps < c.minimum {
                        return Err(Incident::Illisible);
                    }
                    return texte(
                        &mut t,
                        z,
                        &contenu.texte,
                        corps,
                        b.teinte.unwrap_or(c.couleurs[2]),
                        gras,
                    );
                }
                let id = match b.nature {
                    Nature::Detail(parent) => {
                        let p = places
                            .iter()
                            .find(|(q, _)| q.id == parent && q.nature == Nature::Capture)
                            .ok_or(Incident::Cible)?
                            .0;
                        let source = p.contenu(&k.langue).ok_or(Incident::Cible)?;
                        if !source.confirme {
                            return Err(Incident::Protection);
                        }
                        source.ressource
                    }
                    _ => contenu.ressource,
                }
                .ok_or(Incident::Source)?;
                let r = self
                    .ressources
                    .iter()
                    .find(|r| r.id == id)
                    .ok_or(Incident::Source)?;
                if r.langue.as_ref().is_some_and(|l| l != &k.langue) {
                    return Err(Incident::Langue);
                }
                if r.usage
                    != if b.nature == Nature::Logo {
                        Usage::Logo
                    } else {
                        Usage::Capture
                    }
                {
                    return Err(Incident::Ressource);
                }
                let s = self.assurer(id, images)?;
                dependances.push(r.empreinte.clone());
                let cible = if est_detail {
                    let z = correction
                        .and_then(|q| q.cible)
                        .or(contenu.cible)
                        .ok_or(Incident::Cible)?;
                    if !contient(s.zone(), z) || s.masques.iter().any(|m| touche(z, *m)) {
                        return Err(Incident::Cible);
                    }
                    z
                } else {
                    s.zone()
                };
                decor(&mut t, b, z, c, &s, cible)
            };
            if let Err(e) = poser() {
                alertes.push((b.id, e))
            }
        }
        let mut pixels = Vec::with_capacity(t.data().len());
        for pixel in t.pixels() {
            let q = pixel.demultiply();
            pixels.extend_from_slice(&[q.red(), q.green(), q.blue(), q.alpha()]);
        }
        let image = ImageRvba::new(f.largeur, f.hauteur, pixels).map_err(|_| Incident::Format)?;
        let signature = serde_json::to_vec(&(
            k,
            f,
            &self.modele,
            self.revision_modele,
            c,
            dependances,
            &alertes,
            empreinte_sha256(image.octets()),
        ))
        .map_err(|_| Incident::Format)?;
        let empreinte = empreinte_sha256(&signature);
        let valide = alertes
            .iter()
            .all(|(_, e)| matches!(e, Incident::Collision | Incident::Coupe))
            && v.and_then(|v| v.accord.as_ref()) == Some(&empreinte);
        Ok(Rendu {
            image,
            alertes,
            empreinte,
            valide,
        })
    }
}
