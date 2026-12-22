//! Le cadre : ce qui entoure une capture dans l'image aplatie (issue #18, ADR 0018).
//!
//! Un cadre se compose de six éléments, chacun facultatif : la forme du **bord** de
//! l'image — droit, arrondi ou déchiré —, une **bordure** qui suit ce bord, éventuellement
//! en relief, une **ombre** portée, une **marge** autour, et le **fond** sur lequel tout se
//! pose — une couleur, ou un **dégradé** depuis la version 4 du format (ADR 0037). Les styles
//! que propose l'éditeur — filet, ombre, déchiré, relief, passe-partout, fond — ne sont que
//! des réglages de ces éléments : le format n'en connaît pas les noms.
//!
//! Le cadre se pose **après** les annotations, sur l'image qu'elles ont rendue, masques
//! compris. De cette image, il ne fait que recopier les pixels là où la forme du bord les
//! garde : la forme, l'ombre, la bordure et son relief ne dépendent que du document. Ce
//! qu'un masque a couvert reste couvert, et rien de ce qui était dessous n'atteint le cadre.
//!
//! Tout se calcule en entiers, ou en nombres à virgule flottante par les quatre opérations et
//! la racine carrée, que toutes les machines arrondissent au même bit : pas de sinus, pas
//! d'exponentielle, que la bibliothèque mathématique de chaque système arrondit à sa façon.
//! Une capture encadrée donne les mêmes octets sous macOS, Windows et Linux.

use serde::{Deserialize, Serialize};
use tiny_skia::{
    ColorU8, FillRule, LineCap, LineJoin, Mask, Path, PathBuilder, PremultipliedColorU8, Stroke,
    Transform,
};

use crate::alea::{PAS, melanger};
use crate::{Couleur, Erreur, ImageRvba};

/// La plus grande valeur admise pour une marge, une épaisseur, un flou, un décalage, un
/// rayon, une profondeur ou un pas, en pixels de l'image. Au-delà, un cadre n'encadre plus :
/// il noie la capture.
pub const MESURE_MAX_CADRE: u32 = 1000;

/// Le plus grand nombre de pixels d'une image encadrée : 16 384 × 16 384. Au-delà, sa
/// mémoire se compterait en gigaoctets, et l'allocation qui échoue arrêterait l'outil au
/// lieu de le dire.
pub(crate) const PIXELS_MAX: u64 = 1 << 28;

/// Le cadre d'une capture : ce qui l'entoure dans l'image aplatie. Absent du document, la
/// capture sort telle qu'annotée.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cadre {
    /// La forme du bord de l'image. Droit s'il n'est pas dit.
    #[serde(default, skip_serializing_if = "Bord::est_droit")]
    pub bord: Bord,
    /// Une bande de couleur autour de l'image, qui suit son bord.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bordure: Option<Bordure>,
    /// Une ombre portée par l'image et sa bordure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ombre: Option<Ombre>,
    /// L'espace autour de l'image et de sa bordure, en pixels, sur chaque côté. Une ombre
    /// qui déborderait de la marge l'élargit de ce côté : elle n'est jamais coupée.
    #[serde(default, skip_serializing_if = "est_nul")]
    pub marge: u32,
    /// Ce qui est sous tout le reste — la marge, et les pixels transparents de l'image.
    /// Transparent s'il n'est pas dit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fond: Option<Couleur>,
    /// Un fond en dégradé, à la place d'un fond uni : l'un ou l'autre, pas les deux. Version
    /// 4 du format (ADR 0037).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub degrade: Option<Degrade>,
}

/// Un fond qui passe d'une couleur à l'autre, de deux à quatre couleurs également espacées,
/// dans un sens.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Degrade {
    pub couleurs: Vec<Couleur>,
    pub sens: Sens,
}

/// Le plus petit et le plus grand nombre de couleurs d'un dégradé.
pub const COULEURS_MIN_DEGRADE: usize = 2;
pub const COULEURS_MAX_DEGRADE: usize = 4;

/// Le sens d'un dégradé : où va sa dernière couleur. Quatre sens, et pas un angle : un angle
/// demanderait un sinus, que chaque système arrondit à sa façon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Sens {
    /// De haut en bas.
    Bas,
    /// De gauche à droite.
    Droite,
    /// Du coin haut gauche au coin bas droit.
    BasDroite,
    /// Du coin bas gauche au coin haut droit.
    HautDroite,
}

impl Sens {
    pub const TOUS: [Sens; 4] = [Sens::Bas, Sens::Droite, Sens::BasDroite, Sens::HautDroite];
}

fn est_nul(v: &u32) -> bool {
    *v == 0
}

/// La forme du bord de l'image.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "genre", rename_all = "snake_case", deny_unknown_fields)]
pub enum Bord {
    #[default]
    Droit,
    /// Les quatre coins arrondis, de `rayon` pixels — ramené à la moitié du plus petit côté
    /// d'une image trop petite pour lui.
    Arrondi { rayon: u32 },
    /// Déchiré sur les côtés nommés : des dents irrégulières, de `profondeur` pixels au plus
    /// — ramenée au tiers du plus petit côté d'une image trop petite —, espacées de `pas`
    /// pixels en moyenne, tirées de `graine`. Ce que la déchirure emporte est perdu : elle
    /// coupe dans l'image, et ce qu'on y a annoté.
    Dechire {
        cotes: Vec<Cote>,
        profondeur: u32,
        pas: u32,
        graine: u32,
    },
}

impl Bord {
    pub fn est_droit(&self) -> bool {
        *self == Bord::Droit
    }
}

/// Un côté de l'image.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cote {
    Haut,
    Droite,
    Bas,
    Gauche,
}

impl Cote {
    pub const TOUS: [Cote; 4] = [Cote::Haut, Cote::Droite, Cote::Bas, Cote::Gauche];

    pub fn nom(self) -> &'static str {
        match self {
            Cote::Haut => "haut",
            Cote::Droite => "droite",
            Cote::Bas => "bas",
            Cote::Gauche => "gauche",
        }
    }
}

/// Une bande de couleur autour de l'image, de `epaisseur` pixels, hors de l'image : elle
/// n'en cache rien.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bordure {
    pub couleur: Couleur,
    pub epaisseur: u32,
    /// Éclairée d'en haut à gauche : saillante, elle s'éclaire en haut et à gauche et
    /// s'assombrit en bas et à droite ; en creux, l'inverse.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub relief: Option<Relief>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Relief {
    Saillant,
    Creux,
}

/// Une ombre portée : la silhouette de l'image et de sa bordure, décalée de `decalage`
/// pixels, estompée sur `flou` pixels, de `couleur` — dont l'opacité fait l'intensité.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ombre {
    pub couleur: Couleur,
    pub flou: u32,
    pub decalage: [i32; 2],
}

/// Où l'image d'origine se pose dans l'image aplatie, et la taille de celle-ci. Sans cadre,
/// elles se confondent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Emprise {
    /// La largeur de l'image aplatie.
    pub largeur: u32,
    /// La hauteur de l'image aplatie.
    pub hauteur: u32,
    /// La colonne où tombe le bord gauche de l'image d'origine.
    pub x: u32,
    /// La rangée où tombe son bord haut.
    pub y: u32,
}

impl Emprise {
    /// L'emprise d'une image sans cadre.
    pub fn sans_cadre(largeur: u32, hauteur: u32) -> Emprise {
        Emprise {
            largeur,
            hauteur,
            x: 0,
            y: 0,
        }
    }
}

