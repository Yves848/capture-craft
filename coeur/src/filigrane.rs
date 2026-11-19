//! Le filigrane : un texte, un logo, ou les deux, posé sur l'image aplatie quand elle sort de
//! l'outil — copiée, enregistrée (issue #21, ADR 0020).
//!
//! Il n'entre jamais dans le document : il se pose sur ce que rend [`crate::aplatir`], et
//! seulement là. L'image d'origine et les annotations ne le portent pas, et une image
//! réécrite repart toujours de l'aplatie : un filigrane ne s'empile pas sur un autre.
//!
//! Il se dessine ici, par le même moteur que les annotations (ADR 0004) : le même filigrane
//! donne les mêmes pixels sur toutes les machines, et l'aperçu des réglages montre ce que la
//! copie portera.
//!
//! Le dessin se fait en deux temps : le filigrane, opaque, sur un calque transparent, puis le
//! calque sur l'image, à l'opacité demandée. Posés directement à demi transparents, le liseré
//! et les lettres qui le recouvrent se verraient l'un à travers l'autre.

use image::imageops::{self, FilterType};
use image::{ImageBuffer, Rgba};
use serde::{Deserialize, Serialize};
use tiny_skia::{
    FillRule, FilterQuality, LineCap, LineJoin, Paint, Pixmap, PixmapPaint, Point as PointSkia,
    Stroke, Transform,
};

use crate::rendu::{depuis_toile, vers_toile};
use crate::texte::{self, Graisse, MiseEnPage};
use crate::{Couleur, Erreur, ImageRvba, Point, base64, decoder_png};

/// Ce que dit le début d'un logo écrit dans la configuration.
const PREFIXE_LOGO: &str = "data:image/png;base64,";
/// Le plus gros fichier PNG admis pour un logo, en octets. Le fichier de configuration le
/// contient en entier, et il se relit à chaque lancement.
pub const OCTETS_MAX_LOGO: usize = 4 * 1024 * 1024;
/// Le plus grand côté admis pour un logo, en pixels.
pub const COTE_MAX_LOGO: u32 = 4096;
/// Le plus long texte admis, en caractères, et le plus de lignes.
pub const CARACTERES_MAX: usize = 300;
pub const LIGNES_MAX: usize = 5;
/// L'écart entre le logo et le texte, en hauteurs du filigrane.
const ECART_LOGO: f32 = 0.25;
/// Ce qui dépasse du liseré autour des lettres, en cadratins.
const LISERE: f32 = 0.07;
/// Le plus de filigranes qu'une mosaïque pose : au-delà, l'écart s'élargit. Sans cette borne,
/// un filigrane d'un pixel sur une longue bande en poserait des millions.
const INSTANCES_MAX: usize = 4096;

/// Un coin, un bord ou le centre de l'image : où se pose un filigrane seul.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ancre {
    HautGauche,
    Haut,
    HautDroite,
    Gauche,
    Centre,
    Droite,
    BasGauche,
    Bas,
    BasDroite,
}

impl Ancre {
    /// Les neuf, ligne par ligne, de haut en bas et de gauche à droite.
    pub const TOUTES: [Ancre; 9] = [
        Ancre::HautGauche,
        Ancre::Haut,
        Ancre::HautDroite,
        Ancre::Gauche,
        Ancre::Centre,
        Ancre::Droite,
        Ancre::BasGauche,
        Ancre::Bas,
        Ancre::BasDroite,
    ];

    /// La colonne et la ligne : 0, 1 ou 2.
    pub fn place(self) -> (usize, usize) {
        let rang = Ancre::TOUTES
            .iter()
            .position(|a| *a == self)
            .expect("une ancre est parmi les neuf");
        (rang % 3, rang / 3)
    }

    pub fn nom(self) -> &'static str {
        match self {
            Ancre::HautGauche => "en haut à gauche",
            Ancre::Haut => "en haut",
            Ancre::HautDroite => "en haut à droite",
            Ancre::Gauche => "à gauche",
            Ancre::Centre => "au centre",
            Ancre::Droite => "à droite",
            Ancre::BasGauche => "en bas à gauche",
            Ancre::Bas => "en bas",
            Ancre::BasDroite => "en bas à droite",
        }
    }
}

/// Comment le filigrane occupe l'image.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Disposition {
    /// Un seul filigrane, à `marge` du bord — en pourcents du petit côté de l'image. Trop
    /// grand pour l'image, il est réduit jusqu'à y tenir.
    Ancre { ancre: Ancre, marge: f32 },
    /// Le filigrane répété sur toute l'image, en quinconce, séparé de `ecart` pourcents du
    /// petit côté de l'image.
    Mosaique { ecart: f32 },
}

/// La hauteur du filigrane : celle de son texte, toutes lignes comprises, et de son logo.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Hauteur {
    /// En pourcents du petit côté de l'image : le filigrane garde sa place d'une petite
    /// capture à un écran entier, et d'un écran Retina à un autre.
    Relative { pourcent: f32 },
    /// En pixels de l'image, quelle que soit sa taille.
    Fixe { pixels: f32 },
}

