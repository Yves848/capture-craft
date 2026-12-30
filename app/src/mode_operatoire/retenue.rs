//! Ce qu'une fermeture perdrait sans un mot : les prises d'une procédure que rien n'a encore
//! écrites, la nouvelle prise d'une étape, reçue et pas encore acceptée (critère 108.3), et tout ce
//! que l'auteur a changé dans le guide depuis la dernière version gardée.
//!
//! Fermer la fenêtre, ou « Quitter », les retient, et la question dit comment les garder.
//! Redemander pendant qu'elle est à l'écran et que rien n'a changé les abandonne ; « Continuer » la
//! referme, et la demande suivante la repose. Un bouton qui les abandonne pose la même. Une version
//! qui s'écrit, elle, finit toujours : la fermeture attend, et reprend si l'écriture a réussi.
use super::*;
use ccraft_coeur::guide::{fusion::Fusion, langues::TitreTraduit, parcours::Parcours};
use std::collections::{BTreeMap, BTreeSet};

/// Ce qu'on a demandé, et qui perdrait un travail.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Abandon {
    /// Fermer le guide.
    Guide,
    /// Arrêter la série.
    Serie,
    /// Actualiser une autre étape.
    Etape(usize),
}

#[derive(Default)]
pub(super) struct Retenue {
    /// Le guide tel qu'il s'est ouvert, ou tel que la dernière version le garde.
    garde: Releve,
    /// Ce qui se perdait quand la fermeture a été retenue.
    dite: Option<Perte>,
    /// C'est la fenêtre qu'on fermait.
    fenetre: bool,
    /// La version qui retenait la fermeture est écrite : la fermeture reprend.
    reprend: bool,
}

/// Ce qu'une version garderait du guide.
#[derive(Clone, Default, PartialEq)]
struct Releve {
    titre: String,
    titres: BTreeMap<String, TitreTraduit>,
    etapes: Vec<EtapeRelevee>,
    fusion: Option<Fusion>,
    /// Les étapes validées et les masques vérifiés.
    decisions: BTreeSet<String>,
}
#[derive(Clone, PartialEq)]
struct EtapeRelevee {
    id: String,
    legende: String,
    parcours: Parcours,
    image: PathBuf,
    variante: Option<ccraft_coeur::Document>,
}
impl EtapeRelevee {
    fn de(e: &Etape) -> Self {
        let mut parcours = e.parcours.clone();
        // Ouvrir la rédaction donne une place vide au nom de chaque choix : ce n'est pas un texte.
        for t in parcours.traductions.values_mut() {
            let ecrits = t.choix.iter().rposition(|c| !c.is_empty());
            t.choix.truncate(ecrits.map_or(0, |i| i + 1));
        }
        Self {
            id: e.id.clone(),
            legende: e.legende.clone(),
            parcours,
            image: e.fiche.visible.clone(),
            variante: e.variante.as_ref().map(|p| p.document.clone()),
        }
    }
}

#[derive(Default, PartialEq)]
struct Perte {
    /// Le guide, s'il n'est plus celui de la dernière version.
    guide: Option<Releve>,
    prise: bool,
    illustrations: bool,
    correction: bool,
}
impl Perte {
    fn rien(&self) -> bool {
        *self == Self::default()
    }
    /// Ce qui se perd, et le bouton qui le garde.
    fn dite(&self, prive: bool) -> String {
        let t = &tr().mode_operatoire;
        if prive {
            return t.a_perdre_prive.into();
        }
        [
            (self.prise, tr().actualisation.a_la_fermeture),
            (self.illustrations, t.a_perdre_illustrations),
            (self.correction, t.a_perdre_correction),
            (self.guide.is_some(), t.a_perdre_guide),
        ]
        .into_iter()
        .filter_map(|(perdu, dit)| perdu.then_some(dit))
        .collect::<Vec<_>>()
        .join(" ")
    }
}

impl Dialogue {
    fn releve(&self) -> Releve {
        let infos = self
            .etapes
            .iter()
            .filter_map(|e| Some(&e.suivi.as_ref()?.info));
        Releve {
            titre: self.titre.trim().to_owned(),
            titres: self.titres.clone(),
            etapes: self.etapes.iter().map(EtapeRelevee::de).collect(),
            fusion: self.atelier.fusion.clone(),
            decisions: infos
                .flat_map(|i| [&i.approbation, &i.masque_verifie])
                .flatten()
                .cloned()
                .collect(),
        }
    }