impl Cadre {
    /// La version du format qui a introduit ce qu'emploie ce cadre : la 2, ou la 4 pour un
    /// dégradé.
    pub(crate) fn version_requise(&self) -> u32 {
        if self.degrade.is_some() {
            crate::document::VERSION_DE_LA_NOTICE
        } else {
            crate::document::VERSION_DU_CADRE
        }
    }

    fn epaisseur_de_bordure(&self) -> u32 {
        self.bordure.map_or(0, |b| b.epaisseur)
    }

    /// Les quatre marges effectives — gauche, droite, haut, bas —, bordure non comprise :
    /// la marge demandée, élargie là où l'ombre déborde.
    fn marges(&self) -> [u64; 4] {
        let m = i64::from(self.marge);
        let [gauche, droite, haut, bas] = match self.ombre {
            Some(ombre) => {
                let portee = i64::from(ombre.flou);
                let [dx, dy] = ombre.decalage.map(i64::from);
                [
                    m.max(portee - dx),
                    m.max(portee + dx),
                    m.max(portee - dy),
                    m.max(portee + dy),
                ]
            }
            None => [m; 4],
        };
        [gauche, droite, haut, bas].map(|v| v.max(0) as u64)
    }

    /// La taille de l'image encadrée, en pixels, sans borne : ce que la validation compare
    /// à ce qui se peut.
    fn taille(&self, largeur: u32, hauteur: u32) -> (u64, u64) {
        let b = u64::from(self.epaisseur_de_bordure());
        let [gauche, droite, haut, bas] = self.marges();
        (
            gauche + 2 * b + u64::from(largeur) + droite,
            haut + 2 * b + u64::from(hauteur) + bas,
        )
    }

    /// Où une image de `largeur` × `hauteur` se pose dans l'image encadrée.
    pub fn emprise(&self, largeur: u32, hauteur: u32) -> Emprise {
        let b = u64::from(self.epaisseur_de_bordure());
        let [gauche, _, haut, _] = self.marges();
        let (l, h) = self.taille(largeur, hauteur);
        let borne = |v: u64| v.min(u64::from(u32::MAX)) as u32;
        Emprise {
            largeur: borne(l),
            hauteur: borne(h),
            x: borne(gauche + b),
            y: borne(haut + b),
        }
    }

    /// Vérifie que le cadre se rend autour d'une image de `largeur` × `hauteur`.
    pub(crate) fn valider(&self, largeur: u32, hauteur: u32) -> Result<(), String> {
        let borne = |nom: &str, valeur: u32, minimum: u32| {
            if valeur < minimum || valeur > MESURE_MAX_CADRE {
                Err(format!(
                    "{nom} {valeur} : attendu de {minimum} à {MESURE_MAX_CADRE} pixels"
                ))
            } else {
                Ok(())
            }
        };
        match &self.bord {
            Bord::Droit => {}
            Bord::Arrondi { rayon } => borne("rayon des coins", *rayon, 1)?,
            Bord::Dechire {
                cotes,
                profondeur,
                pas,
                ..
            } => {
                if cotes.is_empty() {
                    return Err(
                        "bord déchiré sans côté : il faut en nommer un au moins, ou un bord \
                         droit"
                            .into(),
                    );
                }
                for (i, cote) in cotes.iter().enumerate() {
                    if cotes[..i].contains(cote) {
                        return Err(format!(
                            "bord déchiré : le côté {} est nommé deux fois",
                            cote.nom()
                        ));
                    }
                }
                borne("profondeur de la déchirure", *profondeur, 1)?;
                borne("pas de la déchirure", *pas, 2)?;
            }
        }
        if let Some(bordure) = &self.bordure {
            borne("épaisseur de la bordure", bordure.epaisseur, 1)?;
            if bordure.relief.is_some() && matches!(self.bord, Bord::Dechire { .. }) {
                return Err(
                    "une bordure en relief suit un bord droit ou arrondi, pas un bord déchiré"
                        .into(),
                );
            }
        }
        if let Some(ombre) = &self.ombre {
            borne("flou de l'ombre", ombre.flou, 0)?;
            for d in ombre.decalage {
                if d.unsigned_abs() > MESURE_MAX_CADRE {
                    return Err(format!(
                        "décalage de l'ombre {d} : attendu d'au plus {MESURE_MAX_CADRE} pixels \
                         dans un sens ou dans l'autre"
                    ));
                }
            }
            if ombre.couleur.a == 0 {
                return Err(format!(
                    "ombre de couleur {} entièrement transparente : elle ne dessinerait rien",
                    ombre.couleur
                ));
            }
        }
        borne("marge", self.marge, 0)?;
        if let Some(degrade) = &self.degrade {
            if self.fond.is_some() {
                return Err(
                    "un fond uni et un dégradé : le fond est l'un ou l'autre, pas les deux".into(),
                );
            }
            let n = degrade.couleurs.len();
            if !(COULEURS_MIN_DEGRADE..=COULEURS_MAX_DEGRADE).contains(&n) {
                return Err(format!(
                    "dégradé de {n} couleur(s) : il en faut de {COULEURS_MIN_DEGRADE} à \
                     {COULEURS_MAX_DEGRADE}"
                ));
            }
        }
        if self.bord.est_droit()
            && self.bordure.is_none()
            && self.ombre.is_none()
            && self.marge == 0
            && self.fond.is_none()
            && self.degrade.is_none()
        {
            return Err("cadre vide : il ne changerait rien à l'image".into());
        }
        let (l, h) = self.taille(largeur, hauteur);
        if l * h > PIXELS_MAX {
            return Err(format!(
                "l'image encadrée ferait {l} × {h} pixels : c'est plus que ce que l'outil rend"
            ));
        }
        Ok(())
    }
}

// --- Le rendu ----------------------------------------------------------------------------

/// Ce qu'un cadre pose autour d'une image d'une taille donnée, sans rien savoir d'elle : le
/// fond, l'ombre et la bordure déjà peints, et ce que la forme du bord garde de chacun de ses
/// pixels. C'est la part coûteuse du cadre — l'ombre s'estompe sur toute l'image encadrée —,
/// et elle ne dépend que du cadre et de la taille : l'éditeur la garde d'un rendu à l'autre
/// tant que le cadre ne change pas (`OrigineChargee`).
pub(crate) struct Entour {
    emprise: Emprise,
    largeur: u32,
    hauteur: u32,
    /// L'image encadrée sans l'image, prémultipliée : ce sur quoi l'image se pose.
    toile: Vec<[u8; 4]>,
    /// La même, en octets non prémultipliés : ce qui sort tel quel autour de l'image.
    apparence: Vec<u8>,
    /// Pour chaque pixel de l'image, la part que le bord en garde, sur 255.
    garde: Vec<u8>,
}