/// Les bornes de chaque réglage. Hors d'elles, le filigrane est refusé, pas ramené dedans :
/// un réglage corrigé en silence ne donnerait pas ce que dit le fichier.
pub const POURCENT: (f32, f32) = (1.0, 50.0);
pub const PIXELS: (f32, f32) = (4.0, 2000.0);
pub const ANGLE: (f32, f32) = (-90.0, 90.0);
pub const MARGE: (f32, f32) = (0.0, 25.0);
pub const ECART: (f32, f32) = (0.0, 50.0);
pub const OPACITE: (u8, u8) = (1, 100);

/// Un filigrane, tel qu'il s'écrit dans la configuration (ADR 0019).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Filigrane {
    /// Les lignes se séparent par `\n`. Vide : pas de texte.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub texte: String,
    pub graisse: Graisse,
    pub couleur: Couleur,
    /// Un liseré autour des lettres, qui les détache de tout fond.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lisere: Option<Couleur>,
    /// À gauche du texte, à sa hauteur.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo: Option<Logo>,
    /// L'opacité de l'ensemble, en pourcents.
    pub opacite: u8,
    pub hauteur: Hauteur,
    /// En degrés ; positif, le filigrane monte vers la droite.
    pub angle: f32,
    pub disposition: Disposition,
}

impl Default for Filigrane {
    /// Un texte blanc liseré de noir, qui se lit sur tout fond, discret, en bas à droite.
    fn default() -> Self {
        Filigrane {
            texte: String::new(),
            graisse: Graisse::Grasse,
            couleur: Couleur::opaque(0xff, 0xff, 0xff),
            // Le noir de la palette des annotations : les réglages le montrent choisi.
            lisere: Some(Couleur::opaque(0x11, 0x11, 0x11)),
            logo: None,
            opacite: 70,
            hauteur: Hauteur::Relative { pourcent: 4.0 },
            angle: 0.0,
            disposition: Disposition::Ancre {
                ancre: Ancre::BasDroite,
                marge: 2.0,
            },
        }
    }
}

/// Un logo : les octets d'un fichier PNG, **contenus** dans la configuration — pas désignés
/// par un chemin, qui casserait quand le fichier bouge ou qu'on passe d'une machine à
/// l'autre (ADR 0019). Il s'écrit en URL `data:` : `data:image/png;base64,…`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Logo {
    png: Vec<u8>,
}

impl std::fmt::Debug for Logo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Logo({} octets)", self.png.len())
    }
}

impl Logo {
    /// Prend les octets d'un fichier PNG, après avoir vérifié qu'il se lit et qu'il tient
    /// dans les bornes.
    pub fn depuis_png(png: Vec<u8>) -> Result<Logo, Erreur> {
        let logo = Logo { png };
        logo.image()?;
        Ok(logo)
    }

    pub fn png(&self) -> &[u8] {
        &self.png
    }

    /// L'image du logo, lue et bornée.
    pub fn image(&self) -> Result<ImageRvba, Erreur> {
        if self.png.len() > OCTETS_MAX_LOGO {
            return Err(Erreur::Filigrane(format!(
                "logo de {} Kio : il en faut {} au plus",
                self.png.len() / 1024,
                OCTETS_MAX_LOGO / 1024
            )));
        }
        let image = decoder_png(&self.png)
            .map_err(|e| Erreur::Filigrane(format!("logo : {e}")))?
            .image;
        if image.largeur() > COTE_MAX_LOGO || image.hauteur() > COTE_MAX_LOGO {
            return Err(Erreur::Filigrane(format!(
                "logo de {} × {} pixels : {COTE_MAX_LOGO} au plus de chaque côté",
                image.largeur(),
                image.hauteur()
            )));
        }
        Ok(image)
    }
}

impl TryFrom<String> for Logo {
    type Error = String;

    fn try_from(texte: String) -> Result<Self, String> {
        let code = texte
            .strip_prefix(PREFIXE_LOGO)
            .ok_or_else(|| format!("un logo s'écrit « {PREFIXE_LOGO}… », un PNG en base64"))?;
        Ok(Logo {
            png: base64::decoder(code).map_err(|e| format!("logo : {e}"))?,
        })
    }
}

impl From<Logo> for String {
    fn from(logo: Logo) -> String {
        format!("{PREFIXE_LOGO}{}", base64::encoder(&logo.png))
    }
}

fn dans(nom: &str, valeur: f32, (min, max): (f32, f32), unite: &str) -> Result<(), Erreur> {
    if valeur.is_finite() && (min..=max).contains(&valeur) {
        Ok(())
    } else {
        Err(Erreur::Filigrane(format!(
            "{nom} de {valeur}{unite} : entre {min} et {max}{unite}"
        )))
    }
}

impl Filigrane {
    /// Ni texte ni logo : il n'y a rien à poser.
    pub fn est_vide(&self) -> bool {
        self.texte.trim().is_empty() && self.logo.is_none()
    }

