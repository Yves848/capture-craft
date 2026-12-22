//! L'identité des propriétés suit le rang de l'annotation, jamais son contenu.
//! Deux flèches identiques peuvent avoir des noms et des groupes distincts.
use super::*;
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Plan {
    Premier,
    Monter,
    Descendre,
    Dernier,
}

pub(super) fn retirer(d: &mut Document, indices: &[usize]) {
    let mut i = 0;
    let mut props = std::mem::take(&mut d.objets);
    let mut rang = 0;
    d.annotations.retain(|_| {
        let garder = indices.binary_search(&i).is_err();
        if garder {
            if let Some(o) = props.remove(&i) {
                d.objets.insert(rang, o);
            }
            rang += 1;
        }
        i += 1;
        garder
    });
    d.nettoyer_objets();
}

pub(super) fn ajouter(d: &mut Document, a: Annotation) {
    if matches!(a, Annotation::Projecteur { .. }) {
        d.objets = std::mem::take(&mut d.objets)
            .into_iter()
            .map(|(i, o)| (i + 1, o))
            .collect();
        d.annotations.insert(0, a);
    } else {
        d.annotations.push(a);
    }
}

/// Comparer aux réglages de l'outil évite de déduire une taille du seul zoom.
pub fn meme_taille(a: &Annotation, r: &Reglages) -> bool {
    match a {
        Annotation::Texte { taille, .. } => *taille == r.taille_de_texte(),
        Annotation::Etape { taille, .. } => *taille == r.taille_d_etape(),
        Annotation::Projecteur { voile, .. } => *voile == r.voile(),
        Annotation::Loupe { grossissement, .. } => *grossissement == r.grossissement(),
        Annotation::Surligneur { trace, .. } => {
            trace.epaisseur == r.trait_de_surligneur().epaisseur
        }
        Annotation::Rectangle {
            trace: Some(trace), ..
        }
        | Annotation::Ellipse {
            trace: Some(trace), ..
        }
        | Annotation::Ligne { trace, .. }
        | Annotation::Fleche { trace, .. }
        | Annotation::Crayon { trace, .. } => trace.epaisseur == r.trait_().epaisseur,
        _ => false,
    }
}

impl Edition {
    pub fn taille_du_texte_selectionne(&mut self, delta: f32) -> bool {
        if !self.peut_organiser() {
            return false;
        }
        let mut d = self.document.clone();
        for &i in &self.selection {
            if let Annotation::Texte { taille, .. } = d.annotations[i] {
                mise_en_page::retailler_le_texte(&mut d.annotations[i], taille + delta);
            }
        }
        if d.valider().is_err() {
            return false;
        }
        let avant = self.etat();
        self.document = d;
        self.consigner(avant)
    }

    pub fn choisir_objets(&mut self) {
        self.geste = None;
        self.selection = self
            .document
            .annotations
            .iter()
            .enumerate()
            .filter_map(|(i, a)| (self.disponible(i) && !a.est_un_masque()).then_some(i))
            .collect();
    }

    pub fn disponible(&self, i: usize) -> bool {
        i < self.document.annotations.len()
            && !self
                .document
                .objets
                .get(&i)
                .is_some_and(|o| o.cache || o.verrouille)
    }

    pub(super) fn membres(&self, i: usize) -> Vec<usize> {
        if i >= self.document.annotations.len() {
            return vec![];
        }
        match self.document.objets.get(&i).and_then(|o| o.groupe) {
            None => vec![i],
            Some(g) => self
                .document
                .objets
                .iter()
                .filter_map(|(&k, o)| (o.groupe == Some(g)).then_some(k))
                .collect(),
        }
    }

    pub(super) fn etendre_selection(&mut self) {
        let groupes: BTreeSet<_> = self
            .selection
            .iter()
            .filter_map(|i| self.document.objets.get(i)?.groupe)
            .collect();
        self.selection.extend(
            self.document
                .objets
                .iter()
                .filter_map(|(&i, o)| groupes.contains(&o.groupe?).then_some(i)),
        );
        self.selection.sort_unstable();
        self.selection.dedup();
        self.selection.retain(|i| {
            !self
                .document
                .objets
                .get(i)
                .is_some_and(|o| o.cache || o.verrouille)
        });
    }

    pub fn peut_organiser(&self) -> bool {
        self.geste.is_none()
            && self.texte.is_none()
            && !self.selection.is_empty()
            && self
                .selection
                .iter()
                .all(|&i| self.disponible(i) && !self.document.annotations[i].est_un_masque())
    }

