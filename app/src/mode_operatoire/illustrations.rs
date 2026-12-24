//! L'application d'une recette se prépare à part. Ni l'étape ouverte ni la
//! galerie ne sont modifiées si l'auteur interrompt le lot.
use super::*;
use crate::{
    actualisation::Prise,
    illustration::{Atelier, Issue as Decision},
};
use ccraft_coeur::{
    Document,
    illustration::{self, Illustration, Role, Style},
};
use std::collections::BTreeMap;

/// Ce qu'une étape a déjà avant que la série ne l'atteigne. L'auteur le lit avant d'appliquer :
/// ses choix passés ne se perdent pas, et les réglages laissés de côté ne passent pas pour
/// repris.
#[derive(Debug, Default, PartialEq, Eq)]
struct Releve {
    formes: usize,
    /// Tracées à la main, ou dont l'auteur a rendu le détail.
    exceptions: usize,
    /// Sous un masque ou à cheval sur le cadre : absentes d'une illustration autonome.
    incompatibles: usize,
    /// Les réglages de la série diffèrent de ceux de l'étape, qui garde les siens.
    reglages: bool,
}
impl Releve {
    fn de(d: &Document, i: &Illustration, serie: Option<&Style>) -> Self {
        let zone = d.zone_gardee();
        Self {
            formes: i.objets.len(),
            exceptions: (i.objets.iter())
                .filter(|o| match o.role {
                    Role::Manuel => true,
                    Role::Entete => o.conserve != i.style.garder_entetes,
                    _ => o.conserve,
                })
                .count(),
            incompatibles: (i.objets.iter())
                .filter(|o| {
                    !illustration::contient(zone, o.cadre)
                        || illustration::masques(d).any(|m| illustration::touche(m, o.cadre))
                })
                .count(),
            reglages: !i.objets.is_empty() && serie.is_some_and(|s| *s != i.style),
        }
    }
}

#[derive(Default)]
pub(super) struct Lot {
    rang: usize,
    actif: Option<Atelier>,
    /// L'étape ouverte, telle que la série l'a trouvée.
    releve: Releve,
    terminees: BTreeMap<String, Prise>,
    exclues: Vec<String>,
    echecs: Vec<String>,
    communes: BTreeMap<String, Illustration>,
    recette: Option<Style>,
    pause: bool,
    erreur: Option<String>,
}

