//! Le tampon (issue #53, ADR 0042) : un dessin qu'on appose sur une capture, comme on frappe
//! un tampon sur une feuille — une coche, un pointeur, « CONFIDENTIEL », ou un morceau
//! d'image détouré.
//!
//! Le document **contient** le dessin du tampon, comme la configuration contient le logo du
//! filigrane (ADR 0019) : un document se rend de la même façon partout, que la bibliothèque
//! de tampons d'où il vient ait changé, ou qu'elle manque sur la machine qui le lit. Deux
//! sortes de dessin :
//!
//! - **vectoriel** — des formes, chacune un chemin dans la syntaxe de SVG, remplie, tracée
//!   ou les deux, dans une boîte de dessin que la zone du tampon étire ;
//! - **bitmap** — une image PNG, contenue en base64, transparente où elle n'a rien à dire.
//!
//! **Rien du tampon ne sort de sa zone** : le dessin y est découpé, et une forme qui déborde
//! de sa boîte de dessin s'y arrête. La boîte de l'annotation est donc sa zone, tournée.
//!
//! Le tampon se dessine opaque sur un calque, puis s'y pose à son opacité, d'un bloc : des
//! formes qui se recouvrent ne foncent pas là où elles se touchent.

use std::sync::{Arc, OnceLock};

use serde::{Deserialize, Serialize};
use tiny_skia::{
    FillRule, FilterQuality, LineCap, LineJoin, Mask, Paint, PathBuilder, Pattern, Pixmap,
    PixmapPaint, SpreadMode, Stroke, Transform,
};

use crate::rendu::{reduire_en_toile, vers_toile};
use crate::{Couleur, Erreur, ImageRvba, Rect, Trace, base64, chemin, decoder_png};

/// Ce que dit le début de l'image d'un tampon bitmap.
const PREFIXE_PNG: &str = "data:image/png;base64,";
/// Le plus gros PNG admis pour un tampon, en octets, et son plus grand côté, en pixels : les
/// bornes du logo d'un filigrane. Le document le contient en entier.
pub const OCTETS_MAX_IMAGE: usize = 4 * 1024 * 1024;
pub const COTE_MAX_IMAGE: u32 = 4096;
/// Le plus grand côté de la boîte de dessin d'un tampon vectoriel, en unités de dessin.
pub const COTE_MAX_VECTEUR: f32 = 100_000.0;
/// Le plus de formes d'un tampon vectoriel, et le plus de caractères de tous leurs chemins.
pub const FORMES_MAX: usize = 1024;
pub const CARACTERES_MAX_CHEMINS: usize = 1024 * 1024;
/// L'opacité d'un tampon, en pourcents : de 1 à 100, 100 par défaut.
pub const OPACITE_PLEINE: u8 = 100;

/// Le dessin d'un tampon. Il s'écrit `{ "vecteur": { … } }` ou `{ "image": "data:…" }`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Dessin {
    Vecteur(Vecteur),
    Image(ImageDeTampon),
}

/// Un dessin vectoriel : des formes, dans une boîte de dessin de `largeur` × `hauteur`
/// unités, que la zone du tampon étire. Les formes se dessinent dans l'ordre, la dernière
/// au-dessus.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Vecteur {
    pub largeur: f32,
    pub hauteur: f32,
    pub formes: Vec<FormeDeTampon>,
}

/// Une forme d'un tampon vectoriel : un chemin, dans la syntaxe de l'attribut `d` de SVG sans
/// ses arcs, rempli de `fond` — règle non nulle, celle de SVG —, tracé de `trace` aux bouts et
/// aux angles arrondis, ou les deux ; le trait par-dessus le fond. L'épaisseur du trait est en
/// unités de dessin : elle suit la zone.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FormeDeTampon {
    pub chemin: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fond: Option<Couleur>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace: Option<Trace>,
}

