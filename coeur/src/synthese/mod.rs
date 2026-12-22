//! Les extraits sont des vues privées du rendu protégé. Les intervalles
//! [début, fin[ sont toujours exprimés dans le recadrage initial.
mod analyse;
mod modele;
mod rendu;
use crate::{Annotation, Document, ImageRvba, OrigineChargee, RectPx, studio::Source};
pub use analyse::*;
pub use modele::*;
use serde::{Deserialize, Serialize};
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refus {
    Source,
    Format,
    Vide,
    Loupe,
    Limite,
    Reperes,
    Revoir,
    Destination,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Axe {
    Lignes,
    Colonnes,
}
pub const AXES: [Axe; 2] = [Axe::Lignes, Axe::Colonnes];
impl Axe {
    pub fn taille(self, z: RectPx) -> u32 {
        match self {
            Self::Lignes => z.hauteur,
            Self::Colonnes => z.largeur,
        }
    }
    pub fn origine(self, z: RectPx) -> u32 {
        match self {
            Self::Lignes => z.y,
            Self::Colonnes => z.x,
        }
    }
    pub fn bande(self, z: RectPx) -> Bande {
        let debut = self.origine(z);
        Bande {
            axe: self,
            debut,
            fin: debut + self.taille(z),
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Bande {
    pub axe: Axe,
    pub debut: u32,
    pub fin: u32,
}
impl Bande {
    pub fn touche(self, z: RectPx) -> bool {
        let b = self.axe.bande(z);
        self.debut < b.fin && self.fin > b.debut
    }
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    #[default]
    Presentation,
    Documentation,
    Preuve,
}
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Raccord {
    #[default]
    Invisible,
    Droit,
    Ondule,
    Dechire,
    Pointille,
    Legende,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub bandes: Vec<Bande>,
    pub garder: bool,
    pub protections: Vec<Bande>,
    pub mode: Mode,
    pub raccord: Raccord,
    pub sans_loupes: bool,
}
pub(crate) fn fusionner(mut bandes: Vec<Bande>) -> Vec<Bande> {
    bandes.sort_by_key(|b| (b.axe as u8, b.debut));
    let mut v: Vec<Bande> = vec![];
    for b in bandes {
        if let Some(p) = v.last_mut()
            && p.axe == b.axe
            && p.fin >= b.debut
        {
            p.fin = p.fin.max(b.fin)
        } else {
            v.push(b)
        }
    }
    v
}
pub(crate) fn inverse(axe: Axe, taille: u32, bandes: &[Bande]) -> Vec<Bande> {
    let mut debut = 0;
    let mut v = vec![];
    for b in bandes.iter().filter(|b| b.axe == axe) {
        if debut < b.debut {
            v.push(Bande {
                axe,
                debut,
                fin: b.debut,
            })
        }
        debut = b.fin;
    }
    if debut < taille {
        v.push(Bande {
            axe,
            debut,
            fin: taille,
        })
    }
    v
}
impl Plan {
    pub fn style(&self) -> Raccord {
        match (self.mode, self.raccord) {
            (Mode::Preuve, _) | (Mode::Documentation, Raccord::Invisible) => Raccord::Legende,
            (_, r) => r,
        }
    }
    pub fn coupes(&self, z: RectPx) -> Result<Vec<Bande>, Refus> {
        if self.bandes.len() + self.protections.len() > 512 {
            return Err(Refus::Limite);
        }
        if self
            .bandes
            .iter()
            .chain(&self.protections)
            .any(|b| b.debut >= b.fin || b.fin > b.axe.taille(z))
        {
            return Err(Refus::Vide);
        }
        let selection = fusionner(self.bandes.clone());
        let mut v = vec![];
        for axe in AXES {
            let n = axe.taille(z);
            let mut gardees = if self.garder && selection.iter().any(|b| b.axe == axe) {
                selection.iter().copied().filter(|b| b.axe == axe).collect()
            } else {
                inverse(axe, n, &selection)
            };
            gardees.extend(self.protections.iter().filter(|b| b.axe == axe));
            if gardees.is_empty() {
                return Err(Refus::Vide);
            }
            v.extend(inverse(axe, n, &fusionner(gardees)));
        }
        Ok(v)
    }
}

pub struct Prise {
    pub source: Source,
    pub original: RectPx,
    sans_loupes: Option<ImageRvba>,
    annotations: Vec<(RectPx, bool)>,
    cibles: Vec<RectPx>,
    hors_cadre: bool,
}
impl Prise {
    pub fn png(png: &[u8]) -> Result<Self, Refus> {
        let source = Source::png(png).map_err(|_| Refus::Source)?;
        Ok(Self {
            original: source.zone(),
            source,
            sans_loupes: None,
            annotations: vec![],
            cibles: vec![],
            hors_cadre: false,
        })
    }
    pub fn document(d: &Document, o: &OrigineChargee) -> Result<Self, Refus> {
        let source = Source::document(d, o).map_err(|_| Refus::Source)?;
        let z = d.zone_gardee();
        let mut p = Self {
            original: z,
            source,
            sans_loupes: None,
            annotations: vec![],
            cibles: vec![],
            hors_cadre: false,
        };
        for a in d.pile_visible() {
            if let Annotation::Loupe { zone, .. } = a {
                if crate::illustration::contient(z, *zone) {
                    p.cibles.push(RectPx {
                        x: zone.x - z.x,
                        y: zone.y - z.y,
                        ..*zone
                    })
                } else {
                    p.hors_cadre = true
                }
            }
            if !a.est_un_masque()
                && let Some(r) = a.boite()
            {
                let x = (r.x.floor() as u32).max(z.x);
                let y = (r.y.floor() as u32).max(z.y);
                let fin_x = ((r.x + r.largeur).ceil() as u32).min(z.x + z.largeur);
                let fin_y = ((r.y + r.hauteur).ceil() as u32).min(z.y + z.hauteur);
                if fin_x > x && fin_y > y {
                    p.annotations.push((
                        RectPx {
                            x: x - z.x,
                            y: y - z.y,
                            largeur: fin_x - x,
                            hauteur: fin_y - y,
                        },
                        matches!(a, Annotation::Loupe { .. }),
                    ))
                }
            }
        }
        if p.a_des_loupes() {
            let mut copie = d.clone();
            copie.annotations = d
                .pile_visible()
                .filter(|a| !matches!(a, Annotation::Loupe { .. }))
                .cloned()
                .collect();
            copie.objets.clear();
            p.sans_loupes = Some(Source::rendu_protege(&copie, o).map_err(|_| Refus::Source)?);
        }
        Ok(p)
    }
    pub fn a_des_loupes(&self) -> bool {
        self.hors_cadre || !self.cibles.is_empty()
    }
    pub fn image(&self, plan: &Plan) -> &ImageRvba {
        if plan.sans_loupes
            && let Some(i) = &self.sans_loupes
        {
            return i;
        }
        &self.source.image
    }
    pub fn conserver_cibles(&self, plan: &mut Plan) -> Result<(), Refus> {
        if self.hors_cadre {
            return Err(Refus::Loupe);
        }
        let coupes = plan.coupes(self.source.zone())?;
        for &z in &self.cibles {
            for b in &coupes {
                if b.touche(z) {
                    plan.protections.push(b.axe.bande(z))
                }
            }
        }
        plan.protections = fusionner(std::mem::take(&mut plan.protections));
        Ok(())
    }
    pub fn bilan(&self, plan: &Plan) -> Result<Bilan, Refus> {
        let coupes = plan.coupes(self.source.zone())?;
        let touche = |z: RectPx| coupes.iter().any(|b| b.touche(z));
        let loupes =
            !plan.sans_loupes && (self.hors_cadre || self.cibles.iter().copied().any(touche));
        let annotations = self
            .annotations
            .iter()
            .filter(|(z, l)| (!plan.sans_loupes || !*l) && touche(*z))
            .count();
        let masques = self
            .source
            .masques
            .iter()
            .copied()
            .filter(|z| touche(*z))
            .count();
        let [hauteur, largeur] = AXES.map(|axe| {
            coupes
                .iter()
                .filter(|b| b.axe == axe)
                .fold(axe.taille(self.original), |n, b| {
                    n - (b.fin - b.debut) + plan.style().epaisseur()
                })
        });
        if u64::from(largeur) * u64::from(hauteur) > 100_000_000 {
            return Err(Refus::Limite);
        }
        Ok(Bilan {
            coupes,
            largeur,
            hauteur,
            loupes,
            annotations,
            masques,
        })
    }
}
pub struct Bilan {
    pub coupes: Vec<Bande>,
    pub largeur: u32,
    pub hauteur: u32,
    pub loupes: bool,
    pub annotations: usize,
    pub masques: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Extrait {
    pub nom: String,
    pub plan: Plan,
    pub revoir: bool,
    pub issu_modele: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Etat {
    pub extraits: Vec<Extrait>,
    pub actif: usize,
}
impl Etat {
    pub fn extrait(&self) -> &Extrait {
        &self.extraits[self.actif]
    }
    pub fn courant(&mut self) -> &mut Extrait {
        &mut self.extraits[self.actif]
    }
    pub fn ajouter(&mut self, nom: String, plan: Plan, revoir: bool) {
        self.actif = self.extraits.len();
        self.extraits.push(Extrait {
            nom,
            plan,
            revoir,
            issu_modele: revoir,
        });
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Projet {
    version: u32,
    empreinte_source: String,
    recadrage: RectPx,
    pub etat: Etat,
    avant: Vec<Etat>,
    apres: Vec<Etat>,
}
impl Projet {
    pub fn nouveau(p: &Prise, nom: String) -> Self {
        let mut etat = Etat {
            extraits: vec![],
            actif: 0,
        };
        etat.ajouter(nom, Plan::default(), false);
        Self {
            version: 1,
            empreinte_source: p.source.empreinte.clone(),
            recadrage: p.original,
            etat,
            avant: vec![],
            apres: vec![],
        }
    }
    pub fn lire(json: &[u8], p: &Prise) -> Result<Self, Refus> {
        let s: Self = serde_json::from_slice(json).map_err(|_| Refus::Format)?;
        s.verifier(p)?;
        Ok(s)
    }
    pub fn verifier(&self, p: &Prise) -> Result<(), Refus> {
        if self.version != 1 || self.avant.len() + self.apres.len() > 50 {
            return Err(Refus::Format);
        }
        if self.empreinte_source != p.source.empreinte || self.recadrage != p.original {
            return Err(Refus::Source);
        }
        for e in self.avant.iter().chain(&self.apres).chain([&self.etat]) {
            if e.actif >= e.extraits.len() || e.extraits.len() > 64 {
                return Err(Refus::Format);
            }
            let mut noms = std::collections::BTreeSet::new();
            for x in &e.extraits {
                if x.nom.trim().is_empty()
                    || x.nom.len() > 256
                    || !noms.insert(x.nom.trim().to_lowercase())
                {
                    return Err(Refus::Format);
                }
                x.plan.coupes(p.source.zone())?;
            }
        }
        Ok(())
    }
    pub fn memoriser(&mut self, ancien: Etat) {
        // Une approbation ne porte que sur la vue effectivement relue.
        if self.etat.actif == ancien.actif
            && self.etat.extrait().issu_modele
            && self.etat.extrait().plan != ancien.extrait().plan
        {
            self.etat.courant().revoir = true;
        }
        if self.etat != ancien {
            if self.avant.len() >= 50 {
                self.avant.remove(0);
            }
            self.avant.push(ancien);
            self.apres.clear();
        }
    }
    pub fn peut_annuler(&self) -> bool {
        !self.avant.is_empty()
    }
    pub fn peut_retablir(&self) -> bool {
        !self.apres.is_empty()
    }
    pub fn annuler(&mut self) {
        if let Some(e) = self.avant.pop() {
            self.apres.push(std::mem::replace(&mut self.etat, e))
        }
    }
    pub fn retablir(&mut self) {
        if let Some(e) = self.apres.pop() {
            self.avant.push(std::mem::replace(&mut self.etat, e))
        }
    }
}