    /// Vérifie qu'il se dessine, et le prépare : texte façonné, logo lu. Ce qui peut échouer
    /// échoue ici, avant la première image — [`FiligranePret::poser`] ne refuse plus que
    /// des images trop grandes pour le moteur.
    pub fn preparer(&self) -> Result<FiligranePret, Erreur> {
        let (min, max) = OPACITE;
        if !(min..=max).contains(&self.opacite) {
            return Err(Erreur::Filigrane(format!(
                "opacité de {} % : entre {min} et {max} %",
                self.opacite
            )));
        }
        match self.hauteur {
            Hauteur::Relative { pourcent } => dans("hauteur", pourcent, POURCENT, " %")?,
            Hauteur::Fixe { pixels } => dans("hauteur", pixels, PIXELS, " pixels")?,
        }
        dans("angle", self.angle, ANGLE, "°")?;
        match self.disposition {
            Disposition::Ancre { marge, .. } => dans("marge", marge, MARGE, " %")?,
            Disposition::Mosaique { ecart } => dans("écart", ecart, ECART, " %")?,
        }
        let caracteres = self.texte.chars().count();
        if caracteres > CARACTERES_MAX {
            return Err(Erreur::Filigrane(format!(
                "texte de {caracteres} caractères : {CARACTERES_MAX} au plus"
            )));
        }
        let lignes = self.texte.split('\n').count();
        if lignes > LIGNES_MAX {
            return Err(Erreur::Filigrane(format!(
                "texte de {lignes} lignes : {LIGNES_MAX} au plus"
            )));
        }
        let mise = if self.texte.trim().is_empty() {
            None
        } else {
            let mise = texte::mettre_en_page(&self.texte, self.graisse)
                .map_err(|e| Erreur::Filigrane(format!("texte : {e}")))?;
            // Les contours se lisent au dessin : on les lit une fois ici, pour que le
            // refus vienne maintenant.
            mise.chemin(Point::new(0.0, 0.0), 16.0)
                .map_err(|e| Erreur::Filigrane(format!("texte : {e}")))?;
            Some(mise)
        };
        let logo = match &self.logo {
            Some(logo) => Some(logo.image()?),
            None => None,
        };
        let unite = mise.as_ref().map_or((0.0, 0.0), |m| m.dimensions(1.0));
        Ok(FiligranePret {
            filigrane: self.clone(),
            mise,
            texte_unite: unite,
            logo,
        })
    }
}

/// Un filigrane vérifié, prêt à poser sur autant d'images qu'on veut.
#[derive(Clone, Debug)]
pub struct FiligranePret {
    filigrane: Filigrane,
    mise: Option<MiseEnPage>,
    /// La largeur et la hauteur du texte pour un cadratin d'un pixel.
    texte_unite: (f32, f32),
    logo: Option<ImageRvba>,
}

/// Le filigrane à une hauteur donnée, en pixels de l'image : son origine est le coin haut
/// gauche du logo — ou du texte, sans logo.
#[derive(Clone, Copy, Debug)]
struct Bloc {
    largeur: f32,
    hauteur: f32,
    /// Le cadratin du texte.
    taille: f32,
    x_texte: f32,
    largeur_logo: f32,
    /// Ce qui dépasse du liseré autour des lettres.
    lisere: f32,
}

impl Bloc {
    /// La largeur et la hauteur du rectangle qui le contient, tourné de `angle` degrés,
    /// liseré compris.
    fn emprise(&self, angle: f32) -> (f32, f32) {
        let (sin, cos) = angle.to_radians().sin_cos();
        let (l, h) = (
            self.largeur + 2.0 * self.lisere,
            self.hauteur + 2.0 * self.lisere,
        );
        (l * cos.abs() + h * sin.abs(), l * sin.abs() + h * cos.abs())
    }
}

impl FiligranePret {
    pub fn filigrane(&self) -> &Filigrane {
        &self.filigrane
    }

    fn bloc(&self, hauteur: f32) -> Bloc {
        let largeur_logo = self
            .logo
            .as_ref()
            .map_or(0.0, |l| l.largeur() as f32 * hauteur / l.hauteur() as f32);
        let (taille, largeur_texte) = match &self.mise {
            Some(_) if self.texte_unite.1 > 0.0 => {
                let taille = hauteur / self.texte_unite.1;
                (taille, self.texte_unite.0 * taille)
            }
            _ => (0.0, 0.0),
        };
        let ecart = if self.logo.is_some() && self.mise.is_some() {
            ECART_LOGO * hauteur
        } else {
            0.0
        };
        let lisere = if self.filigrane.lisere.is_some() && self.mise.is_some() {
            (taille * LISERE).max(1.0)
        } else {
            0.0
        };
        Bloc {
            largeur: largeur_logo + ecart + largeur_texte,
            hauteur,
            taille,
            x_texte: largeur_logo + ecart,
            largeur_logo,
            lisere,
        }
    }

