//! Un atelier local, indépendant du document ouvert dans l'éditeur.
mod disque;
mod interface;
#[cfg(test)]
mod tests;
mod toile;

use crate::{
    actualisation::{Actualisation, Prise},
    configuration::Partage,
    dialogues::Dialogue,
    langue::tr,
    modele::Outil,
    selection::{DerniereZone, Reprise},
};
use ccraft_coeur::{
    ImageRvba,
    montage::{self, Disposition, Extrait, Plan, Style},
};
use eframe::egui;
use std::{collections::VecDeque, sync::Arc};

const HISTORIQUE: usize = 32;
const VERSIONS: usize = 8;
#[derive(Clone)]
struct Piece {
    prise: Arc<Prise>,
    versions: VecDeque<Arc<Prise>>,
    legende: String,
    style: Style,
}
impl Piece {
    fn nouvelle(p: Prise) -> Self {
        Self {
            prise: Arc::new(p),
            versions: VecDeque::new(),
            legende: String::new(),
            style: Style::default(),
        }
    }
    fn remplacer(&mut self, prise: Arc<Prise>) {
        self.versions
            .push_front(std::mem::replace(&mut self.prise, prise));
        self.versions.truncate(VERSIONS);
    }
    fn image(&self) -> Result<ImageRvba, String> {
        let p = &self.prise;
        ccraft_coeur::studio::Source::document(&p.document, &p.origine()?)
            .map(|s| s.image)
            .map_err(|_| tr().montage.protection.to_owned())
    }
}
#[derive(Clone)]
struct Etat {
    nom: String,
    pieces: Vec<Piece>,
    active: usize,
    mode: Disposition,
    espace: u32,
}

impl Etat {
    fn rendu(&self) -> Result<(Plan, ImageRvba), String> {
        self.rendu_avec(&mut Vec::new())
    }