impl Entour {
    pub(crate) fn preparer(cadre: &Cadre, largeur: u32, hauteur: u32) -> Result<Entour, Erreur> {
        cadre
            .valider(largeur, hauteur)
            .map_err(|raison| Erreur::DocumentInvalide(format!("cadre : {raison}")))?;
        let emprise = cadre.emprise(largeur, hauteur);
        let (l, h) = (emprise.largeur, emprise.hauteur);
        let trop_grande = || Erreur::Image(format!("image encadrée de {l} × {h} : trop grande"));
        let forme = Forme::de(cadre, largeur, hauteur, emprise);
        let chemin = forme.chemin().ok_or_else(trop_grande)?;
        let b = cadre.epaisseur_de_bordure();
        // La bordure : un trait centré sur le bord, deux fois plus épais qu'elle, dont l'image
        // recouvre ensuite la moitié intérieure. Une déchirure a des angles aigus, qu'un
        // raccord en onglet prolongerait en pointes : ses raccords sont ronds.
        let bande = (b > 0)
            .then(|| {
                chemin.stroke(
                    &Stroke {
                        width: 2.0 * b as f32,
                        line_cap: LineCap::Butt,
                        line_join: match forme {
                            Forme::Dechire(_) => LineJoin::Round,
                            _ => LineJoin::Miter,
                        },
                        ..Stroke::default()
                    },
                    1.0,
                )
            })
            .flatten();

        // La toile est prémultipliée, comme celle des annotations.
        let mut toile = match &cadre.degrade {
            Some(degrade) => peindre_le_degrade(degrade, l, h),
            None => vec![cadre.fond.map_or([0; 4], premultiplier); l as usize * h as usize],
        };

        if let Some(ombre) = cadre.ombre {
            let mut silhouette = Mask::new(l, h).ok_or_else(trop_grande)?;
            let decale =
                Transform::from_translate(ombre.decalage[0] as f32, ombre.decalage[1] as f32);
            silhouette.fill_path(&chemin, FillRule::Winding, true, decale);
            if let Some(bande) = &bande {
                silhouette.fill_path(bande, FillRule::Winding, true, decale);
            }
            let couverture = flouter(silhouette.take(), l, h, ombre.flou);
            let couleur = premultiplier(ombre.couleur);
            for (pixel, k) in toile.iter_mut().zip(couverture) {
                if k > 0 {
                    *pixel = sur(*pixel, attenuer(couleur, k));
                }
            }
        }

        if let (Some(bordure), Some(bande)) = (cadre.bordure, &bande) {
            let mut masque = Mask::new(l, h).ok_or_else(trop_grande)?;
            masque.fill_path(bande, FillRule::Winding, true, Transform::identity());
            let plate = premultiplier(bordure.couleur);
            for (i, k) in masque.data().iter().enumerate() {
                if *k == 0 {
                    continue;
                }
                let couleur = match bordure.relief {
                    None => plate,
                    Some(relief) => {
                        let (x, y) = (i as u32 % l, i as u32 / l);
                        premultiplier(eclairer(
                            bordure.couleur,
                            lumiere(&forme, emprise, largeur, hauteur, x, y, relief),
                        ))
                    }
                };
                toile[i] = sur(toile[i], attenuer(couleur, *k));
            }
        }

        // Ce que le bord garde de l'image, mesuré dans le repère de l'image.
        let mut garde = Mask::new(largeur, hauteur).ok_or_else(trop_grande)?;
        garde.fill_path(
            &chemin,
            FillRule::Winding,
            true,
            Transform::from_translate(-(emprise.x as f32), -(emprise.y as f32)),
        );
        let apparence = toile.iter().flat_map(|p| demultiplier(*p)).collect();
        Ok(Entour {
            emprise,
            largeur,
            hauteur,
            toile,
            apparence,
            garde: garde.take(),
        })
    }

    /// Pose l'image dans son cadre : recopiée là où le bord la garde, jamais lue pour autre
    /// chose.
    pub(crate) fn poser(&self, image: &ImageRvba) -> Result<ImageRvba, Erreur> {
        let (largeur, hauteur) = (self.largeur, self.hauteur);
        if (image.largeur(), image.hauteur()) != (largeur, hauteur) {
            return Err(Erreur::Image(format!(
                "cadre préparé pour une image de {largeur} × {hauteur}, posé sur une image de \
                 {} × {}",
                image.largeur(),
                image.hauteur()
            )));
        }
        let Emprise {
            largeur: l,
            x: ex,
            y: ey,
            ..
        } = self.emprise;
        let (l, w, ex, ey) = (l as usize, largeur as usize, ex as usize, ey as usize);
        let source = image.octets().as_chunks::<4>().0;
        // Autour de l'image, le cadre tel quel ; dans l'image, chaque pixel posé sur lui.
        let mut sortie = self.apparence.clone();
        for (r, (rangee, garde)) in source
            .chunks_exact(w)
            .zip(self.garde.chunks_exact(w))
            .enumerate()
        {
            let debut = (ey + r) * l + ex;
            let dessous = &self.toile[debut..debut + w];
            let ligne = sortie[debut * 4..(debut + w) * 4].as_chunks_mut::<4>().0;
            for (((pixel, k), dessous), sorti) in rangee.iter().zip(garde).zip(dessous).zip(ligne) {
                *sorti = match (*k, pixel[3]) {
                    (0, _) => continue,
                    // Le cas de presque tous les pixels d'une capture : opaque, entièrement
                    // gardé.
                    (255, 255) => *pixel,
                    (k, _) => {
                        let pose = sur(*dessous, attenuer(premultiplier_px(*pixel), k));
                        // Un pixel que rien n'a mêlé à autre chose reprend ses octets exacts,
                        // comme dans le rendu des annotations : l'aller-retour arrondirait un
                        // pixel translucide.
                        if pose == premultiplier_px(*pixel) {
                            *pixel
                        } else {
                            demultiplier(pose)
                        }
                    }
                };
            }
        }
        ImageRvba::new(self.emprise.largeur, self.emprise.hauteur, sortie)
    }
}

/// La forme du bord, posée dans l'image encadrée.
enum Forme {
    Droit(tiny_skia::Rect),
    Arrondi(tiny_skia::Rect, f32),
    Dechire(Vec<(f32, f32)>),
}

impl Forme {
    fn de(cadre: &Cadre, largeur: u32, hauteur: u32, emprise: Emprise) -> Forme {
        let (x, y) = (emprise.x as f32, emprise.y as f32);
        let (l, h) = (largeur as f32, hauteur as f32);
        let rect = tiny_skia::Rect::from_xywh(x, y, l, h).expect("une image a des pixels");
        match &cadre.bord {
            Bord::Droit => Forme::Droit(rect),
            Bord::Arrondi { rayon } => {
                let r = (*rayon).min(largeur / 2).min(hauteur / 2);
                if r == 0 {
                    Forme::Droit(rect)
                } else {
                    Forme::Arrondi(rect, r as f32)
                }
            }
            Bord::Dechire {
                cotes,
                profondeur,
                pas,
                graine,
            } => Forme::Dechire(dechirure(
                cotes,
                *profondeur,
                *pas,
                *graine,
                largeur,
                hauteur,
                x,
                y,
            )),
        }
    }

    fn chemin(&self) -> Option<Path> {
        match self {
            Forme::Droit(rect) => Some(PathBuilder::from_rect(*rect)),
            Forme::Arrondi(rect, r) => rectangle_arrondi(*rect, *r),
            Forme::Dechire(points) => {
                let mut chemin = PathBuilder::new();
                let (premier, suite) = points.split_first()?;
                chemin.move_to(premier.0, premier.1);
                for p in suite {
                    chemin.line_to(p.0, p.1);
                }
                chemin.close();
                chemin.finish()
            }
        }
    }
}