/// L'image d'un tampon bitmap : les octets d'un fichier PNG, contenus dans le document, écrits
/// en URL `data:` — `data:image/png;base64,…`. L'image se décode une fois, à la première
/// lecture, et ses copies partagent ce décodage : l'éditeur rend le document à chaque geste.
#[derive(Clone, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ImageDeTampon {
    png: Arc<[u8]>,
    lue: Arc<OnceLock<Result<ImageRvba, String>>>,
}

impl PartialEq for ImageDeTampon {
    fn eq(&self, autre: &Self) -> bool {
        self.png == autre.png
    }
}

impl std::fmt::Debug for ImageDeTampon {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ImageDeTampon({} octets)", self.png.len())
    }
}

impl ImageDeTampon {
    /// Prend les octets d'un fichier PNG, après avoir vérifié qu'il se lit, qu'il tient dans
    /// les bornes et qu'il montre quelque chose.
    pub fn depuis_png(png: Vec<u8>) -> Result<ImageDeTampon, Erreur> {
        let image = ImageDeTampon::sans_verifier(png);
        image.image().map_err(Erreur::Image)?;
        Ok(image)
    }

    /// L'image d'un tampon, encodée en PNG.
    pub fn depuis_image(image: &ImageRvba) -> Result<ImageDeTampon, Erreur> {
        ImageDeTampon::depuis_png(crate::encoder_png(image)?)
    }

    fn sans_verifier(png: Vec<u8>) -> ImageDeTampon {
        ImageDeTampon {
            png: png.into(),
            lue: Arc::new(OnceLock::new()),
        }
    }

    pub fn png(&self) -> &[u8] {
        &self.png
    }

    /// L'image, décodée et bornée.
    pub fn image(&self) -> Result<&ImageRvba, String> {
        self.lue
            .get_or_init(|| {
                if self.png.len() > OCTETS_MAX_IMAGE {
                    return Err(format!(
                        "image de {} Kio : il en faut {} au plus",
                        self.png.len() / 1024,
                        OCTETS_MAX_IMAGE / 1024
                    ));
                }
                let image = decoder_png(&self.png)
                    .map_err(|e| format!("image : {e}"))?
                    .image;
                if image.largeur() > COTE_MAX_IMAGE || image.hauteur() > COTE_MAX_IMAGE {
                    return Err(format!(
                        "image de {} × {} pixels : {COTE_MAX_IMAGE} au plus de chaque côté",
                        image.largeur(),
                        image.hauteur()
                    ));
                }
                if image.octets().as_chunks::<4>().0.iter().all(|p| p[3] == 0) {
                    return Err("image toute transparente : elle ne dessinerait rien".into());
                }
                Ok(image)
            })
            .as_ref()
            .map_err(Clone::clone)
    }
}

impl TryFrom<String> for ImageDeTampon {
    type Error = String;

    fn try_from(texte: String) -> Result<Self, String> {
        let code = texte.strip_prefix(PREFIXE_PNG).ok_or_else(|| {
            format!("l'image d'un tampon s'écrit « {PREFIXE_PNG}… », un PNG en base64")
        })?;
        Ok(ImageDeTampon::sans_verifier(
            base64::decoder(code).map_err(|e| format!("image d'un tampon : {e}"))?,
        ))
    }
}

impl From<ImageDeTampon> for String {
    fn from(image: ImageDeTampon) -> String {
        format!("{PREFIXE_PNG}{}", base64::encoder(&image.png))
    }
}

impl Dessin {
    /// Vérifie que le dessin se rend : la même lecture que le rendu.
    pub(crate) fn valider(&self) -> Result<(), String> {
        match self {
            Dessin::Vecteur(v) => v.valider(),
            Dessin::Image(image) => image.image().map(|_| ()),
        }
    }

    /// La taille du dessin, à sa propre échelle : la boîte de dessin d'un vecteur, les pixels
    /// d'une image. Ce qu'il faut pour le poser sans le déformer.
    pub fn dimensions(&self) -> Result<(f32, f32), Erreur> {
        match self {
            Dessin::Vecteur(v) => Ok((v.largeur, v.hauteur)),
            Dessin::Image(image) => {
                let image = image.image().map_err(Erreur::Image)?;
                Ok((image.largeur() as f32, image.hauteur() as f32))
            }
        }
    }