impl Lot {
    fn suivant(&mut self) {
        self.rang += 1;
        self.actif = None;
        self.erreur = None;
    }
    /// L'illustration commune de la capture que montre l'étape : celle que l'auteur vient de
    /// copier, sinon ce que partagent les variantes, celles de cette série d'abord.
    fn commune(&self, etapes: &[Etape], source: &str) -> Option<Illustration> {
        if let Some(i) = self.communes.get(source) {
            return Some(i.clone());
        }
        let variantes: Vec<_> = etapes
            .iter()
            .filter(|e| e.source() == Some(source))
            .filter_map(|e| match self.terminees.get(&e.id) {
                Some(p) => p.document.illustration.clone(),
                None => e.illustration(),
            })
            .collect();
        illustration::commune(&variantes)
    }
    fn retenir(&mut self, id: &str, i: Option<Illustration>) {
        let Some(a) = &self.actif else { return };
        // Une étape déjà illustrée ne change jamais les réglages de la série.
        if self.releve.formes == 0 || self.recette.is_none() {
            self.recette = Some(a.courant.style.clone());
        }
        let mut p = a.prise.clone();
        p.document.illustration = i;
        self.terminees.insert(id.to_owned(), p);
        self.suivant();
    }
    fn panneau(&mut self, ui: &mut egui::Ui, c: &Partage, etapes: &[Etape]) -> Option<bool> {
        let t = &tr().illustration;
        let mut fin = None;
        ui.horizontal_wrapped(|ui| {
            ui.strong(format!(
                "{} / {}",
                (self.rang + 1).min(etapes.len()),
                etapes.len()
            ));
            for (titre, n) in [
                (t.traite, self.terminees.len()),
                (t.ecarte, self.exclues.len()),
                (t.echec_lot, self.echecs.len()),
            ] {
                ui.label(format!("{titre} · {n}"));
            }
            if self.rang < etapes.len()
                && ui
                    .button(if self.pause { t.lot_suite } else { t.lot_pause })
                    .clicked()
            {
                self.pause = !self.pause;
            }
        });
        if self.pause || self.rang == etapes.len() {
            ui.label(t.lot_aide);
            if ui.button(tr().commun.annuler).clicked() {
                return Some(false);
            }
            if !self.pause
                && ui
                    .add_enabled(!self.terminees.is_empty(), egui::Button::new(t.serie))
                    .clicked()
            {
                return Some(true);
            }
            egui::ScrollArea::vertical().show(ui, |ui| {
                for (i, e) in etapes.iter().enumerate() {
                    let statut = if self.terminees.contains_key(&e.id) {
                        t.traite
                    } else if self.exclues.contains(&e.id) {
                        t.ecarte
                    } else if self.echecs.contains(&e.id) {
                        t.echec_lot
                    } else {
                        continue;
                    };
                    ui.horizontal_wrapped(|ui| {
                        ui.label(format!("{} · {statut} · {}", i + 1, e.nom));
                        if ui.button(t.nouvel_essai).clicked() {
                            self.rang = i;
                            self.actif = None;
                            self.erreur = None;
                            self.pause = false;
                            self.terminees.remove(&e.id);
                            self.echecs.retain(|id| id != &e.id);
                            self.exclues.retain(|id| id != &e.id);
                        }
                    });
                }
            });
            return None;
        }
        let e = &etapes[self.rang];
        if self.terminees.contains_key(&e.id)
            || self.exclues.contains(&e.id)
            || self.echecs.contains(&e.id)
        {
            self.suivant();
            ui.ctx().request_repaint();
            return None;
        }
        if self.actif.is_none() && self.erreur.is_none() {
            match e.prise() {
                Ok(p) => {
                    let mut a = Atelier::nouveau(p, c);
                    if let Some(style) = &self.recette
                        && a.courant.objets.is_empty()
                    {
                        a.courant.style = style.clone();
                    }
                    self.releve = Releve::de(&a.prise.document, &a.courant, self.recette.as_ref());
                    a.commune = self.commune(etapes, &a.prise.document.origine.sha256);
                    self.actif = Some(a);
                }
                Err(raison) => self.erreur = Some(raison),
            }
        }
        if let Some(erreur) = &self.erreur {
            ui.colored_label(apparence::jetons().erreur, erreur);
            if ui.button(t.nouvel_essai).clicked() {
                self.erreur = None;
            }
            if ui.button(t.exclure).clicked() {
                self.echecs.push(e.id.clone());
                self.suivant();
            }
            if ui.button(tr().commun.annuler).clicked() {
                return Some(false);
            }
            return None;
        }
        let a = self.actif.as_mut()?;
        let r = &mut self.releve;
        if r.formes > 0 {
            ui.horizontal_wrapped(|ui| {
                for (n, titre) in [
                    (r.formes, t.lot_deja),
                    (r.exceptions, t.lot_exceptions),
                    (r.incompatibles, t.lot_incompatibles),
                ] {
                    if n > 0 {
                        ui.label(format!("{titre} · {n}"));
                    }
                }
            });
        }
        if r.reglages
            && let Some(serie) = &self.recette
        {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(apparence::jetons().erreur, t.lot_reglages);
                if ui.button(t.lot_appliquer).clicked() {
                    a.modifier(|i, _| i.restyler(serie));
                    r.reglages = false;
                }
                if ui.button(t.lot_garder).clicked() {
                    r.reglages = false;
                }
            });
        }
        let source = a.prise.document.origine.sha256.clone();
        ui.horizontal_wrapped(|ui| {
            if ui.button(t.copie).clicked() {
                self.communes.insert(source, a.partager());
            }
            if let Some(commune) = a.commune.clone()
                && ui.button(t.commun).clicked()
            {
                a.modifier(|i, _| *i = commune);
            }
            if ui.button(t.variante).clicked() {
                a.garder_les_cibles();
            }
        });
        match a.afficher(ui, c, true) {
            Some(Decision::Annuler) => fin = Some(false),
            Some(Decision::Exclure) => {
                self.exclues.push(e.id.clone());
                self.suivant();
            }
            Some(Decision::Appliquer(i)) => {
                self.retenir(&e.id, i);
            }
            None => {}
        }
        fin
    }
}
impl Dialogue {
    pub(super) fn illustrer(&mut self) {
        self.atelier.illustrations = Some(Lot::default());
    }
    pub(super) fn suivre_illustrations(&mut self, ctx: &egui::Context, c: &Partage) -> bool {
        let Some(mut lot) = self.atelier.illustrations.take() else {
            return false;
        };
        if self.atelier.prive {
            return false;
        }
        let issue = egui::Modal::new(Id::unique("simplifier-serie"))
            .show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 60.).max(380.));
                ui.set_height((ctx.content_rect().height() - 60.).max(210.));
                lot.panneau(ui, c, &self.etapes)
            })
            .inner;
        match issue {
            Some(true) => {
                for e in &mut self.etapes {
                    if let Some(p) = lot.terminees.remove(&e.id) {
                        e.variante = Some(p);
                        e.suivi = None;
                    }
                }
                self.sauvegarder(ctx, c, false);
            }
            Some(false) => {}
            None => self.atelier.illustrations = Some(lot),
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::{
        GenreMasque, ImageRvba, RectPx,
        illustration::{Forme, Objet},
    };

    fn z(x: u32, y: u32, largeur: u32, hauteur: u32) -> RectPx {
        RectPx {
            x,
            y,
            largeur,
            hauteur,
        }
    }
    fn prise(objets: Vec<Objet>) -> Prise {
        let image = ImageRvba::new(200, 100, [250; 200 * 100 * 4].to_vec()).unwrap();
        let mut p = Prise::image(&image).unwrap();
        p.document
            .annotations
            .push(ccraft_coeur::Annotation::Masque {
                zone: ccraft_coeur::ZoneMasque::Rectangle(z(150, 50, 40, 40)),
                motif: GenreMasque::Aplat {
                    couleur: ccraft_coeur::Couleur::opaque(0, 0, 0),
                },
            });
        p.document.illustration = (!objets.is_empty()).then(|| Illustration {
            objets,
            ..Default::default()
        });
        p
    }
    fn objet(id: u64, cadre: RectPx, role: Role, conserve: bool) -> Objet {
        Objet {
            role,
            conserve,
            ..Objet::nouveau(id, cadre, Forme::Barre, 2)
        }
    }
    fn serie() -> Style {
        Style {
            detail: 1,
            ..Default::default()
        }
    }

    #[test]
    fn une_etape_deja_illustree_dit_ce_qu_elle_garde_avant_l_application() {
        let p = prise(vec![
            objet(1, z(10, 10, 40, 10), Role::Texte, false),
            objet(2, z(10, 30, 40, 10), Role::Bouton, true),
            objet(3, z(10, 50, 40, 10), Role::Manuel, false),
            objet(4, z(140, 60, 40, 10), Role::Texte, false),
            // Le style garde les en-têtes : ce n'est pas une exception.
            objet(5, z(10, 70, 40, 10), Role::Entete, true),
        ]);
        let i = p.document.illustration.clone().unwrap();
        assert_eq!(
            Releve::de(&p.document, &i, Some(&serie())),
            Releve {
                formes: 5,
                exceptions: 2,
                incompatibles: 1,
                reglages: true,
            }
        );
        // Sans série en cours, ou avec les mêmes réglages, il n'y a rien à trancher.
        assert!(!Releve::de(&p.document, &i, None).reglages);
        assert!(!Releve::de(&p.document, &i, Some(&i.style)).reglages);
        // Une étape vierge prend les réglages de la série.
        let vierge = Illustration::default();
        assert_eq!(
            Releve::de(&p.document, &vierge, Some(&serie())),
            Releve::default()
        );
    }

    /// La deuxième étape garde ses anciens réglages : ils ne deviennent pas ceux de la suite.
    #[test]
    fn une_etape_deja_illustree_ne_change_pas_les_reglages_de_la_serie() {
        let c = Partage::depuis(Err("sans configuration".into()));
        let mut lot = Lot::default();
        for (id, prise, style) in [
            ("neuve", prise(vec![]), Some(serie())),
            (
                "ancienne",
                prise(vec![objet(1, z(10, 10, 40, 10), Role::Texte, false)]),
                None,
            ),
        ] {
            let mut a = Atelier::nouveau(prise, &c);
            lot.releve = Releve::de(&a.prise.document, &a.courant, lot.recette.as_ref());
            if let Some(s) = style {
                a.courant.style = s;
            }
            let i = a.courant.clone();
            lot.actif = Some(a);
            lot.retenir(id, Some(i));
        }
        assert_eq!(lot.recette, Some(serie()));
        assert_eq!(lot.terminees.len(), 2);
    }

    /// La série finie, rien ne garde en mémoire les formes copiées. En la rouvrant, l'auteur
    /// revoit ce que ses étapes partagent, dans quelque ordre qu'il les ait rangées.
    #[test]
    fn l_illustration_commune_se_retrouve_quand_la_serie_se_rouvre() {
        let formes = |gardee: u64| {
            (1..=3)
                .map(|i| objet(i, z(10, 14 * i as u32, 40, 10), Role::Texte, i == gardee))
                .collect::<Vec<_>>()
        };
        let etape = |id: &str, p: Prise| {
            let mut e = Etape::nouvelle(
                versions::representation(Path::new(""), id, true, None),
                id.into(),
            );
            e.id = id.into();
            e.variante = Some(p);
            e
        };
        let mut autre = prise(formes(2));
        autre.document.origine.sha256 = "autre".into();
        let source = prise(vec![]).document.origine.sha256;
        let mut etapes = vec![
            etape("a", prise(formes(1))),
            etape("b", autre),
            etape("c", prise(formes(3))),
            etape("d", prise(vec![])),
        ];
        let lot = Lot::default();
        let commune = lot.commune(&etapes, &source).unwrap();
        assert_eq!(commune.objets, formes(0));
        etapes.reverse();
        assert_eq!(lot.commune(&etapes, &source), Some(commune));
        // Une seule étape montre cette autre capture : rien n'y est commun.
        assert_eq!(lot.commune(&etapes, "autre"), None);

        // Une variante retenue dans la série compte tout de suite.
        let mut lot = Lot::default();
        lot.terminees
            .insert("d".into(), prise(formes(1)[..2].to_vec()));
        let commune = lot.commune(&etapes, &source).unwrap();
        assert_eq!(commune.objets, formes(0)[..2]);
    }
}