/// Un rectangle aux coins arrondis de rayon `r`, chaque quart de cercle approché par une
/// courbe de Bézier cubique.
pub(crate) fn rectangle_arrondi(rect: tiny_skia::Rect, r: f32) -> Option<Path> {
    // 4/3 (√2 − 1) : la poignée qui approche le mieux un quart de cercle.
    const K: f32 = 0.552_284_8;
    let c = r * K;
    let (x0, y0, x1, y1) = (rect.left(), rect.top(), rect.right(), rect.bottom());
    let mut p = PathBuilder::new();
    p.move_to(x0 + r, y0);
    p.line_to(x1 - r, y0);
    p.cubic_to(x1 - r + c, y0, x1, y0 + r - c, x1, y0 + r);
    p.line_to(x1, y1 - r);
    p.cubic_to(x1, y1 - r + c, x1 - r + c, y1, x1 - r, y1);
    p.line_to(x0 + r, y1);
    p.cubic_to(x0 + r - c, y1, x0, y1 - r + c, x0, y1 - r);
    p.line_to(x0, y0 + r);
    p.cubic_to(x0, y0 + r - c, x0 + r - c, y0, x0 + r, y0);
    p.close();
    p.finish()
}

/// Un nombre de [0, 1), tiré de la graine pour le `k`-ième point d'un côté. Les 24 bits
/// gardés tiennent exactement dans un `f32`.
fn hasard(graine: u32, cote: Cote, k: u32, quoi: u64) -> f32 {
    let indice = Cote::TOUS.iter().position(|c| *c == cote).unwrap_or(0) as u64;
    let tirage = melanger(
        melanger(u64::from(graine).wrapping_add(PAS)) ^ (indice << 40 | quoi << 32 | u64::from(k)),
    );
    (tirage >> 40) as f32 / (1u32 << 24) as f32
}

/// Le contour d'une image déchirée, dans le sens des aiguilles d'une montre depuis le coin
/// haut gauche. Chaque côté est une suite de points, à `(position, profondeur)` : la
/// profondeur, vers l'intérieur, est nulle le long d'un côté droit. Deux côtés déchirés qui
/// se rencontrent emportent leur coin.
#[allow(clippy::too_many_arguments)]
fn dechirure(
    cotes: &[Cote],
    profondeur: u32,
    pas: u32,
    graine: u32,
    largeur: u32,
    hauteur: u32,
    x: f32,
    y: f32,
) -> Vec<(f32, f32)> {
    // Au plus le tiers du petit côté : deux déchirures opposées ne se croisent jamais.
    let p = profondeur.min(largeur.min(hauteur) / 3) as f32;
    let pas = pas as f32;
    let suite = |cote: Cote, longueur: f32| -> Vec<(f32, f32)> {
        if !cotes.contains(&cote) || p <= 0.0 {
            return vec![(0.0, 0.0), (longueur, 0.0)];
        }
        let mut points = Vec::new();
        let mut s = 0.0_f32;
        let mut k = 0;
        loop {
            // Une dent sur deux mord profond, l'autre effleure : c'est ce qui fait la
            // déchirure plutôt qu'une ondulation.
            let u = hasard(graine, cote, k, 0);
            let d = if k % 2 == 1 {
                p * (0.55 + 0.45 * u)
            } else {
                p * (0.05 + 0.30 * u)
            };
            points.push((s.min(longueur), d));
            if s >= longueur {
                break;
            }
            s += pas * (0.5 + hasard(graine, cote, k, 1));
            k += 1;
        }
        points
    };
    let (l, h) = (largeur as f32, hauteur as f32);
    let mut contour = Vec::new();
    contour.extend(
        suite(Cote::Haut, l)
            .into_iter()
            .map(|(s, d)| (x + s, y + d)),
    );
    contour.extend(
        suite(Cote::Droite, h)
            .into_iter()
            .map(|(s, d)| (x + l - d, y + s)),
    );
    contour.extend(
        suite(Cote::Bas, l)
            .into_iter()
            .map(|(s, d)| (x + l - s, y + h - d)),
    );
    contour.extend(
        suite(Cote::Gauche, h)
            .into_iter()
            .map(|(s, d)| (x + d, y + h - s)),
    );
    contour
}

/// L'éclairage d'un pixel de la bordure en relief, de −1 (dans l'ombre) à 1 (dans la
/// lumière), la lumière venant d'en haut à gauche. Il suit la normale au bord de l'image :
/// le long d'un côté droit, elle est perpendiculaire au côté — les coins vifs se partagent
/// en onglet —, et autour d'un coin arrondi elle tourne avec lui.
fn lumiere(
    forme: &Forme,
    emprise: Emprise,
    largeur: u32,
    hauteur: u32,
    x: u32,
    y: u32,
    relief: Relief,
) -> f32 {
    let r = match forme {
        Forme::Arrondi(_, r) => *r,
        _ => 0.0,
    };
    let (x0, y0) = (emprise.x as f32, emprise.y as f32);
    let (x1, y1) = (x0 + largeur as f32, y0 + hauteur as f32);
    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
    let vx = px - px.clamp(x0 + r, x1 - r);
    let vy = py - py.clamp(y0 + r, y1 - r);
    let (nx, ny) = if r > 0.0 {
        let n = (vx * vx + vy * vy).sqrt();
        if n > 0.0 {
            (vx / n, vy / n)
        } else {
            (0.0, 0.0)
        }
    } else if vx.abs() >= vy.abs() {
        (vx.signum(), 0.0)
    } else {
        (0.0, vy.signum())
    };
    // La lumière vient de (−1, −1)/√2 : un côté haut ou gauche reçoit 1/√2, un coin arrondi
    // haut gauche 1.
    let eclairage = -(nx + ny) * std::f32::consts::FRAC_1_SQRT_2;
    match relief {
        Relief::Saillant => eclairage,
        Relief::Creux => -eclairage,
    }
}

/// La couleur d'une bordure sous un éclairage de −1 à 1 : vers le blanc dans la lumière,
/// vers le noir dans l'ombre.
fn eclairer(couleur: Couleur, eclairage: f32) -> Couleur {
    let canal = |c: u8| {
        let c = f32::from(c);
        let v = if eclairage >= 0.0 {
            c + (255.0 - c) * 0.6 * eclairage
        } else {
            c * (1.0 + 0.55 * eclairage)
        };
        v.round().clamp(0.0, 255.0) as u8
    };
    Couleur {
        r: canal(couleur.r),
        v: canal(couleur.v),
        b: canal(couleur.b),
        a: couleur.a,
    }
}

// --- Le dégradé, en entiers -------------------------------------------------------------

/// La matrice de Bayer 8 × 8 : l'ordre dans lequel les pixels d'un carré de 64 franchissent
/// un seuil. Un dégradé étalé sur mille pixels entre deux couleurs voisines n'a que quelques
/// teintes à donner : sans trame, il se voit en bandes.
const BAYER: [[u8; 8]; 8] = [
    [0, 32, 8, 40, 2, 34, 10, 42],
    [48, 16, 56, 24, 50, 18, 58, 26],
    [12, 44, 4, 36, 14, 46, 6, 38],
    [60, 28, 52, 20, 62, 30, 54, 22],
    [3, 35, 11, 43, 1, 33, 9, 41],
    [51, 19, 59, 27, 49, 17, 57, 25],
    [15, 47, 7, 39, 13, 45, 5, 37],
    [63, 31, 55, 23, 61, 29, 53, 21],
];