    pub fn modifier_objet(&mut self, i: usize, modif: Propriete) -> bool {
        if self.texte.is_some()
            || self.geste.is_some()
            || self
                .document
                .annotations
                .get(i)
                .is_none_or(Annotation::est_un_masque)
        {
            return false;
        }
        let avant = self.etat();
        let indices = match &modif {
            Propriete::Nom(nom) => {
                if !self.disponible(i)
                    || nom.chars().any(char::is_control)
                    || nom.chars().count() > 96
                {
                    return false;
                }
                vec![i]
            }
            Propriete::Cache(_) if self.document.objets.get(&i).is_some_and(|o| o.verrouille) => {
                return false;
            }
            _ => self.membres(i),
        };
        for j in indices {
            let o = self.document.objets.entry(j).or_default();
            match &modif {
                Propriete::Nom(n) => o.nom = n.trim().into(),
                Propriete::Verrouille(v) => o.verrouille = *v,
                Propriete::Cache(v) => o.cache = *v,
            }
        }
        self.document.nettoyer_objets();
        self.etendre_selection();
        self.consigner(avant)
    }

    pub fn grouper(&mut self, oui: bool) -> bool {
        if !self.peut_organiser() || self.selection.len() < 2 {
            return false;
        }
        let avant = self.etat();
        let groupe = oui.then(|| {
            let ids: BTreeSet<_> = self
                .document
                .objets
                .values()
                .filter_map(|o| o.groupe)
                .collect();
            (1..).find(|n| !ids.contains(n)).unwrap()
        });
        if oui
            && let Some(g) = self
                .document
                .objets
                .get(&self.selection[0])
                .and_then(|o| o.groupe)
            && self
                .selection
                .iter()
                .all(|i| self.document.objets.get(i).and_then(|o| o.groupe) == Some(g))
        {
            return false;
        }
        for &i in &self.selection {
            self.document.objets.entry(i).or_default().groupe = groupe;
        }
        self.document.nettoyer_objets();
        self.consigner(avant)
    }

    pub fn peut_ordonner(&self, plan: Plan) -> bool {
        if !self.peut_organiser() {
            return false;
        }
        let monter = matches!(plan, Plan::Monter | Plan::Premier);
        self.document.annotations.iter().enumerate().any(|(i, a)| {
            let traversable = if monter {
                i > self.selection[0]
            } else {
                i < *self.selection.last().unwrap()
            };
            traversable
                && !a.est_un_masque()
                && self.disponible(i)
                && self.selection.binary_search(&i).is_err()
        })
    }

    pub fn ordonner(&mut self, plan: Plan) -> bool {
        if !self.peut_organiser() {
            return false;
        }
        // Les masques et les objets verrouillés conservent leur rang absolu.
        let places: Vec<_> = self
            .document
            .annotations
            .iter()
            .enumerate()
            .filter_map(|(i, a)| (!a.est_un_masque() && self.disponible(i)).then_some(i))
            .collect();
        let mut ordre = places.clone();
        let choix = |i: &usize| self.selection.binary_search(i).is_ok();
        match plan {
            Plan::Premier => ordre.sort_by_key(choix),
            Plan::Dernier => ordre.sort_by_key(|i| !choix(i)),
            Plan::Monter => {
                for j in (1..ordre.len()).rev() {
                    if choix(&ordre[j - 1]) && !choix(&ordre[j]) {
                        ordre.swap(j, j - 1);
                    }
                }
            }
            Plan::Descendre => {
                for j in 1..ordre.len() {
                    if choix(&ordre[j]) && !choix(&ordre[j - 1]) {
                        ordre.swap(j, j - 1);
                    }
                }
            }
        }
        if places == ordre {
            return false;
        }
        let avant = self.etat();
        let mut nouveaux = vec![];
        for (vers, de) in places.into_iter().zip(ordre) {
            if choix(&de) {
                nouveaux.push(vers);
            }
            self.document.annotations[vers] = avant.annotations[de].clone();
            if let Some(o) = avant.objets.get(&de) {
                self.document.objets.insert(vers, o.clone());
            } else {
                self.document.objets.remove(&vers);
            }
        }
        self.selection = nouveaux;
        self.consigner(avant)
    }

    pub fn corriger_texte(&mut self, i: usize, s: &str) -> bool {
        if !self.disponible(i)
            || self.geste.is_some()
            || self.texte.is_some()
            || s.trim().is_empty()
        {
            return false;
        }
        let mut essai = self.document.clone();
        let Some(Annotation::Texte { texte, .. }) = essai.annotations.get_mut(i) else {
            return false;
        };
        *texte = s.to_owned();
        if essai.valider().is_err() {
            return false;
        }
        let avant = self.etat();
        self.document = essai;
        self.consigner(avant)
    }
}

pub enum Propriete {
    Nom(String),
    Cache(bool),
    Verrouille(bool),
}
