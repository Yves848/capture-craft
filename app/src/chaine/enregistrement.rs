//! L'enregistrement d'une région, vu de la chaîne (issue #317, ADR 0086) : la sélection le
//! demande, un [`Poste`] le mène, et sa carte paraît quand il est rangé.
//!
//! La panne silencieuse gardée ici : **un enregistrement que rien n'arrête**. Le panneau, l'icône
//! et le raccourci de capture l'arrêtent tous trois ; il ne commence pas si aucun ne le peut.

use std::path::Path;

use ccraft_coeur::RectPx;
use eframe::egui::{self, ViewportCommand};

use super::{Chaine, Etat, fenetre_de_la_zone, provenance_de};
use crate::enregistrement::commandes::{Issue, Poste, Rangement};
use crate::enregistrement::source::{self, Cible};
use crate::enregistrement::{self, Fini, Format};
use crate::langue::tr;
use crate::pile::{Message, Vignette};
use crate::plateforme;
use crate::selection::verrou;

impl Chaine {
    /// La zone posée s'enregistre : la sélection s'en va, l'écran réel revient.
    pub(super) fn enregistrer(
        &mut self,
        ctx: &egui::Context,
        indice: usize,
        zone: RectPx,
        format: Format,
    ) {
        let Etat::Selection {
            preparation,
            depuis_l_accueil,
            suite,
            ..
        } = std::mem::replace(&mut self.etat, Etat::Repos)
        else {
            return;
        };
        let poste = self.activer_le_profil(suite.profil).and_then(|()| {
            if suite.confidentielle() || self.configuration.profils().confidentiel() {
                return Err(tr().selection.enregistrement_refuse.into());
            }
            let bibliotheque = self
                .bibliotheque
                .as_ref()
                .map_err(|e| (tr().accueil.capture_non_rangee)(e))?;
            let fige = preparation
                .ecrans
                .get(indice)
                .ok_or(tr().accueil.ecran_inconnu)?;
            let fenetre = fenetre_de_la_zone(&preparation, fige, zone, None);
            let cible = Cible {
                ecran: fige.ecran.clone(),
                zone,
                image: [fige.image.largeur(), fige.image.hauteur()],
            };
            let voisins = preparation
                .ecrans
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != indice)
                .map(|(_, f)| f.ecran.clone())
                .collect();
            let rangement = Rangement {
                bibliotheque: bibliotheque.dans_le_projet(self.configuration.projet().as_deref()),
                quand: preparation.quand,
                application: provenance_de(&preparation, fenetre).application,
            };
            let reglages = self.preferences_d_enregistrement.pour(format);
            let mut poste = Poste::nouveau(
                cible,
                voisins,
                reglages,
                rangement,
                suite.actions.copier,
                depuis_l_accueil,
            );
            if self.capteur.invente() {
                poste.source = source::factice;
            }
            let arretable = poste.a_un_panneau()
                || self.raccourcis.verdict.est_pret()
                || self.en_tache_de_fond();
            arretable
                .then_some(poste)
                .ok_or(tr().enregistrement.sans_arret.into())
        });
        match poste {
            Ok(poste) => {
                self.message = None;
                self.etat = Etat::Enregistrement(Box::new(poste));
                Chaine::montrer_la_racine(ctx, false);
                // L'application qu'on montre reprend la main : c'est elle qu'on enregistre.
                plateforme::rendre_la_main(self.appli_d_avant.take());
            }
            Err(e) => {
                self.signaler(e);
                self.montrer_l_accueil(ctx);
            }
        }
    }

    pub(super) fn suivre_l_enregistrement(&mut self, ctx: &egui::Context) {
        if let Etat::Enregistrement(poste) = &mut self.etat
            && let Some(issue) = poste.suivre(ctx)
        {
            self.finir_l_enregistrement(ctx, issue);
        }
    }

    pub(super) fn montrer_l_enregistrement(&mut self, ctx: &egui::Context) {
        if let Etat::Enregistrement(poste) = &mut self.etat
            && poste.montrer(ctx)
        {
            Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
        }
    }

    /// Arrête l'enregistrement en cours, et le garde : le raccourci de capture, ou l'icône. Rend
    /// faux s'il n'y en a pas.
    pub(super) fn arreter_l_enregistrement(&mut self, ctx: &egui::Context) -> bool {
        let Etat::Enregistrement(poste) = &mut self.etat else {
            return false;
        };
        poste.arreter();
        ctx.request_repaint();
        true
    }

    /// L'application se ferme : le fichier s'achève d'abord. Rend faux si rien n'a pu se garder
    /// — on le dit, et on ne quitte pas.
    pub(super) fn achever_l_enregistrement(&mut self, ctx: &egui::Context) -> bool {
        let Etat::Enregistrement(poste) = &mut self.etat else {
            return true;
        };
        let issue = poste.finir();
        let garde = !matches!(issue, Issue::Echec(_));
        self.finir_l_enregistrement(ctx, issue);
        garde
    }

    fn finir_l_enregistrement(&mut self, ctx: &egui::Context, issue: Issue) {
        let Etat::Enregistrement(poste) = std::mem::replace(&mut self.etat, Etat::Repos) else {
            return;
        };
        // Ce que l'accueil avait à dire pendant ce temps.
        let en_attente = self.message.take_if(|m| m.erreur);
        match issue {
            Issue::Fini(fini) => self.poser_l_enregistrement(ctx, &poste, *fini),
            Issue::Abandonne if poste.depuis_l_accueil => self.montrer_l_accueil(ctx),
            Issue::Abandonne => self.au_repos(ctx),
            Issue::Echec(e) => {
                self.signaler(e);
                self.montrer_l_accueil(ctx);
            }
        }
        if en_attente.is_some() && self.message.is_none() {
            self.message = en_attente;
            self.montrer_l_accueil(ctx);
        }
    }

    /// Un enregistrement rangé montre toujours sa carte : c'est elle qui dit son poids, et ce qui
    /// lui est arrivé.
    fn poser_l_enregistrement(&mut self, ctx: &egui::Context, poste: &Poste, fini: Fini) {
        self.relire_la_bibliotheque();
        let nom = fini.fichier.file_name().unwrap_or_default();
        let nom = nom.to_string_lossy().into_owned();
        let a_dire = fini.a_dire.clone();
        let (ecran, voisins) = poste.ecrans();
        match Vignette::d_un_enregistrement(ctx, fini, ecran, voisins) {
            Ok(vignette) => {
                let carte = self.pile.poser(vignette);
                if poste.copier {
                    verrou(&carte).copier(ctx, &self.configuration);
                }
                if let Some(texte) = a_dire {
                    verrou(&carte).signaler(texte);
                }
                self.disposer_la_pile(ctx);
                plateforme::au_premier_plan();
            }
            Err(_) => {
                let range = (tr().enregistrement.range)(&nom);
                self.message = Some(match a_dire {
                    Some(texte) => Message::signaler(texte),
                    None => Message::dire(range),
                });
                self.montrer_l_accueil(ctx);
            }
        }
    }

    /// Lit un enregistrement : un GIF dans la bibliothèque, où il s'anime sur les trois systèmes
    /// — Aperçu, sous macOS, n'en montre que les images une à une —, une vidéo dans le lecteur du
    /// système.
    pub(super) fn lire_l_enregistrement(&mut self, ctx: &egui::Context, fichier: &Path) {
        match enregistrement::format_de(fichier) {
            Some(Format::Mp4) => {
                if let Err(e) = plateforme::ouvrir_fichier(fichier) {
                    self.signaler((tr().enregistrement.ne_se_lit_pas)(&e));
                    self.montrer_l_accueil(ctx);
                }
            }
            _ => {
                self.ouvrir_la_bibliotheque(ctx);
                if let Some(rayons) = &self.rayons {
                    verrou(rayons).gestionnaire.lire_un_enregistrement(fichier);
                }
            }
        }
    }
}