/// Le dégradé d'une image de `largeur` × `hauteur`, prémultiplié. Chaque pixel prend sa place
/// le long du sens, `n / d`, en entiers ; ses couleurs se mêlent en composantes non
/// prémultipliées, et l'arrondi de chacune se fait par la trame de Bayer : la même image sur
/// toutes les machines, sans bandes.
pub(crate) fn peindre_le_degrade(degrade: &Degrade, largeur: u32, hauteur: u32) -> Vec<[u8; 4]> {
    let (l, h) = (u64::from(largeur), u64::from(hauteur));
    let (ax, ay) = (l.saturating_sub(1), h.saturating_sub(1));
    let d = match degrade.sens {
        Sens::Bas => ay,
        Sens::Droite => ax,
        Sens::BasDroite | Sens::HautDroite => ax + ay,
    }
    .max(1);
    let couleurs = &degrade.couleurs;
    let segments = (couleurs.len().max(2) - 1) as u64;
    let mut toile = Vec::with_capacity((l * h) as usize);
    for y in 0..h {
        for x in 0..l {
            let n = match degrade.sens {
                Sens::Bas => y,
                Sens::Droite => x,
                Sens::BasDroite => x + y,
                Sens::HautDroite => x + (ay - y),
            };
            // La place sur l'ensemble des segments : `k` le segment, `reste / d` la place
            // dans celui-ci.
            let place = n * segments;
            let k = (place / d).min(segments - 1);
            let reste = place - k * d;
            let (a, b) = (couleurs[k as usize], couleurs[k as usize + 1]);
            let seuil = u64::from(BAYER[(y % 8) as usize][(x % 8) as usize]);
            let melange = |ca: u8, cb: u8| -> u8 {
                // ca + (cb − ca) × reste / d, écrit sans négatif : ca × (d − reste) + cb × reste.
                let v = u64::from(ca) * (d - reste) + u64::from(cb) * reste;
                let (q, r) = (v / d, v % d);
                // Le reste décide, à la trame, si le pixel passe à la teinte suivante :
                // r / d > (seuil + ½) / 64.
                let monte = 128 * r > (2 * seuil + 1) * d;
                (q + u64::from(monte)).min(255) as u8
            };
            toile.push(premultiplier(Couleur {
                r: melange(a.r, b.r),
                v: melange(a.v, b.v),
                b: melange(a.b, b.b),
                a: melange(a.a, b.a),
            }));
        }
    }
    toile
}

// --- La composition, en entiers ----------------------------------------------------------

fn demultiplier(p: [u8; 4]) -> [u8; 4] {
    match p[3] {
        255 => p,
        0 => [0; 4],
        _ => {
            let c = PremultipliedColorU8::from_rgba(p[0], p[1], p[2], p[3])
                .expect("la composition garde chaque composante sous l'opacité")
                .demultiply();
            [c.red(), c.green(), c.blue(), c.alpha()]
        }
    }
}

fn premultiplier(c: Couleur) -> [u8; 4] {
    premultiplier_px([c.r, c.v, c.b, c.a])
}

fn premultiplier_px(p: [u8; 4]) -> [u8; 4] {
    if p[3] == 255 {
        return p;
    }
    let c = ColorU8::from_rgba(p[0], p[1], p[2], p[3]).premultiply();
    [c.red(), c.green(), c.blue(), c.alpha()]
}

/// `x / 255`, arrondi au plus proche, exact pour tout `x` d'au plus 255 × 255.
fn div255(x: u32) -> u32 {
    let x = x + 128;
    (x + (x >> 8)) >> 8
}

/// Un pixel prémultiplié, ramené à la couverture `k` sur 255.
fn attenuer(p: [u8; 4], k: u8) -> [u8; 4] {
    p.map(|c| div255(u32::from(c) * u32::from(k)) as u8)
}

/// `dessus` posé sur `dessous`, prémultipliés tous deux. Un dessus opaque remplace le
/// dessous à l'octet près.
fn sur(dessous: [u8; 4], dessus: [u8; 4]) -> [u8; 4] {
    let reste = 255 - u32::from(dessus[3]);
    std::array::from_fn(|i| (u32::from(dessus[i]) + div255(u32::from(dessous[i]) * reste)) as u8)
}

/// Estompe une couverture sur `flou` pixels : trois passes d'une moyenne glissante dans
/// chaque sens, dont les rayons font ensemble `flou` — ce qui approche une gaussienne, en
/// entiers. Hors de l'image, la couverture est nulle.
pub(crate) fn flouter(mut couverture: Vec<u8>, largeur: u32, hauteur: u32, flou: u32) -> Vec<u8> {
    let rayons = [
        flou / 3 + u32::from(!flou.is_multiple_of(3)),
        flou / 3 + u32::from(flou % 3 > 1),
        flou / 3,
    ];
    let (l, h) = (largeur as usize, hauteur as usize);
    let mut tampon = vec![0u8; couverture.len()];
    for r in rayons.into_iter().filter(|r| *r > 0) {
        let (d, r) = (2 * r + 1, r as usize);
        // Les rangées : une somme qui glisse le long de chacune.
        for y in 0..h {
            let ligne = &couverture[y * l..(y + 1) * l];
            let sortie = &mut tampon[y * l..(y + 1) * l];
            let mut somme: u32 = ligne[..r.min(l)].iter().map(|v| u32::from(*v)).sum();
            for x in 0..l {
                if x + r < l {
                    somme += u32::from(ligne[x + r]);
                }
                sortie[x] = ((somme + d / 2) / d) as u8;
                if x >= r {
                    somme -= u32::from(ligne[x - r]);
                }
            }
        }
        std::mem::swap(&mut couverture, &mut tampon);
        // Les colonnes : une somme par colonne, qui descend rangée par rangée.
        let mut sommes = vec![0u32; l];
        for ligne in couverture.chunks_exact(l).take(r) {
            for (s, v) in sommes.iter_mut().zip(ligne) {
                *s += u32::from(*v);
            }
        }
        for y in 0..h {
            if y + r < h {
                let entree = &couverture[(y + r) * l..(y + r + 1) * l];
                for (s, v) in sommes.iter_mut().zip(entree) {
                    *s += u32::from(*v);
                }
            }
            for (sortie, s) in tampon[y * l..(y + 1) * l].iter_mut().zip(&sommes) {
                *sortie = ((s + d / 2) / d) as u8;
            }
            if y >= r {
                let sortante = &couverture[(y - r) * l..(y - r + 1) * l];
                for (s, v) in sommes.iter_mut().zip(sortante) {
                    *s -= u32::from(*v);
                }
            }
        }
        std::mem::swap(&mut couverture, &mut tampon);
    }
    couverture
}

#[cfg(test)]
mod tests {
    use super::*;

    fn degrade(couleurs: &[Couleur], sens: Sens) -> Degrade {
        Degrade {
            couleurs: couleurs.to_vec(),
            sens,
        }
    }