    /// Le guide vient de s'ouvrir, ou d'être écrit : rien n'est à perdre, ni à fermer.
    pub(super) fn noter_ce_qui_est_garde(&mut self) {
        self.retenue = Retenue {
            garde: self.releve(),
            ..Default::default()
        };
    }

    fn a_perdre(&self) -> Perte {
        let a = &self.atelier;
        let (r, garde) = (self.releve(), &self.retenue.garde);
        let change = r.titre != garde.titre
            || r.titres != garde.titres
            || r.etapes != garde.etapes
            || r.fusion != garde.fusion
            // Rouvrir une étape ne se perd pas, la valider, si.
            || !r.decisions.is_subset(&garde.decisions);
        let guide = change.then_some(r);
        if a.prive {
            // Le reste s'efface de lui-même en mode Confidentiel.
            return Perte {
                guide,
                ..Default::default()
            };
        }
        Perte {
            guide,
            prise: a.serie.prise_recue(),
            illustrations: a.illustrations.as_ref().is_some_and(|l| l.commencee()),
            correction: a.correction.as_ref().is_some_and(|c| c.modifiee()),
        }
    }

    /// La fenêtre va se fermer. Vrai si elle perdrait un travail : le dialogue dit lequel, et la
    /// question se pose. Vrai aussi tant qu'une version ou un export s'écrit.
    pub fn retenir(&mut self) -> bool {
        if self.en_cours() {
            self.retenue.fenetre = true;
            return true;
        }
        if self.atelier.procedure.as_mut().is_some_and(|s| s.retenir()) {
            return true;
        }
        let perte = self.a_perdre();
        // La question encore à l'écran : cette redemande y répond. « Continuer » l'a refermée.
        let posee = self.atelier.abandon == Some(Abandon::Guide);
        if perte.rien() || posee && self.retenue.dite.as_ref() == Some(&perte) {
            return false;
        }
        self.atelier.procedure = None;
        self.atelier.serie.prevenir();
        self.atelier.abandon = Some(Abandon::Guide);
        self.retenue.dite = Some(perte);
        self.retenue.fenetre = true;
        true
    }

    /// On a renoncé à ce guide alors que la fenêtre se fermait : elle se ferme.
    pub fn ferme_la_fenetre(&self) -> bool {
        self.retenue.fenetre
    }

    /// La fenêtre qu'on fermait attend une réponse, ou la fin d'une écriture.
    pub fn retient_la_fermeture(&self) -> bool {
        let procedure = self.atelier.procedure.as_ref();
        self.retenue.fenetre || procedure.is_some_and(|s| s.ferme_la_fenetre())
    }

    /// Vrai, une fois, quand ce qui retenait la fenêtre est écrit, ou abandonné.
    pub fn reprend_la_fermeture(&mut self) -> bool {
        std::mem::take(&mut self.retenue.reprend)
    }
    pub(super) fn reprendre_la_fermeture(&mut self) {
        self.retenue.fenetre = false;
        self.retenue.reprend = true;
    }

    /// La fermeture demandée ne tient plus : on y a renoncé, ou l'écriture a échoué.
    pub(super) fn rester(&mut self) {
        if self.atelier.abandon == Some(Abandon::Guide) {
            self.atelier.abandon = None;
        }
        self.retenue.dite = None;
        self.retenue.fenetre = false;
    }

    /// Fait ce qu'on demande, ou pose d'abord la question si un travail s'y perdrait.
    pub(super) fn abandonner(&mut self, quoi: Abandon) -> Option<Issue> {
        let perdrait = match quoi {
            Abandon::Guide => !self.a_perdre().rien(),
            _ => self.atelier.serie.prise_recue(),
        };
        if perdrait {
            self.rester();
            self.atelier.abandon = Some(quoi);
            return None;
        }
        self.faire_l_abandon(quoi)
    }

    fn faire_l_abandon(&mut self, quoi: Abandon) -> Option<Issue> {
        self.atelier.abandon = None;
        self.atelier.serie.arreter();
        match quoi {
            Abandon::Guide => return Some(Issue::Annuler),
            Abandon::Serie => {}
            Abandon::Etape(rang) => self.actualiser(Some(rang)),
        }
        None
    }

    /// Le guide attend une réponse : rien d'autre n'y bouge, et ce qui s'ouvrait par-dessus
    /// s'efface le temps de la donner.
    pub(super) fn fermeture_en_question(&self) -> bool {
        self.atelier.abandon == Some(Abandon::Guide)
    }