    /// La densité d'une image, si son PNG la dit (ADR 0028) : un détourage pris sur un écran
    /// Retina compte deux pixels par point.
    pub fn densite(&self) -> Option<crate::Densite> {
        match self {
            Dessin::Vecteur(_) => None,
            Dessin::Image(image) => image.image().ok()?.densite(),
        }
    }

    pub fn est_vectoriel(&self) -> bool {
        matches!(self, Dessin::Vecteur(_))
    }
}

impl Vecteur {
    fn valider(&self) -> Result<(), String> {
        for (nom, cote) in [("largeur", self.largeur), ("hauteur", self.hauteur)] {
            if !cote.is_finite() || cote <= 0.0 || cote > COTE_MAX_VECTEUR {
                return Err(format!(
                    "{nom} de la boîte de dessin {cote} : elle doit être positive, et d'au plus \
                     {COTE_MAX_VECTEUR}"
                ));
            }
        }
        if self.formes.is_empty() {
            return Err("aucune forme : il ne dessinerait rien".into());
        }
        if self.formes.len() > FORMES_MAX {
            return Err(format!(
                "{} formes : il en faut {FORMES_MAX} au plus",
                self.formes.len()
            ));
        }
        let caracteres: usize = self.formes.iter().map(|f| f.chemin.len()).sum();
        if caracteres > CARACTERES_MAX_CHEMINS {
            return Err(format!(
                "des chemins de {caracteres} caractères en tout : il en faut \
                 {CARACTERES_MAX_CHEMINS} au plus"
            ));
        }
        for (i, forme) in self.formes.iter().enumerate() {
            let en_dire = |raison: String| format!("forme n° {} : {raison}", i + 1);
            if forme.fond.is_none() && forme.trace.is_none() {
                return Err(en_dire(
                    "ni fond ni trait : elle ne dessinerait rien".into(),
                ));
            }
            if let Some(trace) = forme.trace
                && (!trace.epaisseur.is_finite() || trace.epaisseur <= 0.0)
            {
                return Err(en_dire(format!(
                    "épaisseur de trait {} : elle doit être positive",
                    trace.epaisseur
                )));
            }
            chemin::lire(&forme.chemin).map_err(|e| en_dire(format!("chemin : {e}")))?;
        }
        Ok(())
    }
}

/// Une opacité de tampon, en pourcents.
pub(crate) fn valider_l_opacite(opacite: u8) -> Result<(), String> {
    if !(1..=OPACITE_PLEINE).contains(&opacite) {
        return Err(format!(
            "opacité {opacite} : de 1 à {OPACITE_PLEINE} pourcents"
        ));
    }
    Ok(())
}

fn peinture(couleur: Couleur) -> Paint<'static> {
    let mut peinture = Paint::default();
    peinture.set_color_rgba8(couleur.r, couleur.v, couleur.b, couleur.a);
    peinture.anti_alias = true;
    peinture
}