    /// Chaque bout d'un dégradé a sa couleur exacte, et chaque segment passe par la suivante
    /// à sa place.
    #[test]
    fn un_degrade_part_de_sa_premiere_couleur_et_finit_sur_la_derniere() {
        let (noir, blanc) = (Couleur::opaque(0, 0, 0), Couleur::opaque(255, 255, 255));
        let rouge = Couleur::opaque(255, 0, 0);
        let (l, h) = (101u32, 7u32);
        let toile = peindre_le_degrade(&degrade(&[noir, rouge, blanc], Sens::Droite), l, h);
        let px = |x: u32, y: u32| toile[(y * l + x) as usize];
        for y in 0..h {
            assert_eq!(px(0, y), [0, 0, 0, 255]);
            assert_eq!(px(50, y), [255, 0, 0, 255]);
            assert_eq!(px(100, y), [255, 255, 255, 255]);
        }
        let diagonale = peindre_le_degrade(&degrade(&[noir, blanc], Sens::HautDroite), 20, 10);
        assert_eq!(diagonale[9 * 20], [0, 0, 0, 255], "coin bas gauche");
        assert_eq!(diagonale[19], [255, 255, 255, 255], "coin haut droit");
    }

    /// Entre deux couleurs voisines étalées sur beaucoup de pixels, la trame mêle les deux
    /// teintes les plus proches : la moyenne d'une colonne de 8 pixels tombe là où le dégradé
    /// l'attend, et les teintes ne vont jamais au-delà des deux voisines.
    #[test]
    fn la_trame_d_un_degrade_lent_garde_sa_moyenne_sans_bandes() {
        let (a, b) = (
            Couleur::opaque(100, 100, 100),
            Couleur::opaque(104, 104, 104),
        );
        let (l, h) = (401u32, 8u32);
        let toile = peindre_le_degrade(&degrade(&[a, b], Sens::Droite), l, h);
        for x in [37u32, 100, 163, 250, 333] {
            let attendu = 100.0 + 4.0 * x as f32 / 400.0;
            let colonne: Vec<u8> = (0..h).map(|y| toile[(y * l + x) as usize][0]).collect();
            let moyenne = colonne.iter().map(|v| f32::from(*v)).sum::<f32>() / h as f32;
            assert!(
                (moyenne - attendu).abs() < 0.3,
                "x = {x} : {colonne:?}, attendu {attendu}"
            );
            let plancher = attendu.floor() as u8;
            assert!(
                colonne.iter().all(|v| *v == plancher || *v == plancher + 1),
                "x = {x} : {colonne:?}"
            );
        }
    }

    /// Pose le cadre autour d'une image, d'un trait.
    fn encadrer(image: &ImageRvba, cadre: &Cadre) -> Result<ImageRvba, Erreur> {
        Entour::preparer(cadre, image.largeur(), image.hauteur())?.poser(image)
    }
    use crate::{
        Annotation, Document, FORMAT, GenreMasque, Origine, RectPx, ZoneMasque, empreinte_sha256,
        rendu,
    };

    const ROUGE: Couleur = Couleur::opaque(255, 0, 0);
    const GRIS: Couleur = Couleur::opaque(128, 128, 128);
    const TRANSPARENT: [u8; 4] = [0, 0, 0, 0];

    /// Une image dont chaque pixel diffère de ses voisins, opaque.
    fn bruit(largeur: u32, hauteur: u32, sel: u32) -> ImageRvba {
        let mut octets = Vec::new();
        for i in 0..largeur * hauteur {
            let v = melanger(u64::from(i) << 32 | u64::from(sel));
            octets.extend_from_slice(&[v as u8, (v >> 8) as u8, (v >> 16) as u8, 255]);
        }
        ImageRvba::new(largeur, hauteur, octets).unwrap()
    }

    fn bordure(couleur: Couleur, epaisseur: u32, relief: Option<Relief>) -> Option<Bordure> {
        Some(Bordure {
            couleur,
            epaisseur,
            relief,
        })
    }

    fn ombre(flou: u32, dx: i32, dy: i32) -> Option<Ombre> {
        Some(Ombre {
            couleur: Couleur {
                r: 0,
                v: 0,
                b: 0,
                a: 128,
            },
            flou,
            decalage: [dx, dy],
        })
    }

    fn dechire(cotes: &[Cote], graine: u32) -> Bord {
        Bord::Dechire {
            cotes: cotes.to_vec(),
            profondeur: 6,
            pas: 5,
            graine,
        }
    }

    /// L'image d'origine se retrouve, pixel pour pixel, à sa place dans l'image encadrée.
    fn intacte(image: &ImageRvba, sortie: &ImageRvba, emprise: Emprise) {
        for y in 0..image.hauteur() {
            for x in 0..image.largeur() {
                assert_eq!(
                    sortie.pixel(emprise.x + x, emprise.y + y),
                    image.pixel(x, y),
                    "pixel ({x}, {y}) de l'image"
                );
            }
        }
    }

    #[test]
    fn l_emprise_ajoute_bordure_et_marge_et_s_elargit_ou_l_ombre_deborde() {
        let cadre = Cadre {
            bordure: bordure(GRIS, 3, None),
            marge: 10,
            ..Cadre::default()
        };
        assert_eq!(
            cadre.emprise(100, 50),
            Emprise {
                largeur: 126,
                hauteur: 76,
                x: 13,
                y: 13
            }
        );
        // Une ombre portée vers le bas, estompée sur 16 pixels : 16 − 4 au-dessus, moins
        // que la marge ; 16 + 4 au-dessous, plus qu'elle.
        let cadre = Cadre {
            ombre: ombre(16, 0, 4),
            marge: 14,
            ..Cadre::default()
        };
        assert_eq!(
            cadre.emprise(100, 50),
            Emprise {
                largeur: 100 + 16 + 16,
                hauteur: 14 + 50 + 20,
                x: 16,
                y: 14
            }
        );
    }

    #[test]
    fn une_bordure_entoure_l_image_sans_en_rien_couvrir() {
        let image = bruit(20, 12, 1);
        let cadre = Cadre {
            bordure: bordure(ROUGE, 3, None),
            ..Cadre::default()
        };
        let sortie = encadrer(&image, &cadre).unwrap();
        let emprise = cadre.emprise(20, 12);
        assert_eq!((sortie.largeur(), sortie.hauteur()), (26, 18));
        intacte(&image, &sortie, emprise);
        for (x, y) in [(0, 0), (2, 2), (25, 17), (13, 0), (0, 9), (25, 9), (13, 17)] {
            assert_eq!(sortie.pixel(x, y), [255, 0, 0, 255], "pixel ({x}, {y})");
        }
    }

    #[test]
    fn la_marge_prend_le_fond_ou_reste_transparente() {
        let image = bruit(10, 6, 2);
        let transparente = Cadre {
            marge: 4,
            ..Cadre::default()
        };
        let sortie = encadrer(&image, &transparente).unwrap();
        assert_eq!((sortie.largeur(), sortie.hauteur()), (18, 14));
        intacte(&image, &sortie, transparente.emprise(10, 6));
        assert_eq!(sortie.pixel(0, 0), TRANSPARENT);
        assert_eq!(sortie.pixel(17, 13), TRANSPARENT);

        let blanche = Cadre {
            fond: Some(Couleur::opaque(255, 255, 255)),
            ..transparente
        };
        let sortie = encadrer(&image, &blanche).unwrap();
        intacte(&image, &sortie, blanche.emprise(10, 6));
        assert_eq!(sortie.pixel(0, 0), [255, 255, 255, 255]);
    }