    fn rendu_avec(
        &self,
        cache: &mut Vec<(Arc<Prise>, ImageRvba)>,
    ) -> Result<(Plan, ImageRvba), String> {
        cache.retain(|(v, _)| self.pieces.iter().any(|p| Arc::ptr_eq(&p.prise, v)));
        let mut pixels = 0_u64;
        for piece in &self.pieces {
            let z = piece.prise.document.zone_gardee();
            pixels += u64::from(z.largeur) * u64::from(z.hauteur);
            if pixels > 64 * 1024 * 1024 {
                return Err(tr().montage.limite.into());
            }
            if !cache.iter().any(|(v, _)| Arc::ptr_eq(&piece.prise, v)) {
                cache.push((piece.prise.clone(), piece.image()?));
            }
        }
        let extraits: Vec<_> = self
            .pieces
            .iter()
            .map(|p| Extrait {
                image: &cache
                    .iter()
                    .find(|(v, _)| Arc::ptr_eq(&p.prise, v))
                    .unwrap()
                    .1,
                style: p.style,
                legende: &p.legende,
            })
            .collect();
        montage::composer(&extraits, self.mode, self.espace)
            .ok_or_else(|| tr().montage.limite.into())
    }
    fn deplacer(&mut self, vers: usize) {
        let piece = self.pieces.remove(self.active);
        self.pieces.insert(vers, piece);
        self.active = vers;
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Fichier {
    Ouvrir,
    Source,
    Projet,
    Image,
    Separes,
}
#[derive(Clone, Copy, PartialEq)]
enum Quitter {
    Retour,
    Ouvrir,
}
struct Apercu {
    plan: Plan,
    tuiles: Vec<(egui::Rect, egui::TextureHandle)>,
}
pub struct Atelier {
    projet: Etat,
    avant: VecDeque<Etat>,
    apres: Vec<Etat>,
    prive: bool,
    modifie: bool,
    abandon_confirme: bool,
    verifie: bool,
    reprise: Option<Actualisation>,
    a_revoir: Option<(Prise, crate::actualisation::Vue)>,
    demande: bool,
    fichier: Option<Dialogue<Fichier>>,
    quitter: Option<Quitter>,
    message: String,
    apercu: Option<Apercu>,
    flottant: Option<egui::Vec2>,
    outil: Option<Outil>,
    sortie: bool,
    glisse: Option<usize>,
    depart: Option<egui::Pos2>,
    generation: u64,
    zoom: bool,
    rendus: Vec<(Arc<Prise>, ImageRvba)>,
    vignettes: Vec<(Arc<Prise>, egui::TextureHandle)>,
}

impl Atelier {
    pub fn nouveau(prise: Option<Prise>, prive: bool) -> Self {
        Self {
            prive: prive || prise.as_ref().is_some_and(|p| p.prive),
            projet: Etat {
                nom: tr().montage.nom.into(),
                pieces: prise.into_iter().map(Piece::nouvelle).collect(),
                active: 0,
                mode: Disposition::Colonne,
                espace: 24,
            },
            avant: VecDeque::new(),
            apres: Vec::new(),
            modifie: false,
            abandon_confirme: false,
            verifie: false,
            reprise: None,
            a_revoir: None,
            demande: false,
            fichier: None,
            quitter: None,
            message: String::new(),
            apercu: None,
            flottant: None,
            outil: None,
            sortie: false,
            glisse: None,
            depart: None,
            generation: 0,
            zoom: false,
            rendus: Vec::new(),
            vignettes: Vec::new(),
        }
    }

    fn invalider(&mut self) {
        self.verifie = false;
        self.modifie = true;
        self.apercu = None;
        self.depart = None;
        self.message.clear();
    }
    fn modifier(&mut self, f: impl FnOnce(&mut Etat)) {
        self.avant.push_front(self.projet.clone());
        self.avant.truncate(HISTORIQUE);
        self.apres.clear();
        f(&mut self.projet);
        self.invalider();
    }
    fn annuler(&mut self, retablir: bool) {
        if retablir {
            if let Some(e) = self.apres.pop() {
                self.avant
                    .push_front(std::mem::replace(&mut self.projet, e));
                self.invalider();
            }
        } else if let Some(e) = self.avant.pop_front() {
            self.apres.push(std::mem::replace(&mut self.projet, e));
            self.invalider();
        }
    }

    fn remplacer(&mut self, p: Prise) {
        self.prive |= p.prive;
        self.verifie = false;
        if p.document
            .illustration
            .as_ref()
            .is_some_and(|i| !i.validee(&p.document))
        {
            // Un cadrage ou une annotation invalide aussi l'approbation de
            // l'illustration. La pièce en place reste intacte jusqu'au choix.
            self.a_revoir = Some((p, Default::default()));
            return;
        }
        self.modifier(|e| e.pieces[e.active].remplacer(Arc::new(p)));
    }
    fn restaurer(&mut self, i: usize) {
        self.modifier(|e| {
            let p = &mut e.pieces[e.active];
            if let Some(ancienne) = p.versions.remove(i) {
                p.remplacer(ancienne);
            }
        });
    }

    pub fn collecte(&self) -> bool {
        self.reprise.is_none()
    }
    pub fn demande_de_prise(&mut self) -> Option<Reprise> {
        if let Some(a) = &mut self.reprise {
            return a.demande_de_prise();
        }
        std::mem::take(&mut self.demande).then(Reprise::default)
    }
    pub fn recevoir(&mut self, r: Option<Result<Prise, String>>, c: &Partage, ctx: &egui::Context) {
        let Some(r) = r else { return };
        if let Some(a) = &mut self.reprise {
            a.recevoir(r, c, ctx);
        } else {
            self.ajouter(r.map(|p| vec![p]));
        }
    }
    pub fn ajouter(&mut self, r: Result<Vec<Prise>, String>) {
        let prises = match r {
            Ok(v) => v,
            Err(e) => {
                self.message = e;
                return;
            }
        };
        if prises.is_empty() || prises.len() + self.projet.pieces.len() > montage::MAX_PIECES {
            self.message = tr().montage.limite.into();
            return;
        }
        self.prive |= prises.iter().any(|p| p.prive);
        self.modifier(|e| {
            for p in prises {
                let mut piece = Piece::nouvelle(p);
                if e.mode == Disposition::Libre {
                    let d = e.pieces.len() as u32 * 32;
                    piece.style.position = [d, d];
                }
                e.pieces.push(piece);
            }
            e.active = e.pieces.len() - 1;
        });
    }
    pub fn attend_une_reponse(&self) -> bool {
        self.quitter.is_some()
    }
    pub fn demander_fermeture(&mut self) {
        if self.fichier.is_none() {
            if self.a_revoir.is_some() {
                self.a_revoir = None;
            } else if self.reprise.is_some() {
                self.reprise = None;
            } else {
                self.quitter = Some(Quitter::Retour);
            }
        }
    }
}