    /// Pose le filigrane sur `image` — l'image aplatie. Hors de lui, chaque pixel sort à
    /// l'octet près.
    pub fn poser(&self, image: &ImageRvba) -> Result<ImageRvba, Erreur> {
        let f = &self.filigrane;
        if f.est_vide() {
            return Ok(image.clone());
        }
        let (largeur, hauteur) = (image.largeur() as f32, image.hauteur() as f32);
        let petit_cote = largeur.min(hauteur);
        let voulue = match f.hauteur {
            Hauteur::Relative { pourcent } => pourcent / 100.0 * petit_cote,
            Hauteur::Fixe { pixels } => pixels,
        };

        let (bloc, centres) = match f.disposition {
            Disposition::Ancre { ancre, marge } => {
                let mut marge = marge / 100.0 * petit_cote;
                if largeur - 2.0 * marge < 1.0 || hauteur - 2.0 * marge < 1.0 {
                    marge = 0.0;
                }
                let (dispo_l, dispo_h) = (largeur - 2.0 * marge, hauteur - 2.0 * marge);
                let (l, h) = self.bloc(voulue).emprise(f.angle);
                let reduction = 1.0f32.min(dispo_l / l).min(dispo_h / h);
                let bloc = self.bloc(voulue * reduction);
                let (l, h) = bloc.emprise(f.angle);
                let (colonne, ligne) = ancre.place();
                let place = |rang: usize, cote: f32, emprise: f32| match rang {
                    0 => marge + emprise / 2.0,
                    1 => cote / 2.0,
                    _ => cote - marge - emprise / 2.0,
                };
                (
                    bloc,
                    vec![(place(colonne, largeur, l), place(ligne, hauteur, h))],
                )
            }
            Disposition::Mosaique { ecart } => {
                let bloc = self.bloc(voulue);
                let ecart = ecart / 100.0 * petit_cote;
                (bloc, self.mosaique(&bloc, ecart, largeur, hauteur))
            }
        };

        // Le calque couvre ce que le filigrane touche, coupé aux bords de l'image.
        let (l, h) = bloc.emprise(f.angle);
        let mut boite: Option<(f32, f32, f32, f32)> = None;
        for &(x, y) in &centres {
            let (x0, y0, x1, y1) = (x - l / 2.0, y - h / 2.0, x + l / 2.0, y + h / 2.0);
            boite = Some(match boite {
                None => (x0, y0, x1, y1),
                Some((a, b, c, d)) => (a.min(x0), b.min(y0), c.max(x1), d.max(y1)),
            });
        }
        let Some((x0, y0, x1, y1)) = boite else {
            return Ok(image.clone());
        };
        let ox = (x0 - 2.0).floor().max(0.0);
        let oy = (y0 - 2.0).floor().max(0.0);
        let fin_x = (x1 + 2.0).ceil().min(largeur);
        let fin_y = (y1 + 2.0).ceil().min(hauteur);
        if fin_x <= ox || fin_y <= oy {
            return Ok(image.clone());
        }
        let Some(mut calque) = Pixmap::new((fin_x - ox) as u32, (fin_y - oy) as u32) else {
            return Ok(image.clone());
        };

        let logo = self.logo_a_la_taille(&bloc)?;
        let chemin = match &self.mise {
            Some(mise) if bloc.taille > 0.0 => mise
                .chemin(Point::new(bloc.x_texte, 0.0), bloc.taille)
                .map_err(Erreur::Filigrane)?,
            _ => None,
        };
        let mut encre = Paint::default();
        encre.set_color_rgba8(f.couleur.r, f.couleur.v, f.couleur.b, f.couleur.a);
        encre.anti_alias = true;
        let lisere = f.lisere.map(|c| {
            let mut p = Paint::default();
            p.set_color_rgba8(c.r, c.v, c.b, c.a);
            p.anti_alias = true;
            p
        });
        let trait_lisere = Stroke {
            width: bloc.lisere * 2.0,
            line_cap: LineCap::Round,
            line_join: LineJoin::Round,
            ..Stroke::default()
        };

        for &(x, y) in &centres {
            // Le bloc, centré sur son origine, tourné, puis porté à sa place dans le calque.
            // Positif, l'angle fait monter vers la droite : dans un repère dont l'axe des
            // y descend, c'est une rotation de sens négatif.
            let placement = Transform::from_translate(x - ox, y - oy)
                .pre_rotate(-f.angle)
                .pre_translate(-bloc.largeur / 2.0, -bloc.hauteur / 2.0);
            if let Some((pixels, echelle)) = &logo {
                calque.draw_pixmap(
                    0,
                    0,
                    pixels.as_ref(),
                    &PixmapPaint {
                        quality: FilterQuality::Bicubic,
                        ..PixmapPaint::default()
                    },
                    placement.pre_scale(*echelle, *echelle),
                    None,
                );
            }
            if let Some(chemin) = &chemin {
                if let Some(lisere) = &lisere {
                    calque.stroke_path(chemin, lisere, &trait_lisere, placement, None);
                }
                calque.fill_path(chemin, &encre, FillRule::Winding, placement, None);
            }
        }

        let mut toile = vers_toile(image)?;
        toile.draw_pixmap(
            ox as i32,
            oy as i32,
            calque.as_ref(),
            &PixmapPaint {
                opacity: f32::from(f.opacite) / 100.0,
                quality: FilterQuality::Nearest,
                ..PixmapPaint::default()
            },
            Transform::identity(),
            None,
        );
        depuis_toile(&toile, image)
    }