    /// Le fond comble ce qui est transparent dans l'image : il est dessous.
    #[test]
    fn le_fond_passe_sous_les_pixels_transparents_de_l_image() {
        let image = ImageRvba::new(2, 1, vec![9, 9, 9, 255, 0, 0, 0, 0]).unwrap();
        let cadre = Cadre {
            fond: Some(Couleur::opaque(0, 0, 255)),
            ..Cadre::default()
        };
        let sortie = encadrer(&image, &cadre).unwrap();
        assert_eq!(sortie.pixel(0, 0), [9, 9, 9, 255]);
        assert_eq!(sortie.pixel(1, 0), [0, 0, 255, 255]);
    }

    #[test]
    fn l_ombre_tombe_du_cote_de_son_decalage_et_s_estompe() {
        let image = bruit(30, 20, 3);
        let cadre = Cadre {
            ombre: ombre(8, 4, 6),
            ..Cadre::default()
        };
        let emprise = cadre.emprise(30, 20);
        let sortie = encadrer(&image, &cadre).unwrap();
        intacte(&image, &sortie, emprise);
        let opacite = |x: u32, y: u32| sortie.pixel(x, y)[3];
        let (bas, droite) = (emprise.y + 20, emprise.x + 30);
        // Sous l'image, l'ombre ; au-dessus, presque rien.
        assert!(
            opacite(emprise.x + 15, bas + 2) > 40,
            "{}",
            opacite(emprise.x + 15, bas + 2)
        );
        assert!(opacite(droite + 2, emprise.y + 10) > 40);
        assert!(
            opacite(emprise.x + 15, 0) <= 2,
            "{}",
            opacite(emprise.x + 15, 0)
        );
        // Elle s'estompe en s'éloignant, et ne dépasse jamais l'opacité de sa couleur.
        assert!(opacite(emprise.x + 15, bas + 2) > opacite(emprise.x + 15, bas + 9));
        assert!(
            sortie
                .octets()
                .chunks(4)
                .all(|p| p[3] == 255 || p[3] <= 128)
        );
        // Elle est noire : la couleur, pas l'image, la teinte.
        let p = sortie.pixel(emprise.x + 15, bas + 2);
        assert_eq!(&p[..3], &[0, 0, 0]);
    }

    /// Le cadre ne lit rien de l'image : deux images différentes, de même taille, ont le même
    /// cadre au pixel près — bordure, ombre, relief, fond.
    #[test]
    fn le_cadre_ne_depend_pas_de_ce_que_montre_l_image() {
        for bord in [Bord::Droit, Bord::Arrondi { rayon: 5 }] {
            let cadre = Cadre {
                bord,
                bordure: bordure(GRIS, 3, Some(Relief::Saillant)),
                ombre: ombre(6, 2, 3),
                marge: 4,
                fond: Some(Couleur::opaque(250, 240, 230)),
                degrade: None,
            };
            let (a, b) = (bruit(24, 16, 4), bruit(24, 16, 5));
            let (sa, sb) = (encadrer(&a, &cadre).unwrap(), encadrer(&b, &cadre).unwrap());
            let e = cadre.emprise(24, 16);
            let dans =
                |x: u32, y: u32| (e.x..e.x + 24).contains(&x) && (e.y..e.y + 16).contains(&y);
            for y in 0..sa.hauteur() {
                for x in 0..sa.largeur() {
                    if !dans(x, y) {
                        assert_eq!(sa.pixel(x, y), sb.pixel(x, y), "pixel ({x}, {y})");
                    }
                }
            }
        }
    }

    fn document(image: &ImageRvba, annotations: Vec<Annotation>, cadre: Cadre) -> Document {
        Document {
            format: FORMAT.into(),
            origine: Origine {
                fichier: "origine.png".into(),
                sha256: "0".repeat(64),
                largeur: image.largeur(),
                hauteur: image.hauteur(),
            },
            provenance: None,
            annotations,
            cadre: Some(cadre),
            rognage: None,
            illustration: None,
            cotes: vec![],
            objets: Default::default(),
            reperes: None,
        }
    }

    /// La garde du masque, cadre compris (spécification, § 5.3) : deux images qui ne
    /// diffèrent que sous un masque donnent la même image encadrée, à l'octet — y compris
    /// quand le masque touche le bord que l'ombre, la bordure ou la déchirure suivent.
    #[test]
    fn ce_qui_est_sous_un_masque_n_atteint_pas_le_cadre() {
        let une = bruit(40, 30, 6);
        let mut autre = une.octets().to_vec();
        let secret = bruit(40, 30, 7);
        for y in 20..30u32 {
            for x in 0..40u32 {
                let i = ((y * 40 + x) * 4) as usize;
                autre[i..i + 4].copy_from_slice(&secret.pixel(x, y));
                autre[i + 3] = (x * 5 + y) as u8;
            }
        }
        let autre = ImageRvba::new(40, 30, autre).unwrap();
        let masque = Annotation::Masque {
            zone: ZoneMasque::Rectangle(RectPx {
                x: 0,
                y: 20,
                largeur: 40,
                hauteur: 10,
            }),
            motif: GenreMasque::Mosaique {
                couleur: GRIS,
                grain: 3,
                graine: 1,
            },
        };
        for bord in [
            Bord::Droit,
            Bord::Arrondi { rayon: 8 },
            dechire(&[Cote::Bas, Cote::Gauche], 3),
        ] {
            let cadre = Cadre {
                bord,
                bordure: bordure(GRIS, 2, None),
                ombre: ombre(5, 0, 3),
                marge: 2,
                fond: None,
                degrade: None,
            };
            let rendre = |image: &ImageRvba| {
                rendu::rendre(&document(image, vec![masque.clone()], cadre.clone()), image).unwrap()
            };
            assert_eq!(rendre(&une), rendre(&autre));
        }
    }

    #[test]
    fn un_coin_arrondi_retire_le_coin_de_l_image_et_garde_le_reste() {
        let image = bruit(30, 20, 8);
        let cadre = Cadre {
            bord: Bord::Arrondi { rayon: 6 },
            fond: None,
            marge: 1,
            ..Cadre::default()
        };
        let e = cadre.emprise(30, 20);
        let sortie = encadrer(&image, &cadre).unwrap();
        for (x, y) in [(0, 0), (29, 0), (0, 19), (29, 19)] {
            assert_eq!(
                sortie.pixel(e.x + x, e.y + y),
                TRANSPARENT,
                "coin ({x}, {y})"
            );
        }
        for (x, y) in [(6, 0), (0, 6), (15, 10), (23, 19), (29, 13)] {
            assert_eq!(
                sortie.pixel(e.x + x, e.y + y),
                image.pixel(x, y),
                "({x}, {y})"
            );
        }
    }

    #[test]
    fn un_rayon_trop_grand_pour_l_image_s_y_ramene() {
        let image = bruit(10, 6, 9);
        let grand = Cadre {
            bord: Bord::Arrondi { rayon: 500 },
            marge: 1,
            ..Cadre::default()
        };
        let juste = Cadre {
            bord: Bord::Arrondi { rayon: 3 },
            ..grand.clone()
        };
        assert_eq!(
            encadrer(&image, &grand).unwrap(),
            encadrer(&image, &juste).unwrap()
        );
    }

