//! Les dessins restent des objets du document. La base, elle, est déjà occultée.
use super::*;
use ccraft_coeur::{
    Alignement, FormeEtape, Graisse, ProfilDeFleche, Rect as Zone, Silhouette, Trace,
};

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Mode {
    #[default]
    Main,
    Deplacer,
    Crayon,
    Surligneur,
    Fleche,
    Rectangle,
    Ellipse,
    Texte,
    Numero,
    Laser,
    Projecteur,
    Loupe,
    Zoom,
    Masque,
}
impl Mode {
    pub fn effet(self) -> bool {
        matches!(
            self,
            Self::Laser | Self::Projecteur | Self::Loupe | Self::Zoom
        )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Fond {
    Blanc,
    Noir,
    Grille,
}
impl Fond {
    pub fn creer(self, reference: &ImageRvba) -> Resultat<Arc<ImageRvba>> {
        let [w, h] = taille(reference);
        let mut pixels = Vec::with_capacity(reference.octets().len());
        for y in 0..h {
            for x in 0..w {
                pixels.extend_from_slice(&match self {
                    Self::Noir => [22, 30, 44, 255],
                    Self::Grille if x % 32 == 0 || y % 32 == 0 => [201, 214, 229, 255],
                    _ => [255; 4],
                });
            }
        }
        Ok(Arc::new(
            ImageRvba::new(w, h, pixels)
                .map_err(|e| e.to_string())?
                .avec_densite(reference.densite()),
        ))
    }
}

#[derive(Clone)]
pub(super) struct Dessin {
    pub objet: Annotation,
    pub fin: Option<u64>,
}
#[derive(Clone)]
pub(super) struct Scene {
    pub base: Arc<ImageRvba>,
    pub dessins: Vec<Dessin>,
    pub legende: String,
}
impl Scene {
    pub fn nouvelle(base: Arc<ImageRvba>) -> Self {
        Self {
            base,
            dessins: vec![],
            legende: String::new(),
        }
    }
    pub fn garder(&self) -> Self {
        let mut copie = self.clone();
        for d in &mut copie.dessins {
            d.fin = None;
        }
        copie
    }
    pub fn expirer(&mut self, ms: u64) -> bool {
        let n = self.dessins.len();
        self.dessins.retain(|d| d.fin.is_none_or(|fin| ms < fin));
        self.dessins.len() != n
    }
    pub fn prise(&self) -> Resultat<(crate::actualisation::Prise, String)> {
        let mut p = crate::actualisation::Prise::image(&self.base)?;
        p.document.annotations = self.objets();
        p.document.valider().map_err(|e| e.to_string())?;
        Ok((p, self.legende.clone()))
    }
    /// La même image, les mêmes dessins et la même légende.
    pub fn pareille(&self, autre: &Self) -> bool {
        Arc::ptr_eq(&self.base, &autre.base)
            && self.legende == autre.legende
            && self.objets() == autre.objets()
    }
    fn objets(&self) -> Vec<Annotation> {
        self.dessins.iter().map(|d| d.objet.clone()).collect()
    }
    fn numero(&self) -> u32 {
        self.dessins
            .iter()
            .filter_map(|d| match d.objet {
                Annotation::Etape { numero, .. } => Some(numero),
                _ => None,
            })
            .max()
            .unwrap_or(0)
            + 1
    }
    fn deplacer(&self, a: Point, b: Point) -> Option<(usize, Annotation)> {
        self.dessins.iter().enumerate().rev().find_map(|(i, d)| {
            let r = d.objet.boite()?;
            if a.x < r.x - 5.
                || a.x > r.x + r.largeur + 5.
                || a.y < r.y - 5.
                || a.y > r.y + r.hauteur + 5.
            {
                return None;
            }
            let dx = (b.x - a.x).clamp(
                (-r.x).min(0.),
                (self.base.largeur() as f32 - r.x - r.largeur).max(0.),
            );
            let dy = (b.y - a.y).clamp(
                (-r.y).min(0.),
                (self.base.hauteur() as f32 - r.y - r.hauteur).max(0.),
            );
            Some((i, d.objet.decalee(dx.round() as i64, dy.round() as i64)?))
        })
    }
}

pub(super) struct Stylet {
    pub mode: Mode,
    pub verrou: bool,
    pub couleur: Couleur,
    pub largeur: f32,
    pub duree: u64,
    pub texte: String,
    pub points: Vec<Point>,
    pub pointeur: Option<Point>,
    pub halo: bool,
    pub trainee: bool,
    pub impulsion: bool,
    pub suivre: bool,
    pub appuye: bool,
    onde: Option<(u64, Point)>,
    chemin: std::collections::VecDeque<(u64, Point)>,
}
pub(super) const COULEURS: [Couleur; 4] = [
    Couleur::opaque(244, 80, 31),
    Couleur::opaque(30, 100, 230),
    Couleur::opaque(12, 154, 109),
    Couleur::opaque(250, 198, 23),
];
impl Default for Stylet {
    fn default() -> Self {
        Self {
            mode: Mode::Main,
            verrou: false,
            couleur: COULEURS[0],
            largeur: 4.,
            duree: 0,
            texte: String::new(),
            points: vec![],
            pointeur: None,
            halo: true,
            trainee: true,
            impulsion: true,
            suivre: false,
            appuye: false,
            onde: None,
            chemin: Default::default(),
        }
    }
}
fn zone(a: Point, b: Point) -> Zone {
    Zone {
        x: a.x.min(b.x),
        y: a.y.min(b.y),
        largeur: (a.x - b.x).abs(),
        hauteur: (a.y - b.y).abs(),
    }
}
fn disque(p: Point, r: f32) -> Zone {
    Zone {
        x: p.x - r,
        y: p.y - r,
        largeur: r * 2.,
        hauteur: r * 2.,
    }
}
fn cercle(p: Point, r: f32, couleur: Couleur, plein: bool) -> Annotation {
    Annotation::Ellipse {
        zone: disque(p, r),
        trace: (!plein).then_some(Trace {
            couleur,
            epaisseur: 3.,
        }),
        fond: plein.then_some(couleur),
        rotation: 0.,
        ombre: false,
    }
}

impl Stylet {
    pub fn choisir(&mut self, mode: Mode) {
        self.mode = mode;
        self.points.clear();
        self.pointeur = None;
        self.chemin.clear();
        self.onde = None;
        self.appuye = false;
    }
    pub fn pointer(&mut self, ms: u64, p: Option<Point>, appuye: bool) {
        self.pointeur = p;
        if let Some(p) = p
            && self.mode == Mode::Laser
        {
            if self.impulsion && appuye && !self.appuye {
                self.onde = Some((ms, p))
            }
            if self.trainee && self.chemin.back().is_none_or(|(_, q)| *q != p) {
                self.chemin.push_back((ms, p));
                if self.chemin.len() > 32 {
                    self.chemin.pop_front();
                }
            }
        }
        self.appuye = appuye;
    }
    pub fn animer(&mut self, ms: u64) -> bool {
        let change = !self.chemin.is_empty() || self.onde.is_some();
        self.chemin.retain(|(debut, _)| ms < debut + 320);
        if self.onde.is_some_and(|(debut, _)| ms >= debut + 480) {
            self.onde = None;
        }
        change
    }
    pub fn masque(&self) -> Option<RectPx> {
        let z = zone(*self.points.first()?, *self.points.last()?);
        if z.largeur < 1. || z.hauteur < 1. {
            return None;
        }
        let (x, y) = (z.x.floor() as u32, z.y.floor() as u32);
        Some(RectPx {
            x,
            y,
            largeur: (z.x + z.largeur).ceil() as u32 - x,
            hauteur: (z.y + z.hauteur).ceil() as u32 - y,
        })
    }
    fn dessin(&self, s: &Scene) -> Option<Annotation> {
        let de = *self.points.first()?;
        let vers = *self.points.last()?;
        let zone = zone(de, vers);
        let couleur = self.couleur;
        let trace = Trace {
            couleur,
            epaisseur: self.largeur,
        };
        Some(match self.mode {
            Mode::Fleche if de != vers => Annotation::Fleche {
                de,
                vers,
                trace,
                milieu: None,
                double: false,
                profil: ProfilDeFleche::Classique,
                ombre: false,
            },
            Mode::Rectangle if zone.largeur >= 1. && zone.hauteur >= 1. => Annotation::Rectangle {
                zone,
                trace: Some(trace),
                fond: None,
                rotation: 0.,
                ombre: false,
            },
            Mode::Ellipse if zone.largeur >= 1. && zone.hauteur >= 1. => Annotation::Ellipse {
                zone,
                trace: Some(trace),
                fond: None,
                rotation: 0.,
                ombre: false,
            },
            Mode::Crayon if self.points.len() > 1 => Annotation::Crayon {
                points: self.points.clone(),
                trace,
                ombre: false,
            },
            Mode::Surligneur if self.points.len() > 1 => Annotation::Surligneur {
                points: self.points.clone(),
                trace: Trace {
                    couleur: Couleur { a: 95, ..couleur },
                    epaisseur: self.largeur * 5.,
                },
            },
            Mode::Numero => Annotation::Etape {
                numero: s.numero(),
                centre: vers,
                taille: self.largeur * 3. + 22.,
                forme: FormeEtape::Cercle,
                couleur,
                ombre: false,
            },
            Mode::Texte if !self.texte.trim().is_empty() => Annotation::Texte {
                position: vers,
                texte: self.texte.clone(),
                taille: 18. + self.largeur * 2.,
                couleur,
                graisse: Graisse::Grasse,
                contour: None,
                fond: None,
                pointe: None,
                alignement: Alignement::Gauche,
                forme: None,
                queue: None,
                bord: None,
                ombre: false,
                rotation: 0.,
            },
            _ => return None,
        })
    }
    fn mouvement(&self, s: &Scene) -> Option<(usize, Annotation)> {
        if self.mode != Mode::Deplacer {
            return None;
        }
        s.deplacer(*self.points.first()?, *self.points.last()?)
    }
    pub fn terminer(&mut self, s: &mut Scene, ms: u64, permanent: bool) -> Resultat<()> {
        if let Some((i, objet)) = self.mouvement(s) {
            s.dessins[i].objet = objet
        } else if let Some(objet) = self.dessin(s) {
            if s.dessins.len() >= 512 {
                self.points.clear();
                return Err(tr().direct.limite.into());
            }
            if matches!(objet, Annotation::Texte { .. }) {
                annoter_direct(&s.base, std::slice::from_ref(&objet)).map_err(|e| e.to_string())?;
            }
            s.dessins.push(Dessin {
                objet,
                fin: (!permanent && self.duree > 0).then_some(ms + self.duree),
            });
        }
        self.points.clear();
        if !self.verrou {
            self.choisir(Mode::Main)
        }
        Ok(())
    }
    fn effets(&self, ms: u64, objets: &mut Vec<Annotation>, [w, h]: [u32; 2]) {
        let couleur = self.couleur;
        if self.mode == Mode::Laser {
            for &(t, p) in &self.chemin {
                let a = 1. - (ms - t) as f32 / 320.;
                if a > 0. {
                    objets.push(cercle(
                        p,
                        2. + 3. * a,
                        Couleur {
                            a: (145. * a) as u8,
                            ..couleur
                        },
                        true,
                    ));
                }
            }
            if let Some((t, p)) = self.onde {
                objets.push(cercle(p, 10. + (ms - t) as f32 / 16., couleur, false));
            }
        }
        let Some(p) = self.pointeur else { return };
        match self.mode {
            Mode::Laser => {
                if self.halo {
                    objets.push(cercle(p, 22., Couleur { a: 66, ..couleur }, true));
                }
                objets.push(cercle(p, 7., couleur, true));
                objets.push(cercle(p, 3., Couleur::opaque(255, 255, 255), true));
            }
            Mode::Projecteur => objets.push(Annotation::Projecteur {
                zone: disque(p, (w.min(h) as f32 * 0.24).clamp(35., 160.)),
                forme: Silhouette::Ellipse,
                voile: Couleur {
                    r: 4,
                    v: 9,
                    b: 24,
                    a: 172,
                },
            }),
            Mode::Loupe => {
                let d = w.min(h).min(88);
                let x = (p.x as u32).saturating_sub(d / 2).min(w - d);
                let y = (p.y as u32).saturating_sub(d / 2).min(h - d);
                objets.push(Annotation::Loupe {
                    zone: RectPx {
                        x,
                        y,
                        largeur: d,
                        hauteur: d,
                    },
                    centre: p,
                    grossissement: 2,
                    forme: Silhouette::Ellipse,
                    trace: Trace {
                        couleur,
                        epaisseur: 3.,
                    },
                    lien: None,
                });
            }
            _ => (),
        }
    }
    pub fn composer(&self, s: &Scene, ms: u64) -> Resultat<Arc<ImageRvba>> {
        let mut objets = s.objets();
        if let Some((i, a)) = self.mouvement(s) {
            objets[i] = a
        }
        if let Some(a) = self.dessin(s) {
            objets.push(a)
        }
        let dimensions = taille(&s.base);
        self.effets(ms, &mut objets, dimensions);
        let image = if objets.is_empty() {
            s.base.clone()
        } else {
            Arc::new(annoter_direct(&s.base, &objets).map_err(|e| e.to_string())?)
        };
        if let Some(p) = self.pointeur
            && self.mode == Mode::Zoom
        {
            let zone = ccraft_coeur::instant::demo::zoom(dimensions, [p.x as u32, p.y as u32], 200);
            return Ok(Arc::new(
                ccraft_coeur::instant::demo::ajuster(&image, zone, dimensions)
                    .map_err(erreur)?
                    .avec_densite(image.densite()),
            ));
        }
        Ok(image)
    }
}
