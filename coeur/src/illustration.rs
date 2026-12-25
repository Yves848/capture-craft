//! Des primitives opaques, sans texte ni pixels de la capture. Ce calque
//! s'intercale entre la capture et les annotations. Il ne fait jamais office
//! de masque. Le rendu SVG autonome ne dispose d'aucune donnée de l'image.
mod colonnes;
mod dessin;
mod detection;
mod elements;
#[cfg(test)]
mod essais;
mod visees;
use crate::{Annotation, Couleur, Document, Point, RectPx, empreinte_sha256};
pub use dessin::{RefusSvg, refus_svg, svg};
pub(crate) use detection::image_protegee;
pub use detection::{analyse, non_lus, palette, propositions, sans_annotations};
pub(crate) use elements::pas;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
pub use visees::{Visees, viser};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Forme {
    Barre,
    Aplat,
    Arrondi,
    Disque,
    Image,
    Plus,
}
impl Forme {
    pub const TOUTES: [Self; 6] = [
        Self::Barre,
        Self::Aplat,
        Self::Arrondi,
        Self::Disque,
        Self::Image,
        Self::Plus,
    ];
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Manuel,
    Texte,
    Entete,
    Bouton,
    Icone,
    Image,
    Tableau,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Objet {
    pub id: u64,
    pub cadre: RectPx,
    pub forme: Forme,
    pub couleur: usize,
    pub role: Role,
    #[serde(default)]
    pub conserve: bool,
    #[serde(default)]
    pub a_revoir: bool,
}
impl Objet {
    pub fn nouveau(id: u64, cadre: RectPx, forme: Forme, couleur: usize) -> Self {
        Self {
            id,
            cadre,
            forme,
            couleur,
            role: Role::Manuel,
            conserve: false,
            a_revoir: false,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Style {
    pub palette: [Couleur; 5],
    pub detail: u8,
    pub textes: bool,
    pub boutons: bool,
    pub images: bool,
    pub tableaux: bool,
    pub garder_entetes: bool,
    pub garder_cibles: bool,
    pub forme_texte: Forme,
    pub forme_image: Forme,
    pub forme_bouton: Forme,
}
impl Default for Style {
    fn default() -> Self {
        let c = Couleur::opaque;
        Self {
            palette: [
                c(247, 249, 252),
                c(213, 222, 235),
                c(127, 147, 174),
                c(57, 78, 111),
                c(30, 104, 224),
            ],
            detail: 2,
            textes: true,
            boutons: true,
            images: true,
            tableaux: true,
            garder_entetes: true,
            garder_cibles: true,
            forme_texte: Forme::Barre,
            forme_image: Forme::Image,
            forme_bouton: Forme::Arrondi,
        }
    }
}
impl Style {
    /// La forme qu'il donne à un rôle. Une icône reste un disque, et une forme tracée à la main
    /// ce que l'auteur a choisi.
    fn forme(&self, role: Role) -> Option<Forme> {
        match role {
            Role::Texte | Role::Entete | Role::Tableau => Some(self.forme_texte),
            Role::Bouton => Some(self.forme_bouton),
            Role::Image => Some(self.forme_image),
            Role::Icone | Role::Manuel => None,
        }
    }
    pub fn valide(&self) -> bool {
        (1..=3).contains(&self.detail) && self.palette.iter().all(|c| c.est_opaque())
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Illustration {
    pub style: Style,
    pub objets: Vec<Objet>,
    /// Le papier se substitue entièrement aux pixels de la capture.
    pub autonome: bool,
    pub approbation: Option<String>,
}

pub fn touche(a: RectPx, b: RectPx) -> bool {
    a.x < b.x.saturating_add(b.largeur)
        && b.x < a.x.saturating_add(a.largeur)
        && a.y < b.y.saturating_add(b.hauteur)
        && b.y < a.y.saturating_add(a.hauteur)
}
pub fn contient(a: RectPx, b: RectPx) -> bool {
    a.x <= b.x
        && a.y <= b.y
        && u64::from(a.x) + u64::from(a.largeur) >= u64::from(b.x) + u64::from(b.largeur)
        && u64::from(a.y) + u64::from(a.hauteur) >= u64::from(b.y) + u64::from(b.hauteur)
}
pub fn dans(r: RectPx, p: Point) -> bool {
    p.x >= r.x as f32
        && p.y >= r.y as f32
        && p.x < (r.x.saturating_add(r.largeur)) as f32
        && p.y < (r.y.saturating_add(r.hauteur)) as f32
}
pub fn masques(doc: &Document) -> impl Iterator<Item = RectPx> + '_ {
    doc.annotations.iter().filter_map(|a| match a {
        Annotation::Masque { zone, .. } => Some(zone.englobant()),
        _ => None,
    })
}
pub fn cibles(doc: &Document) -> impl Iterator<Item = Point> + '_ {
    doc.pile_visible()
        .filter(|a| !a.est_un_masque())
        .filter_map(crate::actualisation::cible)
}
pub fn conflit(doc: &Document) -> bool {
    cibles(doc).any(|p| masques(doc).any(|r| dans(r, p)))
}

/// Ce que partagent les variantes d'une même capture : les formes présentes dans chacune, au même
/// endroit. Une forme n'y garde son détail que si toutes le gardent, car le rendre à une étape
/// est l'exception de cette étape. L'ordre des variantes n'y change rien.
pub fn commune(variantes: &[Illustration]) -> Option<Illustration> {
    if variantes.len() < 2 {
        return None;
    }
    // Le style et l'ordre de peinture viennent d'une seule variante, la même quel que soit le
    // rang des étapes.
    let mut commune = variantes
        .iter()
        .min_by_key(|v| serde_json::to_string(v).unwrap_or_default())?
        .clone();
    commune.approbation = None;
    commune.autonome = variantes.iter().all(|v| v.autonome);
    commune.objets.retain_mut(|o| {
        variantes.iter().all(|v| {
            let pareil = v.objets.iter().find(|p| p.cadre == o.cadre);
            o.conserve &= pareil.is_some_and(|p| p.conserve);
            pareil.is_some()
        })
    });
    (!commune.objets.is_empty()).then_some(commune)
}

impl Illustration {
    pub fn verifier(&self, l: u32, h: u32) -> Result<(), String> {
        if self.objets.len() > 8192 || !self.style.valide() {
            return Err("palette, niveau de détail ou nombre d’objets incorrect".into());
        }
        let mut ids = BTreeSet::new();
        let image = RectPx {
            x: 0,
            y: 0,
            largeur: l,
            hauteur: h,
        };
        let mut surface = 0u64;
        for o in &self.objets {
            let z = o.cadre;
            if o.id == 0
                || !ids.insert(o.id)
                || o.couleur >= self.style.palette.len()
                || z.largeur == 0
                || z.hauteur == 0
                || !contient(image, z)
            {
                return Err("forme vide, hors capture, dupliquée ou de couleur inconnue".into());
            }
            surface = surface.saturating_add(u64::from(z.largeur) * u64::from(z.hauteur));
        }
        if surface > (u64::from(l) * u64::from(h)).saturating_mul(32) {
            return Err("trop de formes superposées".into());
        }
        Ok(())
    }
    pub fn prochain_id(&self) -> u64 {
        let max = self.objets.iter().map(|o| o.id).max().unwrap_or_default();
        max.checked_add(1).unwrap_or_else(|| {
            (1..)
                .find(|i| self.objets.iter().all(|o| o.id != *i))
                .unwrap()
        })
    }
    /// Passe à un autre style. Une forme que l'auteur a changée à la main ne suit plus l'ancien
    /// style : elle ne suit pas non plus le nouveau. L'accord donné tombe.
    pub fn restyler(&mut self, style: &Style) {
        let ancien = std::mem::replace(&mut self.style, style.clone());
        for o in &mut self.objets {
            if ancien.forme(o.role) == Some(o.forme) {
                o.forme = style.forme(o.role).unwrap_or(o.forme);
            }
            if o.role == Role::Entete && o.conserve == ancien.garder_entetes {
                o.conserve = style.garder_entetes;
            }
        }
        self.approbation = None;
    }
    pub fn ajuster(&mut self, ids: &[u64], dx: i64, dy: i64, l: u32, h: u32) {
        let (mut x, mut y) = (dx, dy);
        for o in self.objets.iter().filter(|o| ids.contains(&o.id)) {
            let z = o.cadre;
            x = x.clamp(
                -i64::from(z.x),
                i64::from(l) - i64::from(z.x) - i64::from(z.largeur),
            );
            y = y.clamp(
                -i64::from(z.y),
                i64::from(h) - i64::from(z.y) - i64::from(z.hauteur),
            );
        }
        for o in self.objets.iter_mut().filter(|o| ids.contains(&o.id)) {
            o.cadre.x = (i64::from(o.cadre.x) + x) as u32;
            o.cadre.y = (i64::from(o.cadre.y) + y) as u32;
        }
    }
    fn signature(&self, d: &Document) -> String {
        let mut copie = self.clone();
        copie.approbation = None;
        // Le papier uni ne montrait rien de ce que l'auteur gardait : un accord donné à cette
        // image-là ne vaut pas pour celle qui le représente.
        if self.autonome && self.objets.iter().any(|o| o.conserve) {
            let mut gardees = vec![];
            for o in copie.objets.iter_mut().filter(|o| o.conserve) {
                o.conserve = false;
                gardees.push(o.id);
            }
            return empreinte_sha256(
                format!("gardées et représentées {gardees:?} {}", copie.signature(d)).as_bytes(),
            );
        }
        if !d.cotes.is_empty() {
            let mut sans = d.clone();
            sans.cotes.clear();
            return empreinte_sha256(
                &serde_json::to_vec(&(self.signature(&sans), &d.cotes))
                    .expect("cotes sérialisables"),
            );
        }
        empreinte_sha256(
            &serde_json::to_vec(&(
                &d.origine.sha256,
                d.origine.largeur,
                d.origine.hauteur,
                d.annotations_visibles().as_ref(),
                &d.cadre,
                d.rognage,
                copie,
            ))
            .expect("illustration sérialisable"),
        )
    }
    pub fn valider(&mut self, d: &Document) -> Result<(), String> {
        self.verifier(d.origine.largeur, d.origine.hauteur)?;
        if self.objets.is_empty() || self.objets.iter().any(|o| o.a_revoir) {
            return Err("formes absentes ou encore à vérifier".into());
        }
        self.approbation = Some(self.signature(d));
        Ok(())
    }
    pub fn validee(&self, d: &Document) -> bool {
        self.approbation
            .as_ref()
            .is_some_and(|s| *s == self.signature(d))
            && !self.objets.is_empty()
            && !self.objets.iter().any(|o| o.a_revoir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Annotation, GenreMasque, ImageRvba, LigneLue, OrigineChargee, Point, RectPx, ZoneMasque,
        encoder_png,
    };
    fn z(x: u32, y: u32, w: u32, h: u32) -> RectPx {
        RectPx {
            x,
            y,
            largeur: w,
            hauteur: h,
        }
    }
    fn document(valeur: u8) -> (Document, OrigineChargee) {
        let mut pixels = [235, 238, 240, 255].repeat(160 * 100);
        for y in 40..56 {
            for x in 80..102 {
                pixels[(y * 160 + x) * 4] = valeur;
            }
        }
        let png = encoder_png(&ImageRvba::new(160, 100, pixels).unwrap()).unwrap();
        let (mut d, _) = Document::nouveau("prive.png", &png).unwrap();
        let o = OrigineChargee::charger(&d.origine, &png).unwrap();
        d.annotations.push(Annotation::Masque {
            zone: ZoneMasque::Rectangle(z(80, 40, 22, 16)),
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        });
        d.rognage = Some(z(10, 10, 140, 80));
        (d, o)
    }
    fn illustration() -> Illustration {
        let mut i = Illustration {
            autonome: true,
            ..Default::default()
        };
        i.style.palette[3] = Couleur::opaque(0x32, 0xc0, 0x71);
        i.objets = vec![
            Objet::nouveau(1, z(20, 18, 44, 12), Forme::Barre, 1),
            Objet::nouveau(2, z(76, 38, 47, 15), Forme::Plus, 3),
            Objet::nouveau(3, z(5, 59, 39, 14), Forme::Image, 3),
        ];
        i
    }
    #[test]
    fn version_minimale_et_controle_de_toute_modification() {
        let (mut d, _) = document(8);
        assert_eq!(d.version(), 10);
        let mut i = illustration();
        i.valider(&d).unwrap();
        d.illustration = Some(i);
        assert_eq!(d.version(), 11);
        assert_eq!(Document::lire(&d.ecrire()).unwrap(), d);
        assert!(Document::lire(&d.ecrire().replace("\"version\": 11", "\"version\": 10")).is_err());
        assert!(svg(&d).is_ok());
        d.illustration.as_mut().unwrap().objets[0].couleur = 2;
        assert!(svg(&d).is_err());
        d.illustration.as_mut().unwrap().objets[0].cadre.x = u32::MAX;
        assert!(d.valider().is_err());
        d.illustration = None;
        assert_eq!(d.version(), 10);
    }
    #[test]
    fn svg_ne_conserve_aucun_fragment_sous_un_masque_ou_au_bord() {
        let (mut d, o) = document(8);
        let mut i = illustration();
        i.valider(&d).unwrap();
        d.illustration = Some(i);
        let s = svg(&d).unwrap();
        assert_eq!(s.matches("<rect ").count(), 3);
        for interdit in [
            "image", "href", "prive", "text", "script", "metadata", "clipPath", "path", "#32c071",
            "data:",
        ] {
            assert!(!s.contains(interdit), "{s}");
        }
        let sans_masque = s
            .lines()
            .filter(|l| !l.contains("#000000"))
            .collect::<String>();
        assert_eq!(sans_masque.matches("<rect ").count(), 2);
        let sortie = o.aplatir(&d).unwrap();
        assert_eq!(sortie.pixel(74, 34), [0, 0, 0, 255]);
        assert_eq!(sortie.pixel(69, 34), [247, 249, 252, 255]);
        assert_eq!(sortie.pixel(12, 56), [247, 249, 252, 255]);
        d.annotations.push(Annotation::Masque {
            zone: ZoneMasque::Ellipse(z(2, 2, 16, 16)),
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        });
        let mut autre = d.illustration.take().unwrap();
        autre.valider(&d).unwrap();
        d.illustration = Some(autre);
        assert!(svg(&d).is_err());
    }
    #[test]
    fn ni_les_couleurs_ni_les_propositions_ne_lisent_ce_que_le_masque_recouvre() {
        let calcul = |valeur| {
            let (mut d, o) = document(valeur);
            if let Annotation::Masque { motif, .. } = &mut d.annotations[0] {
                *motif = GenreMasque::Pixelisation { grain: 10 };
            }
            let image = analyse(&d, &o).unwrap();
            let lignes = [[63., 30., 44., 14.], [14., 20., 40., 12.]].map(|cadre| LigneLue {
                cadre,
                texte: "secret".into(),
                mots: vec![],
            });
            let p = propositions(&d, &image, &lignes, &Style::default());
            assert!(p.iter().all(|o| !touche(o.cadre, z(80, 40, 22, 16))));
            assert!(!serde_json::to_string(&p).unwrap().contains("secret"));
            (palette(&d, &image), p, image)
        };
        assert_eq!(calcul(0), calcul(255));
    }
    #[test]
    fn la_recapture_conserve_les_identites_et_demande_de_revoir_les_formes() {
        let (mut d, _) = document(8);
        let mut i = illustration();
        i.valider(&d).unwrap();
        d.illustration = Some(i);
        crate::actualisation::adapter(&mut d, 2.);
        let i = d.illustration.as_ref().unwrap();
        assert!(i.approbation.is_none());
        assert!(i.objets.iter().all(|o| o.a_revoir));
        assert_eq!(i.objets[0].cadre, z(40, 36, 88, 24));
        assert_eq!(i.objets[0].id, 1);
        assert!(dans(i.objets[0].cadre, Point::new(47., 40.)));
    }
}