    /// Les centres des filigranes d'une mosaïque : une grille en quinconce, tournée avec le
    /// filigrane autour du centre de l'image, et ce qu'il en faut pour la couvrir.
    fn mosaique(&self, bloc: &Bloc, ecart: f32, largeur: f32, hauteur: f32) -> Vec<(f32, f32)> {
        let angle = self.filigrane.angle;
        let mut pas_x = (bloc.largeur + 2.0 * bloc.lisere + ecart).max(1.0);
        let mut pas_y = (bloc.hauteur + 2.0 * bloc.lisere + ecart).max(1.0);
        let rayon = (largeur * largeur + hauteur * hauteur).sqrt() / 2.0;
        let compter = |pas_x: f32, pas_y: f32| {
            let n_x = (rayon / pas_x).ceil() as usize + 1;
            let n_y = (rayon / pas_y).ceil() as usize + 1;
            (n_x, n_y, (2 * n_x + 1) * (2 * n_y + 1))
        };
        let (_, _, nombre) = compter(pas_x, pas_y);
        if nombre > INSTANCES_MAX {
            let elargir = (nombre as f32 / INSTANCES_MAX as f32).sqrt();
            pas_x *= elargir;
            pas_y *= elargir;
        }
        let (n_x, n_y, _) = compter(pas_x, pas_y);
        let tourner = Transform::from_rotate(-angle);
        let (l, h) = bloc.emprise(angle);
        let mut centres = Vec::new();
        for j in -(n_y as i64)..=n_y as i64 {
            let decalage = if j.rem_euclid(2) == 1 {
                pas_x / 2.0
            } else {
                0.0
            };
            for i in -(n_x as i64)..=n_x as i64 {
                let mut p = PointSkia::from_xy(i as f32 * pas_x + decalage, j as f32 * pas_y);
                tourner.map_point(&mut p);
                let (x, y) = (largeur / 2.0 + p.x, hauteur / 2.0 + p.y);
                let touche = x + l / 2.0 > 0.0
                    && x - l / 2.0 < largeur
                    && y + h / 2.0 > 0.0
                    && y - h / 2.0 < hauteur;
                if touche && centres.len() < INSTANCES_MAX {
                    centres.push((x, y));
                }
            }
        }
        centres
    }