    #[test]
    fn la_dechirure_ne_coupe_que_les_cotes_nommes() {
        let image = bruit(60, 40, 10);
        let cadre = Cadre {
            bord: dechire(&[Cote::Bas], 4),
            marge: 1,
            ..Cadre::default()
        };
        let e = cadre.emprise(60, 40);
        let sortie = encadrer(&image, &cadre).unwrap();
        // Le haut et les côtés intacts, sauf au ras du bas.
        for x in 0..60 {
            assert_eq!(
                sortie.pixel(e.x + x, e.y),
                image.pixel(x, 0),
                "haut, x = {x}"
            );
        }
        for y in 0..30 {
            assert_eq!(
                sortie.pixel(e.x, e.y + y),
                image.pixel(0, y),
                "gauche, y = {y}"
            );
            assert_eq!(
                sortie.pixel(e.x + 59, e.y + y),
                image.pixel(59, y),
                "droite, y = {y}"
            );
        }
        // Le bas, mordu : des pixels emportés sur la dernière rangée, aucun plus haut que la
        // profondeur.
        let emportes = (0..60)
            .filter(|x| sortie.pixel(e.x + x, e.y + 39) == TRANSPARENT)
            .count();
        assert!(emportes > 20, "{emportes} pixels emportés sur 60");
        for x in 0..60 {
            assert_eq!(
                sortie.pixel(e.x + x, e.y + 33),
                image.pixel(x, 33),
                "x = {x}"
            );
        }
    }

    #[test]
    fn la_dechirure_ne_tient_qu_a_sa_graine() {
        let image = bruit(60, 40, 11);
        let avec = |graine| {
            encadrer(
                &image,
                &Cadre {
                    bord: dechire(&[Cote::Droite, Cote::Bas], graine),
                    marge: 1,
                    ..Cadre::default()
                },
            )
            .unwrap()
        };
        assert_eq!(avec(1), avec(1));
        assert_ne!(avec(1), avec(2));
    }

    #[test]
    fn le_relief_eclaire_le_haut_et_assombrit_le_bas() {
        let image = bruit(30, 20, 12);
        let couleur = Couleur::opaque(100, 120, 140);
        let rendu = |relief| {
            let cadre = Cadre {
                bordure: bordure(couleur, 6, Some(relief)),
                ..Cadre::default()
            };
            let sortie = encadrer(&image, &cadre).unwrap();
            intacte(&image, &sortie, cadre.emprise(30, 20));
            let somme = |p: [u8; 4]| u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2]);
            let gris = somme([couleur.r, couleur.v, couleur.b, 255]);
            (
                somme(sortie.pixel(21, 2)),  // le haut
                somme(sortie.pixel(2, 16)),  // la gauche
                somme(sortie.pixel(21, 29)), // le bas
                somme(sortie.pixel(39, 16)), // la droite
                gris,
            )
        };
        let (haut, gauche, bas, droite, gris) = rendu(Relief::Saillant);
        assert!(haut > gris && gauche > gris, "{haut} {gauche} {gris}");
        assert!(bas < gris && droite < gris, "{bas} {droite} {gris}");
        let (haut, gauche, bas, droite, gris) = rendu(Relief::Creux);
        assert!(haut < gris && gauche < gris);
        assert!(bas > gris && droite > gris);
    }

    #[test]
    fn la_composition_reste_dans_les_bornes_et_un_dessus_opaque_remplace() {
        for x in 0..=255 * 255 {
            assert_eq!(div255(x), (x + 127) / 255, "x = {x}");
        }
        assert_eq!(sur([10, 20, 30, 40], [1, 2, 3, 255]), [1, 2, 3, 255]);
        assert_eq!(sur([10, 20, 30, 40], [0, 0, 0, 0]), [10, 20, 30, 40]);
    }

    #[test]
    fn le_flou_etale_sans_deplacer_et_s_arrete_a_sa_portee() {
        let (l, h) = (21, 21);
        let mut point = vec![0u8; l * h];
        for y in 8..13 {
            for x in 8..13 {
                point[y * l + x] = 255;
            }
        }
        let flou = flouter(point.clone(), l as u32, h as u32, 6);
        // Symétrique autour du centre : rien ne glisse d'un côté.
        for y in 0..h {
            for x in 0..l {
                assert_eq!(flou[y * l + x], flou[(h - 1 - y) * l + (l - 1 - x)]);
            }
        }
        // Rien au-delà de la portée : 6 pixels autour du carré, qui commence en x = 8.
        assert!(flou[10 * l + 4] > 0);
        assert_eq!(flou[10 * l + 1], 0);
        assert_eq!(flou[10 * l], 0);
        assert!(flou[10 * l + 10] < 255 && flou[10 * l + 10] > flou[10 * l + 4]);
        assert_eq!(flouter(point.clone(), l as u32, h as u32, 0), point);
    }

    #[test]
    fn une_image_encadree_demesuree_est_refusee() {
        let cadre = Cadre {
            marge: 1000,
            ..Cadre::default()
        };
        assert!(cadre.valider(15_000, 15_000).is_err());
        assert!(cadre.valider(1_000, 1_000).is_ok());
    }

    /// Un cadre de référence, rendu au pixel près : chaque forme de bord, la bordure, son
    /// relief, l'ombre, le fond. Cette empreinte change si le dessin du cadre change — et
    /// c'est alors un changement du format, puisque les documents existants ne se rendraient
    /// plus de la même façon. Passé sous macOS ou sous Windows, ce test dit si « le même outil
    /// partout » tient pour le cadre.
    #[test]
    fn le_rendu_d_un_cadre_de_reference_est_fige() {
        let image = bruit(64, 40, 13);
        let cadres = [
            Cadre {
                bordure: bordure(Couleur::opaque(0x8e, 0x93, 0x9b), 2, None),
                ..Cadre::default()
            },
            Cadre {
                bord: Bord::Arrondi { rayon: 7 },
                ombre: ombre(12, 0, 5),
                marge: 4,
                ..Cadre::default()
            },
            Cadre {
                bord: dechire(&[Cote::Bas, Cote::Droite], 17),
                bordure: bordure(Couleur::opaque(255, 255, 255), 2, None),
                ombre: ombre(6, 2, 3),
                ..Cadre::default()
            },
            Cadre {
                bord: Bord::Arrondi { rayon: 4 },
                bordure: bordure(Couleur::opaque(0x6b, 0x4f, 0x3a), 8, Some(Relief::Saillant)),
                ..Cadre::default()
            },
            Cadre {
                bordure: bordure(Couleur::opaque(0x6b, 0x4f, 0x3a), 5, Some(Relief::Creux)),
                ombre: ombre(9, 3, 4),
                marge: 20,
                fond: Some(Couleur::opaque(0xf4, 0xf1, 0xea)),
                ..Cadre::default()
            },
        ];
        let empreintes: Vec<String> = cadres
            .iter()
            .map(|c| empreinte_sha256(encadrer(&image, c).unwrap().octets()))
            .collect();
        assert_eq!(
            empreintes,
            [
                "6e7d16ecfd272c4e42ce0d2930c39848054bf6a370c062a49ed2d4a41982e72d",
                "a61b4dbff73b9fd699d24a2afa309b24c05b31540e9261866cb54a6fd47c0a77",
                "c373aeae7f4fe7afd15ebc6cdd79931fdd4dbe2f51d19ecadde7350af3d17917",
                "0e16b755b8d339426434dd9fb696c928472df2223ba1c3158d5fc36fefef11fb",
                "e2367aa071119df834e3e1a2c7ced692fecc305a15e8f9578a4f5858b9060e81",
            ],
            "le rendu du cadre a changé"
        );
    }
}