    /// La question en suspens, au-dessus des boutons du dialogue.
    pub(super) fn question_d_abandon(&mut self, ui: &mut egui::Ui, c: &Partage) -> Option<Issue> {
        let quoi = self.atelier.abandon?;
        if quoi == Abandon::Guide {
            return self.question_du_guide(ui, c);
        }
        let t = &tr().actualisation;
        ui.add_space(10.0);
        composants::echec(ui, t.abandonner_la_prise);
        ui.horizontal_wrapped(|ui| {
            if ui.button(t.reprendre).clicked() {
                self.atelier.abandon = None;
                self.atelier.serie.reprendre();
            }
            if ui.button(t.abandonner).clicked() {
                ui.ctx().request_repaint();
                return self.faire_l_abandon(quoi);
            }
            None
        })
        .inner
    }

    fn question_du_guide(&mut self, ui: &mut egui::Ui, c: &Partage) -> Option<Issue> {
        let perte = self.a_perdre();
        if perte.rien() {
            self.rester();
            return None;
        }
        let mut posee = true;
        ui.add_space(10.0);
        let dit = perte.dite(self.atelier.prive);
        let t = &tr().mode_operatoire;
        let non = tr().direct.rester;
        if composants::question(ui, &mut posee, &dit, t.fermer_sans_enregistrer, non) {
            return self.faire_l_abandon(Abandon::Guide);
        }
        // Une version ne garde que le guide : le reste a son propre bouton, dans sa fenêtre.
        let le_guide_seul = !self.atelier.prive
            && !self.etapes.is_empty()
            && !(perte.prise || perte.illustrations || perte.correction);
        if posee && le_guide_seul && ui.button(t.sauver).clicked() {
            self.atelier.abandon = None;
            self.sauvegarder(ui.ctx(), c, false);
        }
        if !posee {
            self.rester();
            ui.ctx().request_repaint();
        }
        None
    }
}