    /// Le logo, prémultiplié, ramené près de sa taille d'arrivée, et l'échelle qui reste à
    /// lui appliquer. Réduit en une passe par le moteur, un grand logo crènelerait : un
    /// filtre bicubique ne lit que seize pixels autour de chaque point.
    fn logo_a_la_taille(&self, bloc: &Bloc) -> Result<Option<(Pixmap, f32)>, Erreur> {
        let Some(logo) = &self.logo else {
            return Ok(None);
        };
        if bloc.largeur_logo <= 0.0 || bloc.hauteur <= 0.0 {
            return Ok(None);
        }
        let cible = bloc.hauteur.ceil().max(1.0) as u32;
        let source = if cible < logo.hauteur() {
            let largeur = ((logo.largeur() as f32 * cible as f32 / logo.hauteur() as f32).ceil()
                as u32)
                .max(1);
            let premultipliee =
                ImageBuffer::<Rgba<u8>, _>::from_fn(logo.largeur(), logo.hauteur(), |x, y| {
                    let [r, v, b, a] = logo.pixel(x, y);
                    let p = |c: u8| ((u16::from(c) * u16::from(a) + 127) / 255) as u8;
                    Rgba([p(r), p(v), p(b), a])
                });
            let reduite = imageops::resize(&premultipliee, largeur, cible, FilterType::Triangle);
            let mut octets = reduite.into_raw();
            // Le filtre peut arrondir une composante au-dessus de son opacité : une couleur
            // prémultipliée ne le peut pas.
            for pixel in octets.as_chunks_mut::<4>().0 {
                let a = pixel[3];
                for c in &mut pixel[..3] {
                    *c = (*c).min(a);
                }
            }
            let taille = tiny_skia::IntSize::from_wh(largeur, cible)
                .ok_or_else(|| Erreur::Filigrane("logo réduit à rien".into()))?;
            Pixmap::from_vec(octets, taille)
                .ok_or_else(|| Erreur::Filigrane("logo réduit à rien".into()))?
        } else {
            vers_toile(logo)?
        };
        let echelle = bloc.hauteur / source.height() as f32;
        Ok(Some((source, echelle)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::encoder_png;

    fn unie(largeur: u32, hauteur: u32, pixel: [u8; 4]) -> ImageRvba {
        ImageRvba::new(largeur, hauteur, pixel.repeat((largeur * hauteur) as usize)).unwrap()
    }

    fn texte(texte: &str) -> Filigrane {
        Filigrane {
            texte: texte.into(),
            ..Filigrane::default()
        }
    }

    /// Le rectangle des pixels qui diffèrent : `(x0, y0, x1, y1)`, bornes incluses.
    fn touches(avant: &ImageRvba, apres: &ImageRvba) -> Option<(u32, u32, u32, u32)> {
        let mut boite: Option<(u32, u32, u32, u32)> = None;
        for y in 0..avant.hauteur() {
            for x in 0..avant.largeur() {
                if avant.pixel(x, y) != apres.pixel(x, y) {
                    boite = Some(match boite {
                        None => (x, y, x, y),
                        Some((a, b, c, d)) => (a.min(x), b.min(y), c.max(x), d.max(y)),
                    });
                }
            }
        }
        boite
    }

    fn poser(filigrane: &Filigrane, image: &ImageRvba) -> ImageRvba {
        filigrane.preparer().unwrap().poser(image).unwrap()
    }

    fn logo_rouge(largeur: u32, hauteur: u32) -> Logo {
        Logo::depuis_png(encoder_png(&unie(largeur, hauteur, [255, 0, 0, 255])).unwrap()).unwrap()
    }

    #[test]
    fn un_filigrane_vide_ne_touche_pas_l_image() {
        let image = unie(64, 48, [10, 20, 30, 255]);
        assert!(texte("  \n ").est_vide());
        assert_eq!(poser(&texte("  \n "), &image), image);
    }

    /// Hors du filigrane, l'image sort à l'octet près — pixels translucides et transparents
    /// compris, que l'aller-retour par une toile prémultipliée abîmerait —, et entre ses
    /// lettres aussi.
    #[test]
    fn hors_du_filigrane_l_image_sort_a_l_octet_pres() {
        let mut octets = Vec::new();
        for i in 0..200u32 * 120 {
            octets.extend_from_slice(&[
                (i % 251) as u8,
                (i % 7) as u8 * 30,
                200,
                (i % 5) as u8 * 60,
            ]);
        }
        let image = ImageRvba::new(200, 120, octets).unwrap();
        let filigrane = Filigrane {
            hauteur: Hauteur::Fixe { pixels: 20.0 },
            lisere: None,
            ..texte("I I")
        };
        let sortie = poser(&filigrane, &image);
        let (x0, y0, x1, y1) = touches(&image, &sortie).expect("le filigrane a dessiné");
        assert!(x0 > 100 && y0 > 90, "touché depuis ({x0}, {y0})");
        let changes = (y0..=y1)
            .flat_map(|y| (x0..=x1).map(move |x| (x, y)))
            .filter(|&(x, y)| sortie.pixel(x, y) != image.pixel(x, y))
            .count();
        assert!(changes < ((x1 - x0 + 1) * (y1 - y0 + 1)) as usize * 3 / 4);
    }

    #[test]
    fn chaque_ancre_pose_le_filigrane_a_sa_place() {
        let image = unie(300, 300, [40, 40, 40, 255]);
        for ancre in Ancre::TOUTES {
            let filigrane = Filigrane {
                disposition: Disposition::Ancre { ancre, marge: 5.0 },
                ..texte("Ici")
            };
            let (x0, y0, x1, y1) = touches(&image, &poser(&filigrane, &image)).unwrap();
            let (colonne, ligne) = ancre.place();
            // La marge : 5 % de 300, soit 15 pixels. L'encre commence un peu en deçà de la
            // boîte du texte : l'approche des lettres, l'espace au-dessus des capitales.
            let attendu = |rang: usize, debut: u32, fin: u32| match rang {
                0 => (13..=21).contains(&debut),
                1 => ((debut + fin) as i32 - 300).abs() <= 4,
                _ => (279..=286).contains(&fin),
            };
            assert!(
                attendu(colonne, x0, x1) && attendu(ligne, y0, y1),
                "{} : ({x0}, {y0}) à ({x1}, {y1})",
                ancre.nom()
            );
        }
    }

    #[test]
    fn une_hauteur_relative_suit_la_taille_de_l_image() {
        let filigrane = Filigrane {
            hauteur: Hauteur::Relative { pourcent: 10.0 },
            ..texte("Proportion")
        };
        let petite = unie(400, 200, [0, 0, 0, 255]);
        let grande = unie(800, 400, [0, 0, 0, 255]);
        let (_, a, _, b) = touches(&petite, &poser(&filigrane, &petite)).unwrap();
        let (_, c, _, d) = touches(&grande, &poser(&filigrane, &grande)).unwrap();
        let rapport = (d - c) as f32 / (b - a) as f32;
        assert!((1.8..=2.2).contains(&rapport), "rapport {rapport}");
    }

    /// Trop grand pour l'image, il est réduit jusqu'à tenir entre les marges : un filigrane
    /// coupé au bord ne dirait plus ce qu'il dit.
    #[test]
    fn un_filigrane_trop_grand_est_reduit_pour_tenir() {
        let image = unie(200, 100, [0, 0, 0, 255]);
        let filigrane = Filigrane {
            hauteur: Hauteur::Fixe { pixels: 2000.0 },
            angle: 30.0,
            disposition: Disposition::Ancre {
                ancre: Ancre::Centre,
                marge: 10.0,
            },
            ..texte("Beaucoup trop grand")
        };
        let (x0, y0, x1, y1) = touches(&image, &poser(&filigrane, &image)).unwrap();
        assert!(
            x0 >= 9 && y0 >= 9 && x1 <= 190 && y1 <= 90,
            "({x0}, {y0}) à ({x1}, {y1})"
        );
    }

    #[test]
    fn l_opacite_dose_le_filigrane() {
        let image = unie(240, 120, [0, 0, 0, 255]);
        let plus_clair = |opacite: u8| {
            let filigrane = Filigrane {
                opacite,
                lisere: None,
                hauteur: Hauteur::Fixe { pixels: 60.0 },
                ..texte("Opacité")
            };
            let sortie = poser(&filigrane, &image);
            (0..120)
                .flat_map(|y| (0..240).map(move |x| (x, y)))
                .map(|(x, y)| sortie.pixel(x, y)[0])
                .max()
                .unwrap()
        };
        assert_eq!(plus_clair(100), 255);
        assert!((126..=129).contains(&plus_clair(50)), "{}", plus_clair(50));
    }

    /// Le liseré et les lettres se posent ensemble, à l'opacité demandée : posés chacun à
    /// demi transparents, le liseré assombrirait l'intérieur des lettres.
    #[test]
    fn le_lisere_ne_se_voit_pas_a_travers_les_lettres() {
        let image = unie(600, 200, [128, 128, 128, 255]);
        let filigrane = Filigrane {
            opacite: 50,
            hauteur: Hauteur::Fixe { pixels: 120.0 },
            ..texte("II")
        };
        let sortie = poser(&filigrane, &image);
        // Blanc à 50 % sur 128 : 191 ou 192. Le cœur d'un « I » de 120 pixels y est
        // entièrement ; un liseré vu à travers donnerait des pixels plus sombres au bord
        // intérieur, et aucun à cette valeur exacte sur toute la largeur du fût.
        let lignes_pleines = (0..200)
            .filter(|&y| {
                let plein: Vec<_> = (0..600).filter(|&x| sortie.pixel(x, y)[0] >= 191).collect();
                plein.len() >= 8
            })
            .count();
        assert!(lignes_pleines > 40, "{lignes_pleines} lignes");
        assert!(
            (0..200).all(|y| (0..600).all(|x| sortie.pixel(x, y)[0] <= 192)),
            "un pixel plus clair que le blanc à 50 %"
        );
    }

    #[test]
    fn la_mosaique_couvre_toute_l_image() {
        let image = unie(400, 300, [0, 0, 0, 255]);
        let filigrane = Filigrane {
            angle: 30.0,
            disposition: Disposition::Mosaique { ecart: 5.0 },
            ..texte("Confidentiel")
        };
        let sortie = poser(&filigrane, &image);
        for (cx, cy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
            let touche = (cy * 150..cy * 150 + 150).any(|y| {
                (cx * 200..cx * 200 + 200).any(|x| sortie.pixel(x, y) != image.pixel(x, y))
            });
            assert!(touche, "quart ({cx}, {cy}) sans filigrane");
        }
    }

    /// Un filigrane d'un pixel sur une longue bande : la mosaïque reste bornée, et se pose.
    #[test]
    fn la_mosaique_reste_bornee() {
        let image = unie(4000, 100, [0, 0, 0, 255]);
        let filigrane = Filigrane {
            hauteur: Hauteur::Relative { pourcent: 1.0 },
            disposition: Disposition::Mosaique { ecart: 0.0 },
            ..texte("x")
        };
        let pret = filigrane.preparer().unwrap();
        let bloc = pret.bloc(1.0);
        assert!(pret.mosaique(&bloc, 0.0, 4000.0, 100.0).len() <= INSTANCES_MAX);
        pret.poser(&image).unwrap();
    }

    #[test]
    fn le_logo_se_pose_a_gauche_du_texte_a_sa_hauteur() {
        let image = unie(400, 200, [0, 0, 0, 255]);
        let filigrane = Filigrane {
            logo: Some(logo_rouge(300, 100)),
            lisere: None,
            opacite: 100,
            hauteur: Hauteur::Fixe { pixels: 30.0 },
            ..texte("Texte")
        };
        let sortie = poser(&filigrane, &image);
        let rouges: Vec<_> = (0..200)
            .flat_map(|y| (0..400).map(move |x| (x, y)))
            .filter(|&(x, y)| sortie.pixel(x, y) == [255, 0, 0, 255])
            .collect();
        let (x0, x1) = (
            rouges.iter().map(|p| p.0).min().unwrap(),
            rouges.iter().map(|p| p.0).max().unwrap(),
        );
        let (y0, y1) = (
            rouges.iter().map(|p| p.1).min().unwrap(),
            rouges.iter().map(|p| p.1).max().unwrap(),
        );
        // 300 × 100 ramené à 30 de haut : 90 × 30, à l'anticrénelage près.
        assert!((86..=91).contains(&(x1 - x0 + 1)), "{x0}..{x1}");
        assert!((27..=31).contains(&(y1 - y0 + 1)), "{y0}..{y1}");
        // Le texte, blanc, est à droite du logo.
        let blancs = (0..200)
            .flat_map(|y| (0..400).map(move |x| (x, y)))
            .filter(|&(x, y)| sortie.pixel(x, y) == [255, 255, 255, 255]);
        assert!(blancs.into_iter().all(|(x, _)| x > x1));
    }

    /// Le logo garde son sens, qu'il soit réduit avant d'être posé ou posé tel quel : un
    /// logo rouge à gauche, bleu à droite, deux fois plus large que haut, ressort rouge à
    /// gauche, bleu à droite, deux fois plus large que haut. Un logo uni ne verrait ni un
    /// miroir ni une transposition.
    #[test]
    fn le_logo_garde_son_sens_reduit_ou_non() {
        let mut octets = Vec::new();
        for _y in 0..40u32 {
            for x in 0..80u32 {
                octets.extend_from_slice(if x < 40 {
                    &[255, 0, 0, 255]
                } else {
                    &[0, 0, 255, 255]
                });
            }
        }
        let logo = Logo::depuis_png(encoder_png(&ImageRvba::new(80, 40, octets).unwrap()).unwrap())
            .unwrap();
        let image = unie(300, 200, [0, 0, 0, 255]);
        // Réduit (20 < 40), puis agrandi (100 > 40) : les deux chemins du logo.
        for pixels in [20.0, 100.0] {
            let filigrane = Filigrane {
                logo: Some(logo.clone()),
                opacite: 100,
                hauteur: Hauteur::Fixe { pixels },
                disposition: Disposition::Ancre {
                    ancre: Ancre::Centre,
                    marge: 0.0,
                },
                ..Filigrane::default()
            };
            let sortie = poser(&filigrane, &image);
            let (x0, y0, x1, y1) = touches(&image, &sortie).unwrap();
            let (largeur, hauteur) = ((x1 - x0 + 1) as f32, (y1 - y0 + 1) as f32);
            assert!(
                (largeur / hauteur - 2.0).abs() < 0.2,
                "{pixels} px : {largeur} × {hauteur}"
            );
            let milieu = (y0 + y1) / 2;
            let gauche = sortie.pixel(x0 + 2, milieu);
            let droite = sortie.pixel(x1 - 2, milieu);
            assert!(
                gauche[0] > 200 && gauche[2] < 50,
                "{pixels} px, à gauche : {gauche:?}"
            );
            assert!(
                droite[2] > 200 && droite[0] < 50,
                "{pixels} px, à droite : {droite:?}"
            );
        }
    }

    #[test]
    fn un_logo_seul_se_pose_sans_texte() {
        let image = unie(200, 200, [0, 0, 0, 255]);
        let filigrane = Filigrane {
            logo: Some(logo_rouge(40, 40)),
            ..Filigrane::default()
        };
        assert!(!filigrane.est_vide());
        assert!(touches(&image, &poser(&filigrane, &image)).is_some());
    }

    #[test]
    fn refuse_ce_qui_ne_se_dessine_pas_en_le_nommant() {
        let cas = [
            (texte("chinois 中"), "中"),
            (
                Filigrane {
                    opacite: 0,
                    ..texte("a")
                },
                "opacité",
            ),
            (
                Filigrane {
                    angle: 120.0,
                    ..texte("a")
                },
                "angle",
            ),
            (
                Filigrane {
                    angle: f32::NAN,
                    ..texte("a")
                },
                "angle",
            ),
            (
                Filigrane {
                    hauteur: Hauteur::Relative { pourcent: 0.0 },
                    ..texte("a")
                },
                "hauteur",
            ),
            (
                Filigrane {
                    disposition: Disposition::Mosaique { ecart: 90.0 },
                    ..texte("a")
                },
                "écart",
            ),
            (texte(&"a\n".repeat(LIGNES_MAX)), "lignes"),
            (texte(&"a".repeat(CARACTERES_MAX + 1)), "caractères"),
        ];
        for (filigrane, mot) in cas {
            match filigrane.preparer() {
                Err(Erreur::Filigrane(m)) => assert!(m.contains(mot), "« {m} » sans « {mot} »"),
                autre => panic!("{filigrane:?} : {autre:?}"),
            }
        }
        assert!(Logo::depuis_png(b"pas un png".to_vec()).is_err());
    }

    #[test]
    fn s_ecrit_et_se_relit_logo_compris() {
        let filigrane = Filigrane {
            logo: Some(logo_rouge(3, 2)),
            disposition: Disposition::Mosaique { ecart: 4.0 },
            ..texte("© 2026\nYG DevWorks")
        };
        let json = serde_json::to_string(&filigrane).unwrap();
        assert!(
            json.contains("\"logo\":\"data:image/png;base64,iVBOR"),
            "{json}"
        );
        let relu: Filigrane = serde_json::from_str(&json).unwrap();
        assert_eq!(relu, filigrane);
    }

    #[test]
    fn refuse_un_champ_inconnu_et_un_logo_mal_ecrit() {
        let json = serde_json::to_value(texte("a")).unwrap();
        let mut inconnu = json.clone();
        inconnu["flou"] = 3.into();
        assert!(serde_json::from_value::<Filigrane>(inconnu).is_err());
        let mut logo = json;
        logo["logo"] = "iVBORw0KGgo=".into();
        assert!(serde_json::from_value::<Filigrane>(logo).is_err());
    }
}