/// Pose un tampon sur la toile : son dessin étiré dans `zone`, tourné de `rotation` degrés
/// autour du centre de la zone, à `opacite` pourcents. Rien ne sort de la zone.
pub(crate) fn poser(
    toile: &mut Pixmap,
    zone: Rect,
    dessin: &Dessin,
    rotation: f32,
    opacite: u8,
) -> Result<(), String> {
    // Le calque couvre la zone tournée, coupée aux bords de la toile.
    let coins = zone.coins_tournes(rotation);
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in coins {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    let ox = (x0 - 1.0).floor().max(0.0);
    let oy = (y0 - 1.0).floor().max(0.0);
    let fin_x = (x1 + 1.0).ceil().min(toile.width() as f32);
    let fin_y = (y1 + 1.0).ceil().min(toile.height() as f32);
    if !(fin_x > ox && fin_y > oy) {
        return Ok(());
    }
    let (l, h) = ((fin_x - ox) as u32, (fin_y - oy) as u32);
    let Some(mut calque) = Pixmap::new(l, h) else {
        return Ok(());
    };
    let centre = zone.centre();
    // De la zone, coin haut gauche à l'origine, au calque.
    let place = Transform::from_translate(-ox, -oy)
        .pre_concat(Transform::from_rotate_at(rotation, centre.x, centre.y))
        .pre_translate(zone.x, zone.y);
    let Some(cadre) = tiny_skia::Rect::from_xywh(0.0, 0.0, zone.largeur, zone.hauteur) else {
        return Ok(());
    };
    let cadre = PathBuilder::from_rect(cadre);
    match dessin {
        Dessin::Vecteur(v) => {
            let Some(mut masque) = Mask::new(l, h) else {
                return Ok(());
            };
            masque.fill_path(&cadre, FillRule::Winding, true, place);
            let etirer = place.pre_scale(zone.largeur / v.largeur, zone.hauteur / v.hauteur);
            for forme in &v.formes {
                let chemin = chemin::lire(&forme.chemin)?;
                if let Some(fond) = forme.fond {
                    calque.fill_path(
                        &chemin,
                        &peinture(fond),
                        FillRule::Winding,
                        etirer,
                        Some(&masque),
                    );
                }
                if let Some(trace) = forme.trace {
                    let trait_ = Stroke {
                        width: trace.epaisseur,
                        line_cap: LineCap::Round,
                        line_join: LineJoin::Round,
                        ..Stroke::default()
                    };
                    calque.stroke_path(
                        &chemin,
                        &peinture(trace.couleur),
                        &trait_,
                        etirer,
                        Some(&masque),
                    );
                }
            }
        }
        Dessin::Image(image) => {
            let image = image.image()?;
            // Ramenée près de sa taille d'arrivée avant d'être posée, comme le logo d'un
            // filigrane : une forte réduction en une passe crènelerait.
            let (cible_l, cible_h) = (
                (zone.largeur.ceil().max(1.0) as u32).min(image.largeur()),
                (zone.hauteur.ceil().max(1.0) as u32).min(image.hauteur()),
            );
            let source = if (cible_l, cible_h) != (image.largeur(), image.hauteur()) {
                reduire_en_toile(image, cible_l, cible_h)
                    .ok_or_else(|| "image réduite à rien".to_string())?
            } else {
                vers_toile(image).map_err(|e| e.to_string())?
            };
            let motif = Pattern::new(
                source.as_ref(),
                SpreadMode::Pad,
                FilterQuality::Bicubic,
                1.0,
                Transform::from_scale(
                    zone.largeur / source.width() as f32,
                    zone.hauteur / source.height() as f32,
                ),
            );
            let mut peinture = Paint::default();
            peinture.shader = motif;
            peinture.anti_alias = true;
            calque.fill_path(&cadre, &peinture, FillRule::Winding, place, None);
        }
    }
    toile.draw_pixmap(
        ox as i32,
        oy as i32,
        calque.as_ref(),
        &PixmapPaint {
            opacity: f32::from(opacite) / f32::from(OPACITE_PLEINE),
            quality: FilterQuality::Nearest,
            ..PixmapPaint::default()
        },
        Transform::identity(),
        None,
    );
    Ok(())
}

/// Le dessin seul, dans une image transparente dont le plus grand côté mesure `cote` pixels,
/// sans le déformer : la vignette d'une bibliothèque de tampons. C'est le rendu du document
/// qui la dessine (ADR 0004) : ce qu'on choisit est ce qui se posera.
pub fn vignette(dessin: &Dessin, cote: u32) -> Result<ImageRvba, Erreur> {
    dessin.valider().map_err(Erreur::Image)?;
    let (l, h) = dessin.dimensions()?;
    let k = cote.max(1) as f32 / l.max(h);
    let (vl, vh) = (
        (l * k).round().max(1.0) as u32,
        (h * k).round().max(1.0) as u32,
    );
    let mut toile = Pixmap::new(vl, vh)
        .ok_or_else(|| Erreur::Image(format!("vignette de {vl} × {vh} : trop grande")))?;
    let zone = Rect {
        x: 0.0,
        y: 0.0,
        largeur: vl as f32,
        hauteur: vh as f32,
    };
    poser(&mut toile, zone, dessin, 0.0, OPACITE_PLEINE).map_err(Erreur::Image)?;
    let mut octets = Vec::with_capacity(toile.data().len());
    for p in toile.pixels() {
        let c = p.demultiply();
        octets.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
    }
    ImageRvba::new(vl, vh, octets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encoder_png;

    fn carre(couleur: &str) -> Dessin {
        Dessin::Vecteur(Vecteur {
            largeur: 10.0,
            hauteur: 10.0,
            formes: vec![FormeDeTampon {
                chemin: "M0 0 H10 V10 H0 Z".into(),
                fond: Some(couleur.parse().unwrap()),
                trace: None,
            }],
        })
    }

    fn alpha(toile: &Pixmap, x: u32, y: u32) -> u8 {
        toile.pixel(x, y).unwrap().alpha()
    }

    #[test]
    fn un_dessin_vectoriel_s_etire_dans_sa_zone() {
        let mut toile = Pixmap::new(40, 30).unwrap();
        let zone = Rect {
            x: 10.0,
            y: 5.0,
            largeur: 20.0,
            hauteur: 10.0,
        };
        poser(&mut toile, zone, &carre("#ff0000"), 0.0, 100).unwrap();
        for y in 0..30 {
            for x in 0..40 {
                let dedans = (10..30).contains(&x) && (5..15).contains(&y);
                assert_eq!(alpha(&toile, x, y) == 255, dedans, "({x}, {y})");
                assert_eq!(alpha(&toile, x, y) == 0, !dedans, "({x}, {y})");
            }
        }
    }

    #[test]
    fn rien_ne_sort_de_la_zone() {
        // Une forme qui déborde de sa boîte de dessin, et un trait épais sur son bord.
        let debordant = Dessin::Vecteur(Vecteur {
            largeur: 10.0,
            hauteur: 10.0,
            formes: vec![FormeDeTampon {
                chemin: "M-50 -50 H60 V60 H-50 Z".into(),
                fond: Some("#00ff00".parse().unwrap()),
                trace: Some(Trace {
                    couleur: "#0000ff".parse().unwrap(),
                    epaisseur: 8.0,
                }),
            }],
        });
        let mut toile = Pixmap::new(40, 40).unwrap();
        let zone = Rect {
            x: 10.0,
            y: 10.0,
            largeur: 20.0,
            hauteur: 20.0,
        };
        poser(&mut toile, zone, &debordant, 0.0, 100).unwrap();
        for y in 0..40 {
            for x in 0..40 {
                if !(10..30).contains(&x) || !(10..30).contains(&y) {
                    assert_eq!(alpha(&toile, x, y), 0, "({x}, {y}) hors de la zone");
                }
            }
        }
        assert_eq!(alpha(&toile, 20, 20), 255);
    }

    #[test]
    fn l_opacite_dose_le_tampon_d_un_bloc() {
        // Deux carrés qui se recouvrent : à demi opaques, ils ne foncent pas où ils se
        // touchent.
        let double = Dessin::Vecteur(Vecteur {
            largeur: 10.0,
            hauteur: 10.0,
            formes: vec![
                FormeDeTampon {
                    chemin: "M0 0 H6 V10 H0 Z".into(),
                    fond: Some("#000000".parse().unwrap()),
                    trace: None,
                },
                FormeDeTampon {
                    chemin: "M4 0 H10 V10 H4 Z".into(),
                    fond: Some("#000000".parse().unwrap()),
                    trace: None,
                },
            ],
        });
        let mut toile = Pixmap::new(10, 10).unwrap();
        let zone = Rect {
            x: 0.0,
            y: 0.0,
            largeur: 10.0,
            hauteur: 10.0,
        };
        poser(&mut toile, zone, &double, 0.0, 50).unwrap();
        let (seul, double) = (alpha(&toile, 1, 5), alpha(&toile, 5, 5));
        assert_eq!(seul, double);
        assert!((126..=129).contains(&seul), "{seul}");
    }

    #[test]
    fn un_tampon_tourne_autour_du_centre_de_sa_zone() {
        // Une barre large et basse, tournée d'un quart de tour : haute et étroite.
        let mut toile = Pixmap::new(40, 40).unwrap();
        let zone = Rect {
            x: 10.0,
            y: 18.0,
            largeur: 20.0,
            hauteur: 4.0,
        };
        poser(&mut toile, zone, &carre("#ff0000"), 90.0, 100).unwrap();
        assert_eq!(alpha(&toile, 20, 11), 255);
        assert_eq!(alpha(&toile, 20, 28), 255);
        assert_eq!(alpha(&toile, 12, 20), 0);
        assert_eq!(alpha(&toile, 28, 20), 0);
    }

    #[test]
    fn une_image_s_etire_dans_sa_zone_reduite_ou_agrandie() {
        // Une image rouge à gauche, bleue à droite.
        let mut octets = Vec::new();
        for _ in 0..8 {
            for x in 0..8 {
                octets.extend_from_slice(if x < 4 {
                    &[255, 0, 0, 255]
                } else {
                    &[0, 0, 255, 255]
                });
            }
        }
        let image = ImageRvba::new(8, 8, octets).unwrap();
        let dessin = Dessin::Image(ImageDeTampon::depuis_image(&image).unwrap());
        for cote in [4.0, 32.0] {
            let mut toile = Pixmap::new(40, 40).unwrap();
            let zone = Rect {
                x: 2.0,
                y: 2.0,
                largeur: cote,
                hauteur: cote,
            };
            poser(&mut toile, zone, &dessin, 0.0, 100).unwrap();
            let gauche = toile.pixel(2, 2 + cote as u32 / 2).unwrap();
            let droite = toile.pixel(1 + cote as u32, 2 + cote as u32 / 2).unwrap();
            assert!(
                gauche.red() > 200 && gauche.blue() < 60,
                "{cote} : {gauche:?}"
            );
            assert!(
                droite.blue() > 200 && droite.red() < 60,
                "{cote} : {droite:?}"
            );
            assert_eq!(alpha(&toile, 2 + cote as u32 + 1, 2), 0, "{cote}");
        }
    }

    #[test]
    fn la_vignette_garde_les_proportions_du_dessin() {
        let large = Dessin::Vecteur(Vecteur {
            largeur: 40.0,
            hauteur: 10.0,
            ..match carre("#ff0000") {
                Dessin::Vecteur(v) => v,
                Dessin::Image(_) => unreachable!(),
            }
        });
        let v = vignette(&large, 64).unwrap();
        assert_eq!((v.largeur(), v.hauteur()), (64, 16));
        assert_eq!(v.pixel(2, 8), [255, 0, 0, 255]);
    }

    #[test]
    fn s_ecrit_et_se_relit_image_comprise() {
        let image = ImageRvba::new(2, 1, vec![255, 0, 0, 255, 0, 0, 0, 0]).unwrap();
        let dessin = Dessin::Image(ImageDeTampon::depuis_image(&image).unwrap());
        let json = serde_json::to_string(&dessin).unwrap();
        assert!(
            json.starts_with(r#"{"image":"data:image/png;base64,"#),
            "{json}"
        );
        let relu: Dessin = serde_json::from_str(&json).unwrap();
        assert_eq!(relu, dessin);
        let vecteur = carre("#ff000080");
        let relu: Dessin = serde_json::from_str(&serde_json::to_string(&vecteur).unwrap()).unwrap();
        assert_eq!(relu, vecteur);
    }

    #[test]
    fn refuse_ce_qui_ne_se_dessine_pas_en_le_nommant() {
        let vecteur = |largeur: f32, formes: Vec<FormeDeTampon>| {
            Dessin::Vecteur(Vecteur {
                largeur,
                hauteur: 10.0,
                formes,
            })
            .valider()
            .unwrap_err()
        };
        let forme = |chemin: &str, fond: bool, epaisseur: Option<f32>| FormeDeTampon {
            chemin: chemin.into(),
            fond: fond.then(|| "#ff0000".parse().unwrap()),
            trace: epaisseur.map(|epaisseur| Trace {
                couleur: "#000000".parse().unwrap(),
                epaisseur,
            }),
        };
        assert!(vecteur(0.0, vec![forme("M0 0 H1 V1 Z", true, None)]).contains("largeur"));
        assert!(vecteur(f32::NAN, vec![forme("M0 0 H1 V1 Z", true, None)]).contains("largeur"));
        assert!(vecteur(10.0, vec![]).contains("aucune forme"));
        assert!(vecteur(10.0, vec![forme("M0 0 H1 V1 Z", false, None)]).contains("ni fond"));
        assert!(vecteur(10.0, vec![forme("M0 0 H1", false, Some(0.0))]).contains("épaisseur"));
        let chemin = vecteur(10.0, vec![forme("M0 0 A1 1 0 0 0 1 1", true, None)]);
        assert!(
            chemin.contains("forme n° 1 : chemin : position 6"),
            "{chemin}"
        );

        // Les plafonds, chacun franchi d'une unité : un document ne fait pas dessiner sans fin.
        let carre = || forme("M0 0 H1 V1 Z", true, None);
        let trop_large = vecteur(COTE_MAX_VECTEUR + 1.0, vec![carre()]);
        assert!(trop_large.contains("d'au plus 100000"), "{trop_large}");
        let trop = vecteur(10.0, (0..=FORMES_MAX).map(|_| carre()).collect());
        assert!(trop.contains("1025 formes"), "{trop}");
        let long = format!("M0 0 H1 V1 Z{}", " ".repeat(CARACTERES_MAX_CHEMINS));
        let long = vecteur(10.0, vec![forme(&long, true, None)]);
        assert!(long.contains("caractères en tout"), "{long}");
        let ligne = ImageRvba::new(
            COTE_MAX_IMAGE + 1,
            1,
            vec![255; (COTE_MAX_IMAGE as usize + 1) * 4],
        )
        .unwrap();
        let refus = ImageDeTampon::depuis_png(encoder_png(&ligne).unwrap())
            .unwrap_err()
            .to_string();
        assert!(refus.contains("4097 × 1 pixels"), "{refus}");
        // Du bruit ne se compresse pas : 1 050 × 1 050 pixels font plus de 4 Mio de PNG.
        let mut graine = 0x2545_f491_u32;
        let bruit: Vec<u8> = (0..1050 * 1050 * 4)
            .map(|_| {
                graine ^= graine << 13;
                graine ^= graine >> 17;
                graine ^= graine << 5;
                (graine >> 24) as u8 | 1
            })
            .collect();
        let lourde = encoder_png(&ImageRvba::new(1050, 1050, bruit).unwrap()).unwrap();
        assert!(lourde.len() > OCTETS_MAX_IMAGE);
        let refus = ImageDeTampon::depuis_png(lourde).unwrap_err().to_string();
        assert!(refus.contains("Kio : il en faut 4096 au plus"), "{refus}");

        let transparente = ImageRvba::new(2, 2, vec![0; 16]).unwrap();
        let png = encoder_png(&transparente).unwrap();
        let refus = ImageDeTampon::depuis_png(png).unwrap_err().to_string();
        assert!(refus.contains("transparente"), "{refus}");
        let refus = ImageDeTampon::depuis_png(b"pas un png".to_vec())
            .unwrap_err()
            .to_string();
        assert!(refus.contains("PNG illisible"), "{refus}");
        let mal_ecrite: Result<Dessin, _> =
            serde_json::from_str(r#"{"image":"data:image/gif;base64,AAAA"}"#);
        assert!(
            mal_ecrite
                .unwrap_err()
                .to_string()
                .contains("data:image/png;base64,")
        );
        let les_deux: Result<Dessin, _> = serde_json::from_str(
            r#"{"image":"data:image/png;base64,","vecteur":{"largeur":1,"hauteur":1,"formes":[]}}"#,
        );
        assert!(les_deux.is_err());
    }
}