#[cfg(test)]
impl Dialogue {
    /// Une procédure en cours, avec une prise.
    pub(crate) fn avec_une_procedure() -> Self {
        let mut d = Self::new(vec![]);
        d.atelier.procedure = Some(super::procedure::Session::avec_une_prise());
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actualisation::Prise;
    use ccraft_coeur::ImageRvba;

    /// Un guide de deux étapes, la série suspendue sur la première, sa nouvelle prise reçue.
    fn serie_suspendue(prise: bool) -> Dialogue {
        let image = ImageRvba::new(40, 30, [200; 40 * 30 * 4].to_vec()).unwrap();
        let etape = |id: &str| {
            let fiche = versions::representation(Path::new(""), id, true, None);
            let mut e = Etape::nouvelle(fiche, id.into());
            e.variante = Some(Prise::image(&image).unwrap());
            e
        };
        let mut d = Dialogue::new(vec![etape("a"), etape("b")]);
        d.actualiser(None);
        let c = Partage::depuis(Err("vierge".into()));
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let mut sortie = ctx.run_ui(Default::default(), |ui| {
            d.suivre_actualisation(ui.ctx(), &c);
        });
        sortie.textures_delta.clear();
        if prise {
            let a = d.actualisation().unwrap();
            a.recevoir(Prise::image(&image), &c, &ctx);
        }
        d.atelier.serie.suspendre();
        d
    }

    #[test]
    fn fermer_retient_une_fois_les_prises_d_une_procedure() {
        assert!(!Dialogue::new(vec![]).retenir(), "rien à perdre");
        let mut d = Dialogue::avec_une_procedure();
        assert!(d.retenir());
        assert!(d.atelier.procedure.is_some());
        assert!(!d.retenir(), "la redemande abandonne");
    }

    #[test]
    fn fermer_retient_une_fois_la_prise_d_une_serie() {
        assert!(!serie_suspendue(false).retenir(), "aucune prise reçue");
        let mut d = serie_suspendue(true);
        assert!(d.retenir());
        assert!(d.fermeture_en_question(), "la fenêtre dit pourquoi");
        assert!(!d.retenir());
        // Le dire n'empêche pas de l'accepter, seule façon de la garder.
        d.atelier.serie.reprendre();
        assert!(d.actualisation().unwrap().acceptable());
    }

    /// « Annuler » fermait le guide, et la prise avec lui ; « Arrêter la série » et « Actualiser »
    /// une autre étape la perdaient aussi.
    #[test]
    fn abandonner_la_prise_d_une_serie_suspendue_se_confirme() {
        for quoi in [Abandon::Guide, Abandon::Serie, Abandon::Etape(1)] {
            let mut d = serie_suspendue(true);
            assert_eq!(d.abandonner(quoi), None, "{quoi:?}");
            assert_eq!(d.atelier.abandon, Some(quoi));
            assert!(d.atelier.serie.prise_recue(), "{quoi:?}");
            let issue = d.faire_l_abandon(quoi);
            assert_eq!(issue.is_some(), quoi == Abandon::Guide);
            assert!(!d.atelier.serie.prise_recue());
        }
        // Rien à perdre : pas de question.
        let mut d = serie_suspendue(false);
        assert_eq!(d.abandonner(Abandon::Guide), Some(Issue::Annuler));
    }

    /// Une seconde prise de la même étape n'était plus retenue : la première avait déjà posé la
    /// question.
    #[test]
    fn apres_continuer_la_prise_d_une_serie_retient_encore() {
        let mut d = serie_suspendue(true);
        assert!(d.retenir());
        let (c, inventaire) = (Partage::depuis(Err("vierge".into())), Inventaire::default());
        let mut f = crate::composants::banc::Fenetre::nouvelle();
        let mut apercus = Apercus::entiers(&f.contexte());
        let mut passe = |ui: &mut egui::Ui| {
            d.afficher(ui.ctx(), &mut apercus, &inventaire, &c);
        };
        for _ in 0..10 {
            f.passe(vec![], &mut passe);
        }
        assert!(f.affiche(tr().actualisation.a_la_fermeture));
        f.cliquer(tr().direct.rester, &mut passe);
        assert!(!f.affiche(tr().actualisation.a_la_fermeture));
        assert!(d.atelier.serie.prise_recue());
        assert!(d.retenir(), "la prise part sans un mot");
    }

    use super::super::numeros::tests::{Banc, etape};

    fn deux_etapes(nom: &str) -> Banc {
        Banc::nouveau(nom, vec![etape(1, &[1]), etape(2, &[2])])
    }

    /// Fermer ne regardait que la procédure et la série : tout le reste du guide partait sans un
    /// mot.
    #[test]
    fn fermer_retient_ce_qu_aucune_version_ne_porte() {
        type Travail = (&'static str, fn(&mut Dialogue));
        let travaux: [Travail; 12] = [
            ("titre", |d| d.titre = "Autre notice".into()),
            ("titre traduit", |d| {
                let t = Default::default();
                d.titres.insert("de".into(), t);
            }),
            ("légende", |d| d.etapes[0].legende.push_str(" encore")),
            ("ordre", |d| d.monter(1)),
            ("retrait", |d| d.retirer(0)),
            ("parcours", |d| {
                d.etapes[0].parcours.resultat = "C’est prêt.".into()
            }),
            ("traduction", |d| {
                let t = super::super::langues::tests::traduite("Öffne");
                d.etapes[0].parcours.traductions.insert("de".into(), t);
            }),
            ("étapes dont l'écriture a échoué", |d| {
                d.etapes.push(etape(3, &[3]))
            }),
            ("étape validée", |d| {
                assert!(d.etapes[0].suivi.as_mut().unwrap().info.valider())
            }),
            ("illustrations de la série", |d| {
                let prise = etape(1, &[1]).variante.unwrap();
                let lot = super::super::illustrations::Lot::traitee(&d.etapes[0].id, prise);
                d.atelier.illustrations = Some(lot);
            }),
            ("correction", |d| {
                d.corriger(0);
                d.atelier.correction.as_mut().unwrap().encadrer();
            }),
            ("README rapproché", |d| {
                d.atelier.fusion = Some(ccraft_coeur::guide::fusion::Fusion {
                    fichier: "README.md".into(),
                    empreinte: String::new(),
                    proposition: String::new(),
                    blocs: vec![],
                })
            }),
        ];
        let mut perdus = vec![];
        for (nom, travailler) in travaux {
            let mut b = deux_etapes("retenu");
            travailler(&mut b.d);
            if !b.d.retenir() {
                perdus.push(nom);
            }
            assert!(!b.d.retenir(), "{nom} : la redemande abandonne");
        }
        assert!(perdus.is_empty(), "perdus sans un mot : {perdus:?}");
    }

    /// L'inverse : regarder ne retient jamais, même une rédaction ouverte sur une traduction qui
    /// n'a pas encore les noms de tous les choix.
    #[test]
    fn un_guide_ouvert_sans_rien_changer_ne_retient_jamais() {
        assert!(!Dialogue::new(vec![]).retenir());
        assert!(!Dialogue::new(vec![etape(1, &[1])]).retenir());
        let mut b = super::super::langues::tests::Banc::nouveau("regarde");
        let choix = ccraft_coeur::guide::parcours::Choix {
            libelle: "Oui".into(),
            ..Default::default()
        };
        b.dialogue.etapes[0].parcours.choix = vec![choix];
        b.garder(false);
        let (t, m) = (&tr().lecture_guide, &tr().mode_operatoire);
        let mut f = crate::composants::banc::Fenetre::nouvelle();
        let mut apercus = Apercus::entiers(&f.contexte());
        let (d, inventaire, c) = (&mut b.dialogue, &b.inventaire, &b.configuration);
        {
            let mut passe = |ui: &mut egui::Ui| {
                d.afficher(ui.ctx(), &mut apercus, inventaire, c);
            };
            let lot = tr().illustration.lot;
            // La fenêtre se cale en quelques passes : un clic trop tôt tombe à côté.
            for bouton in [
                m.apercu_guide,
                m.termine,
                t.titre,
                t.langues,
                "DE ○",
                m.termine,
                lot,
            ] {
                for _ in 0..10 {
                    f.passe(vec![], &mut passe);
                }
                f.cliquer(bouton, &mut passe);
                assert!(bouton != "DE ○" || f.affiche("Oui"), "le choix à traduire");
            }
        }
        assert!(d.atelier.illustrations.is_some());
        assert!(!d.retenir(), "regarder n'est pas modifier");
        d.atelier.illustrations = None;
        d.corriger(0);
        assert!(!d.retenir(), "une correction ouverte, rien de tracé");
    }

    /// L'écriture d'une version se coupait avec la fenêtre, et son erreur avec elle.
    #[test]
    fn fermer_attend_la_fin_de_l_enregistrement_puis_reprend() {
        let mut b = deux_etapes("attente");
        b.d.etapes[0].legende = "Ouvre Format.".into();
        for reussi in [false, true] {
            let (tx, rx) = mpsc::channel();
            b.d.atelier.enregistrement = Some(rx);
            assert!(b.d.retenir(), "l'écriture serait coupée");
            assert!(b.d.retenir(), "insister ne la coupe pas non plus");
            b.d.suivre_version(&b.inventaire, &b.c);
            assert!(!b.d.reprend_la_fermeture(), "elle n'est pas finie");
            let etapes = &b.d.etapes;
            tx.send(if reussi {
                versions::sauver(&b.c, "g".into(), None, "Notice".into(), etapes, None, false)
            } else {
                Err("disque plein".into())
            })
            .unwrap();
            b.d.suivre_version(&b.inventaire, &b.c);
            assert_eq!(b.d.reprend_la_fermeture(), reussi);
            assert!(!b.d.reprend_la_fermeture(), "une fois");
            if !reussi {
                assert_eq!(b.d.echec.as_deref(), Some("disque plein"));
            }
            assert_eq!(b.d.retenir(), !reussi, "la légende n'est écrite nulle part");
        }
    }

    /// La question dit que « Garder un brouillon » enregistre : le bouton est là, et la fermeture
    /// reprend une fois la version écrite. Un guide sans le bouton obligeait à continuer d'abord.
    #[test]
    fn garder_un_brouillon_depuis_la_question_reprend_la_fermeture() {
        let t = &tr().mode_operatoire;
        let mut b = deux_etapes("garder");
        b.d.etapes[0].legende = "Ouvre Format.".into();
        let mut f = crate::composants::banc::Fenetre::nouvelle();
        let mut apercus = Apercus::entiers(&f.contexte());
        let avant = versions::catalogue(&b.c).unwrap().len();
        assert!(b.d.retenir());
        let mut passe = |ui: &mut egui::Ui| {
            b.d.afficher(ui.ctx(), &mut apercus, &b.inventaire, &b.c);
        };
        for _ in 0..10 {
            f.passe(vec![], &mut passe);
        }
        assert!(f.affiche(t.a_perdre_guide));
        f.cliquer_le(1, t.sauver, &mut passe);
        let mut reprend = false;
        for _ in 0..200 {
            f.passe(vec![], |ui| {
                b.d.afficher(ui.ctx(), &mut apercus, &b.inventaire, &b.c);
            });
            reprend |= b.d.reprend_la_fermeture();
            if reprend {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(reprend, "la fermeture demandée ne reprend pas");
        assert_eq!(versions::catalogue(&b.c).unwrap().len(), avant + 1);
        assert!(!b.d.retenir(), "tout est écrit");
    }
}
