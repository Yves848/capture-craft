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
        // Une cible que l'application a gardée d'elle-même n'est pas une retouche.
        let cadres: Vec<_> = i.objets.iter().map(|o| o.cadre).collect();
        let visees = illustration::viser(d, &cadres).formes;
        Self {
            formes: i.objets.len(),
            exceptions: (i.objets.iter().zip(visees))
                .filter(|(o, visee)| match o.role {
                    Role::Manuel => true,
                    Role::Entete => o.conserve != i.style.garder_entetes && !visee,
                    _ => o.conserve && !visee,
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

/// L'atelier d'une étape, et ce que la série y avait trouvé.
struct Travail {
    atelier: Atelier,
    releve: Releve,
}

#[derive(Default)]
pub(super) struct Lot {
    rang: usize,
    actif: Option<Travail>,
    /// Une étape déjà traitée, que l'auteur a voulu revoir.
    rouverte: bool,
    terminees: BTreeMap<String, Prise>,
    /// Les étapes quittées en cours de route, avec leur historique. En ouvrir une autre, ou
    /// exclure celle-ci, n'efface rien.
    quittees: BTreeMap<String, Travail>,
    exclues: Vec<String>,
    echecs: Vec<String>,
    communes: BTreeMap<String, Illustration>,
    recette: Option<Style>,
    pause: bool,
    /// L'auteur a demandé d'abandonner : la question est posée.
    abandon: bool,
    erreur: Option<String>,
}

impl Lot {
    fn suivant(&mut self) {
        self.rang += 1;
        self.actif = None;
        self.rouverte = false;
        self.erreur = None;
    }
    /// L'étape attend-elle encore l'auteur ?
    fn a_traiter(&self, id: &str) -> bool {
        !self.exclues.iter().chain(&self.echecs).any(|e| e == id)
            && (self.quittees.contains_key(id) || !self.terminees.contains_key(id))
    }
    fn quitter_l_etape(&mut self, etapes: &[Etape]) {
        if let (Some(t), Some(e)) = (self.actif.take(), etapes.get(self.rang))
            && (t.atelier.commence() || !self.terminees.contains_key(&e.id))
        {
            self.quittees.insert(e.id.clone(), t);
        }
    }
    fn rouvrir(&mut self, etapes: &[Etape], rang: usize) {
        self.quitter_l_etape(etapes);
        let id = &etapes[rang].id;
        self.rang = rang;
        self.rouverte = true;
        self.erreur = None;
        self.pause = false;
        self.echecs.retain(|e| e != id);
        self.exclues.retain(|e| e != id);
    }
    /// Ouvre l'étape là où l'auteur l'a laissée : en cours, traitée, ou telle que le guide l'a.
    fn ouvrir(&mut self, c: &Partage, etapes: &[Etape]) -> Result<Travail, String> {
        let e = &etapes[self.rang];
        if let Some(t) = self.quittees.remove(&e.id) {
            return Ok(t);
        }
        let prise = match self.terminees.get(&e.id) {
            Some(p) => p.clone(),
            None => e.prise_nommee(self.rang)?,
        };
        let mut a = Atelier::nouveau(prise, c);
        if let Some(style) = &self.recette
            && a.courant.objets.is_empty()
        {
            a.courant.style = style.clone();
        }
        a.commune = self.commune(etapes, &a.prise.document.origine.sha256);
        Ok(Travail {
            releve: Releve::de(&a.prise.document, &a.courant, self.recette.as_ref()),
            atelier: a,
        })
    }
    /// Abandonner perdrait des formes.
    pub(super) fn commencee(&self) -> bool {
        !self.terminees.is_empty()
            || !self.quittees.is_empty()
            || self.actif.as_ref().is_some_and(|t| t.atelier.commence())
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
        let Some(t) = &self.actif else { return };
        // Une étape déjà illustrée ne change jamais les réglages de la série.
        if t.releve.formes == 0 || self.recette.is_none() {
            self.recette = Some(t.atelier.courant.style.clone());
        }
        let mut p = t.atelier.prise.clone();
        p.document.illustration = i;
        self.terminees.insert(id.to_owned(), p);
        self.suivant();
    }
    fn bilan(&mut self, ui: &mut egui::Ui, etapes: &[Etape]) {
        let t = &tr().illustration;
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (i, e) in etapes.iter().enumerate() {
                let (statut, action) = if i == self.rang && self.actif.is_some() {
                    (t.lot_en_cours, None)
                } else if self.exclues.contains(&e.id) {
                    (t.ecarte, Some(t.lot_rouvrir))
                } else if self.echecs.contains(&e.id) {
                    (t.echec_lot, Some(t.nouvel_essai))
                } else if self.quittees.contains_key(&e.id) {
                    (t.lot_en_cours, Some(t.lot_rouvrir))
                } else if self.terminees.contains_key(&e.id) {
                    (t.traite, Some(t.lot_rouvrir))
                } else {
                    continue;
                };
                ui.horizontal_wrapped(|ui| {
                    ui.label(format!("{} · {statut} · {}", i + 1, e.nom));
                    if action.is_some_and(|a| ui.button(a).clicked()) {
                        self.rouvrir(etapes, i);
                    }
                });
            }
        });
    }
    /// Rend vrai pour terminer la série, faux pour l'abandonner.
    fn panneau(&mut self, ui: &mut egui::Ui, c: &Partage, etapes: &[Etape]) -> Option<bool> {
        let t = &tr().illustration;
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
        if self.abandon
            && composants::question(
                ui,
                &mut self.abandon,
                &(t.lot_question)(self.terminees.len()),
                t.lot_oui,
                t.lot_non,
            )
        {
            return Some(false);
        }
        if self.pause || self.rang == etapes.len() {
            ui.label(t.lot_aide);
            if ui
                .add_enabled(!self.abandon, egui::Button::new(t.lot_abandonner))
                .clicked()
            {
                return self.abandonner();
            }
            if !self.pause
                && ui
                    .add_enabled(!self.terminees.is_empty(), egui::Button::new(t.serie))
                    .clicked()
            {
                return Some(true);
            }
            self.bilan(ui, etapes);
            return None;
        }
        let e = &etapes[self.rang];
        if !self.rouverte && self.actif.is_none() && !self.a_traiter(&e.id) {
            // Après une étape revue, la série reprend celle qu'on avait quittée pour elle.
            let suite = (self.rang..etapes.len()).chain(0..self.rang);
            self.rang = suite
                .into_iter()
                .find(|&i| self.a_traiter(&etapes[i].id))
                .unwrap_or(etapes.len());
            self.erreur = None;
            ui.ctx().request_repaint();
            return None;
        }
        if self.actif.is_none() && self.erreur.is_none() {
            match self.ouvrir(c, etapes) {
                Ok(t) => self.actif = Some(t),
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
            if ui
                .add_enabled(!self.abandon, egui::Button::new(t.lot_abandonner))
                .clicked()
            {
                return self.abandonner();
            }
            return None;
        }
        let Travail {
            atelier: a,
            releve: r,
        } = self.actif.as_mut()?;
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
                    a.restyler(serie);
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
            Some(Decision::Annuler) => return self.abandonner(),
            Some(Decision::Exclure) => {
                self.quitter_l_etape(etapes);
                self.terminees.remove(&e.id);
                self.exclues.push(e.id.clone());
                self.suivant();
            }
            Some(Decision::Appliquer(i)) => self.retenir(&e.id, i),
            None => {}
        }
        None
    }
    /// Rien de fait, rien à demander.
    fn abandonner(&mut self) -> Option<bool> {
        self.abandon = self.commencee();
        (!self.abandon).then_some(false)
    }
}
#[cfg(test)]
impl Lot {
    /// Une série dont l'étape `id` est traitée, et rien d'appliqué au guide.
    pub(super) fn traitee(id: &str, prise: Prise) -> Self {
        Self {
            terminees: BTreeMap::from([(id.to_owned(), prise)]),
            ..Default::default()
        }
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
    use crate::composants::banc::Fenetre;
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
            let releve = Releve::de(&a.prise.document, &a.courant, lot.recette.as_ref());
            if let Some(s) = style {
                a.courant.style = s;
            }
            let i = a.courant.clone();
            lot.actif = Some(Travail { atelier: a, releve });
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

    fn etape(id: &str, p: Option<Prise>) -> Etape {
        let mut e = Etape::nouvelle(
            versions::representation(Path::new("/absent"), id, true, None),
            format!("Étape {id}"),
        );
        e.id = id.into();
        e.variante = p;
        e
    }
    /// Une série dont la première étape est traitée et validée, puis suspendue.
    fn suspendue(c: &Partage) -> (Lot, Illustration) {
        let mut a = Atelier::nouveau(
            prise(vec![
                objet(1, z(10, 10, 40, 10), Role::Texte, false),
                objet(2, z(10, 30, 40, 10), Role::Bouton, true),
            ]),
            c,
        );
        let d = a.prise.document.clone();
        a.courant.valider(&d).unwrap();
        let i = a.courant.clone();
        let mut lot = Lot {
            actif: Some(Travail {
                atelier: a,
                releve: Releve::default(),
            }),
            ..Default::default()
        };
        lot.retenir("a", Some(i.clone()));
        lot.pause = true;
        (lot, i)
    }

    #[test]
    fn une_etape_traitee_se_rouvre_avec_ses_formes_et_son_accord() {
        let c = Partage::depuis(Err("vierge".into()));
        let etapes = [
            etape("a", Some(prise(vec![]))),
            etape("b", Some(prise(vec![]))),
        ];
        let (mut lot, i) = suspendue(&c);
        let mut f = Fenetre::nouvelle();
        let t = &tr().illustration;
        f.passe(vec![], |ui| lot.panneau(ui, &c, &etapes));
        assert!(!f.affiche(t.nouvel_essai), "rien n'a échoué");
        f.cliquer(t.lot_rouvrir, |ui| lot.panneau(ui, &c, &etapes));
        let ouverte = &lot.actif.as_ref().unwrap().atelier.courant;
        assert_eq!(ouverte.objets.len(), 2, "formes perdues");
        assert_eq!(*ouverte, i);
        // Tant qu'elle n'est pas remplacée, la version traitée reste celle de la série.
        assert_eq!(lot.terminees["a"].document.illustration, Some(i));
    }

    /// Revoir une étape traitée laisse intacte celle qu'on faisait, et la série y revient.
    #[test]
    fn rouvrir_une_etape_garde_celle_qu_on_faisait() {
        let c = Partage::depuis(Err("vierge".into()));
        let etapes = [
            etape("a", Some(prise(vec![]))),
            etape("b", Some(prise(vec![]))),
        ];
        let (mut lot, _) = suspendue(&c);
        lot.pause = false;
        let mut f = Fenetre::nouvelle();
        for _ in 0..3 {
            f.passe(vec![], |ui| lot.panneau(ui, &c, &etapes));
        }
        assert_eq!(lot.rang, 1);
        let b = &mut lot.actif.as_mut().unwrap().atelier;
        b.modifier(|i, _| {
            i.objets
                .push(objet(1, z(10, 10, 40, 10), Role::Manuel, false));
        });
        let fait = b.courant.clone();
        let t = &tr().illustration;
        f.cliquer(t.lot_pause, |ui| lot.panneau(ui, &c, &etapes));
        let en_cours = format!("2 · {} · Étape b", t.lot_en_cours);
        assert!(f.affiche(&en_cours), "l'étape en cours manque au bilan");
        f.cliquer(t.lot_rouvrir, |ui| lot.panneau(ui, &c, &etapes));
        assert_eq!(lot.rang, 0);
        f.cliquer(t.passer, |ui| lot.panneau(ui, &c, &etapes));
        for _ in 0..3 {
            f.passe(vec![], |ui| lot.panneau(ui, &c, &etapes));
        }
        assert_eq!(lot.rang, 1);
        assert_eq!(lot.actif.as_ref().unwrap().atelier.courant, fait);
        assert!(!lot.terminees.contains_key("b"));
    }

    #[test]
    fn abandonner_une_serie_commencee_se_confirme() {
        let c = Partage::depuis(Err("vierge".into()));
        let etapes = [
            etape("a", Some(prise(vec![]))),
            etape("b", Some(prise(vec![]))),
        ];
        let t = &tr().illustration;
        let mut f = Fenetre::nouvelle();
        let mut fin = None;
        let mut lot = Lot::default();
        f.cliquer(t.lot_abandonner, |ui| {
            fin = fin.or(lot.panneau(ui, &c, &etapes));
        });
        assert_eq!(fin, Some(false), "rien n'était fait");

        let (mut lot, _) = suspendue(&c);
        let mut fin = None;
        for bouton in [t.lot_abandonner, t.lot_abandonner, t.lot_non] {
            f.cliquer(bouton, |ui| fin = fin.or(lot.panneau(ui, &c, &etapes)));
            assert_eq!(fin, None, "{bouton}");
        }
        assert_eq!(lot.terminees.len(), 1);
        f.cliquer(t.lot_abandonner, |ui| {
            fin = fin.or(lot.panneau(ui, &c, &etapes))
        });
        f.cliquer(t.lot_oui, |ui| fin = fin.or(lot.panneau(ui, &c, &etapes)));
        assert_eq!(fin, Some(false));
    }

    /// L'application garde d'elle-même la cible d'une flèche : ce n'est pas une retouche.
    #[test]
    fn une_cible_gardee_d_office_n_est_pas_une_retouche() {
        let mut p = prise(vec![objet(1, z(10, 30, 40, 10), Role::Bouton, true)]);
        let i = p.document.illustration.clone().unwrap();
        assert_eq!(Releve::de(&p.document, &i, None).exceptions, 1);
        p.document.annotations.push(
            serde_json::from_value(serde_json::json!({
                "type": "fleche", "de": [90.0, 90.0], "vers": [30.0, 35.0],
                "trace": { "couleur": "#e5484d", "epaisseur": 4.0 }
            }))
            .unwrap(),
        );
        assert_eq!(Releve::de(&p.document, &i, None).exceptions, 0);
    }

    /// Le chemin d'un fichier et le message du système ne disent pas quelle étape manque.
    #[test]
    fn une_source_absente_nomme_son_etape() {
        let c = Partage::depuis(Err("vierge".into()));
        let etapes = [etape("a", None)];
        let mut lot = Lot::default();
        let mut f = Fenetre::nouvelle();
        f.passe(vec![], |ui| lot.panneau(ui, &c, &etapes));
        let dit = lot.erreur.unwrap();
        assert!(
            dit.contains("Étape a") && !dit.contains("os error"),
            "{dit}"
        );
    }
}
