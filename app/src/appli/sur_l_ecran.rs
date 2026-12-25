//! L'annotation sur l'écran figé (issue #83, ADR 0060) : l'éditeur, sans sa fenêtre. La zone
//! qu'on vient de prendre reste où elle est, à sa taille ; le reste de l'écran est voilé
//! autour d'elle, et les contrôles flottent par-dessus.
//!
//! C'est le même [`Appli`], avec les mêmes outils et le même historique : son image d'origine
//! est l'écran entier, et la zone en est le rognage. Ce qui n'a de sens que pour un fichier
//! n'y est pas — ouvrir, exporter, le tiroir de la bibliothèque, les règles, le zoom —, ni
//! ce qui ouvrirait une fenêtre du système : elle passerait sous celle-ci.
//!
//! Deux pannes silencieuses sont gardées ici. **Le reste de l'écran écrit avec la zone** :
//! rien ne sort d'ici que par [`Appli::detacher`], qui ne rend que la zone. Et **une
//! annotation perdue parce que la sortie a échoué** : la session ne se ferme pas d'elle-même,
//! elle demande, et la chaîne ne la ferme qu'une fois la sortie faite.

use std::sync::Arc;

use ccraft_coeur::{Cadre, Detachee, Document, Emprise, ImageRvba, OrigineChargee, RectPx};
use eframe::egui::{
    self, Align, CornerRadius, Event, Frame, Id, Key, KeyboardShortcut, Margin, Modifiers, Order,
    Pos2, Rect, Stroke, Vec2,
};

use super::{
    Appli, COPIE, COPIER, Capture, VOILE_DU_ROGNAGE, autour_de, nombre_d_annotations, sur_l_origine,
};
use crate::apparence;
use crate::chrome::{self, Article, Element, Evenement, Genre, Groupe};
use crate::composants;
use crate::configuration::Partage;
use crate::dalles::Dalles;
use crate::fichiers;
use crate::flottant;
use crate::icones::Icone;
use crate::langue::tr;
use crate::masquage_assiste;
use crate::modele::Outil;
use crate::selection::{BAS_DE_LA_CONSIGNE, HAUT_DE_LA_BARRE};
use crate::tampons;

const FINIR: &str = "finir";
const BASCULER: &str = "deplacer-barre";

/// Ce qu'un message prend au bas de l'écran, sur deux lignes, son air compris.
const HAUTEUR_D_UN_MESSAGE: f32 = 72.0;

/// Ce qu'on demande en finissant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Issue {
    /// Copier, ranger et fermer.
    Copier,
    /// La copie du rendu vérifié a déjà réussi. Ne pas la remplacer.
    DejaCopiee,
    /// Ranger et fermer.
    Ranger,
    /// Ranger, et épingler l'image à sa place.
    Epingler,
    /// Fermer sans rien garder.
    Abandonner,
}

/// Le cadre que les réglages posent sur la capture. Une fenêtre prise se détoure : ce
/// détourage épouse ses coins, et ne vaut plus pour une zone qu'on a changée.
#[derive(Clone, Debug, Default)]
pub struct Encadrement {
    pub cadre: Option<Cadre>,
    /// Le cadre sans le détourage, s'il y en a un.
    pub sans_detourage: Option<Option<Cadre>>,
}

/// Ce qu'on annote, et où.
pub struct Depart {
    /// La fenêtre qui montre l'écran figé : celle de la sélection, qui reste.
    pub fenetre: egui::ViewportId,
    /// L'écran figé, entier.
    pub image: Arc<ImageRvba>,
    /// Sa texture, si la sélection l'a déjà montrée.
    pub fond: Option<egui::TextureHandle>,
    /// Le nom qu'aurait la capture : celui que donne la question d'enregistrer.
    pub nom: String,
    pub zone: RectPx,
}

/// Le dernier rendu de la capture.
pub(super) struct Montree<'a> {
    pub texture: Option<&'a Dalles>,
    pub encadree: bool,
    /// Ce que couvre la texture, cadre compris, et la zone gardée qu'elle montre.
    pub emprise: Emprise,
    pub gardee: RectPx,
}

/// Ce que l'éditeur sait de plus quand il est sur l'écran figé.
pub(super) struct Session {
    image: Arc<ImageRvba>,
    fond: Option<egui::TextureHandle>,
    /// Le document tel qu'au départ : y a-t-on ajouté quelque chose ?
    depart: Document,
    sans_detourage: Option<Option<Cadre>>,
    /// D'après le dernier rendu : les annotations entreront dans l'image.
    pub(super) aplaties: bool,
    issue: Option<Issue>,
    /// Un champ avait le clavier à la fin de la passe d'avant. egui le lui retire au début de
    /// celle où l'on tape Échap : sans cela, la touche qui quitte un champ fermerait tout.
    champ: bool,
    /// Espace est tenu : les contrôles s'effacent, l'on voit ce qu'ils couvrent, et un glisser
    /// déplace la zone.
    dessous: bool,
    inverse: bool,
}

impl Session {
    pub(super) fn dessous(&self) -> bool {
        self.dessous
    }

    /// Le cadre de ce qu'on garderait de `zone` : celui du document, sauf le détourage d'une
    /// fenêtre dont on a changé la zone.
    fn cadre(&self, document: &Document, zone: RectPx) -> Option<Cadre> {
        match &self.sans_detourage {
            Some(sans) if zone != self.depart.zone_gardee() => {
                if document.cadre == self.depart.cadre {
                    sans.clone()
                } else {
                    document.cadre.clone()
                }
            }
            _ => document.cadre.clone(),
        }
    }

    /// `document` tel qu'on le garderait en s'arrêtant sur `zone`.
    pub(super) fn arrete(&self, mut document: Document, zone: RectPx) -> Document {
        document.cadre = self.cadre(&document, zone);
        let entiere =
            (zone.largeur, zone.hauteur) == (document.origine.largeur, document.origine.hauteur);
        document.rognage = (!entiere).then_some(zone);
        document
    }

    /// Peint l'écran figé en `cadre`, à `s` points par pixel, et la capture à sa place : tout
    /// ce qui n'est pas `zone`, ce qu'on garde, est voilé.
    ///
    /// Le rendu arrive d'un autre fil, un instant après le geste : `montree` peut en montrer
    /// une zone d'avant. Ce qui manque alors est l'écran lui-même, au même endroit.
    pub(super) fn peindre(
        &mut self,
        peintre: &egui::Painter,
        (cadre, s): (Rect, f32),
        zone: RectPx,
        montree: &Montree,
    ) {
        let tout = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        let blanc = egui::Color32::WHITE;
        let fond = self
            .fond
            .get_or_insert_with(|| crate::selection::texture(peintre.ctx(), "ecran", &self.image));
        peintre.image(fond.id(), cadre, tout, blanc);
        let a_l_ecran = sur_l_origine(cadre, s, zone);
        let (emprise, gardee) = (montree.emprise, montree.gardee);
        let rendue = Rect::from_min_size(
            sur_l_origine(cadre, s, gardee).min - Vec2::new(emprise.x as f32, emprise.y as f32) * s,
            Vec2::new(emprise.largeur as f32, emprise.hauteur as f32) * s,
        );
        let voiler = |autour: Rect| {
            for bande in autour_de(cadre, autour) {
                peintre.rect_filled(bande, 0.0, VOILE_DU_ROGNAGE);
            }
        };
        match montree.texture {
            // Un cadre déborde de la zone : sur l'écran voilé, il se voit entier.
            Some(texture) if montree.encadree && gardee == zone => {
                peintre.rect_filled(cadre, 0.0, VOILE_DU_ROGNAGE);
                texture.peindre(peintre, rendue);
            }
            Some(texture) => {
                let commune = a_l_ecran.intersect(sur_l_origine(cadre, s, gardee));
                texture.peindre(&peintre.with_clip_rect(commune), rendue);
                voiler(a_l_ecran);
            }
            None => voiler(a_l_ecran),
        }
    }
}

/// Ce que la barre et la pastille peuvent occuper de l'écran : sous l'encoche, au-dessus du bord.
fn utile(ecran: Rect) -> Rect {
    Rect::from_min_max(
        Pos2::new(
            ecran.left() + flottant::MARGE,
            ecran.top() + HAUT_DE_LA_BARRE,
        ),
        Pos2::new(
            ecran.right() - flottant::MARGE,
            ecran.bottom() - flottant::MARGE,
        ),
    )
}

/// Où se tient un panneau de `largeur` : à côté de la zone, du côté le plus libre ou de
/// l'autre, et hors de la barre, au-dessus ou au-dessous d'elle.
fn place_du_panneau(ecran: Rect, zone: Rect, barre: Rect, largeur: f32, a_droite: bool) -> Rect {
    let utile = utile(ecran);
    let (gauche_min, gauche_max) = (utile.left(), utile.right() - largeur);
    let ecart = flottant::ECART_DE_LA_ZONE;
    let x = if !zone.is_positive() {
        if a_droite { gauche_max } else { gauche_min }
    } else if a_droite {
        zone.right() + ecart
    } else {
        zone.left() - ecart - largeur
    };
    let x = x.min(gauche_max).max(gauche_min);
    let mut bande = utile.y_range();
    if barre.left() < x + largeur && x < barre.right() {
        let dessus = egui::Rangef::new(bande.min, barre.top() - flottant::MARGE);
        let dessous = egui::Rangef::new(barre.bottom() + flottant::MARGE, bande.max);
        bande = if dessus.span() >= dessous.span() {
            dessus
        } else {
            dessous
        };
    }
    let hauteur = bande.span().clamp(160.0, 560.0);
    let haut = if zone.is_positive() {
        zone.top().min(bande.max - hauteur).max(bande.min)
    } else {
        bande.min
    };
    Rect::from_min_size(Pos2::new(x, haut), Vec2::new(largeur, hauteur))
}

impl Appli {
    /// L'éditeur, sur l'écran figé que décrit `depart`. `encadrement` donne le cadre de la
    /// capture d'après son document.
    pub fn sur_l_ecran(
        ctx: &egui::Context,
        depart: Depart,
        encadrement: impl FnOnce(&Document) -> Encadrement,
        configuration: Partage,
    ) -> Result<Appli, String> {
        let (origine, chargee) = OrigineChargee::en_memoire(&depart.nom, depart.image.clone());
        let mut document = Document::de_l_origine(origine);
        document.rognage = Some(depart.zone)
            .filter(|z| (z.largeur, z.hauteur) != (depart.image.largeur(), depart.image.hauteur()));
        let encadrement = encadrement(&document);
        document.cadre = encadrement.cadre;
        let ouvert = fichiers::sur_l_ecran(&document, Arc::new(chargee))?;
        // Ni bibliothèque ni tiroir : la session n'ouvre rien, et n'écrit rien.
        let mut appli = Appli::dans(ctx, depart.fenetre, Err(String::new()), None, configuration);
        appli.tampons.sans_import();
        appli.capture = Some(Capture::nouvelle(
            ouvert,
            None,
            appli.rendeur.prochaine_generation(),
        ));
        appli.session = Some(Session {
            image: depart.image,
            fond: depart.fond,
            depart: document,
            sans_detourage: encadrement.sans_detourage,
            aplaties: false,
            issue: None,
            champ: false,
            dessous: false,
            inverse: false,
        });
        appli.proteger_la_capture();
        Ok(appli)
    }

    /// Ce qu'on garde, détaché de l'écran, et la zone qu'il en prend. Rien d'autre ne sort de
    /// la session.
    pub fn detacher(&self) -> Result<(Detachee, RectPx), String> {
        let (Some(session), Some(capture)) = (&self.session, &self.capture) else {
            return Err(String::new());
        };
        let document = capture.edition.document();
        let zone = document.zone_gardee();
        let arrete = session.arrete(document.clone(), zone);
        let detachee = capture
            .ouvert
            .origine
            .detacher(&arrete)
            .map_err(|e| e.to_string())?;
        Ok((detachee, zone))
    }

    /// Montre ce que l'application a à dire — une sortie qui a échoué, un message venu
    /// d'ailleurs : rien d'autre ne se voit par-dessus l'écran figé.
    pub fn relayer(&mut self, texte: impl Into<String>, erreur: bool) {
        if erreur {
            self.signaler(texte);
        } else {
            self.dire(texte);
        }
    }

    /// Ce qu'on perdrait à fermer la session : des annotations, un cadre choisi, un texte en
    /// cours. Une zone qu'on a seulement retaillée se retrace.
    pub(super) fn a_perdre_sur_l_ecran(&self, session: &Session, capture: &Capture) -> bool {
        let document = capture.edition.document();
        !document.annotations.is_empty()
            || document.illustration.is_some()
            || !document.cotes.is_empty()
            || document.cadre != session.depart.cadre
            || capture
                .edition
                .texte_en_cours()
                .is_some_and(|t| !t.contenu.trim().is_empty())
    }

    /// Finit la session par `issue`. Un texte en cours qui ne s'écrit pas la retient.
    pub(super) fn finir(&mut self, issue: Issue) {
        if self.confidentielle() && issue != Issue::Abandonner {
            match issue {
                Issue::Epingler => self.signaler(tr().partage.memoire),
                Issue::Ranger => self.ouvrir_apercu(super::partage::But::Exporter),
                _ => self.ouvrir_apercu(super::partage::But::CopierEtFermer),
            }
            return;
        }
        if issue != Issue::Abandonner && self.controler_la_sortie(super::partage::But::Finir(issue))
        {
            return;
        }
        self.finir_apres_controle(issue);
    }

    pub(super) fn finir_apres_controle(&mut self, issue: Issue) {
        if issue != Issue::Abandonner
            && let Some(c) = &mut self.capture
        {
            if let Err(raison) = c.edition.valider_texte() {
                self.signaler((tr().editeur.texte_en_cours_ne_s_ecrit_pas)(&raison));
                return;
            }
            c.edition.abandonner_geste();
        }
        if let Some(session) = &mut self.session {
            session.issue = Some(issue);
        }
    }

    /// Dessine la session dans la fenêtre de l'écran figé. Rend ce qu'on demande en finissant ;
    /// la session attend alors ce que la chaîne en fait.
    pub fn afficher_sur_l_ecran(&mut self, ui: &mut egui::Ui) -> Option<Issue> {
        let ctx = ui.ctx().clone();
        let ecran = ui.max_rect();
        self.reglages.echelle = ctx.pixels_per_point();
        self.suivre_les_themes();
        self.recevoir_le_rendu(&ctx);
        self.fermeture(&ctx);
        if self.montrer_apercu(ui) {
            return self.session.as_mut()?.issue.take();
        }
        if !self.dialogue_ouvert() {
            self.clavier_sur_l_ecran(&ctx);
        }
        self.suivre_le_masquage();
        self.toile(ui);
        // La barre se tient contre la zone : pendant qu'on déplace ou qu'on retaille celle-ci,
        // elle serait en travers. Elle reparaît au relâché, à sa nouvelle place.
        let efface = self.session.as_ref().is_some_and(|s| s.dessous)
            || (self.capture.as_ref()).is_some_and(|c| c.edition.rognage_saisi().is_some());
        let mut au_dessus_du_bandeau = ecran;
        if !efface {
            au_dessus_du_bandeau = self.controles(ui, ecran);
        }
        self.suivre_les_tampons(&ctx);
        if self.confidentielle() {
            let j = apparence::jetons();
            egui::Area::new(Id::unique("en-memoire"))
                .anchor(egui::Align2::CENTER_TOP, [0., 8.])
                .order(Order::Foreground)
                .show(&ctx, |ui| {
                    Frame::new()
                        .fill(j.fenetre)
                        .inner_margin(Margin::symmetric(10, 5))
                        .corner_radius(6)
                        .show(ui, |ui| {
                            ui.strong(tr().partage.sans_archive)
                                .on_hover_text(tr().partage.memoire);
                        });
                });
        }
        composants::bandeau(&ctx, au_dessus_du_bandeau, &mut self.message, "sur-l-ecran");
        self.saisie_de_texte(&ctx);
        self.confirmation(&ctx);
        self.dialogue_du_nouveau_theme(&ctx);
        self.dialogue_des_profils(&ctx);
        self.suivre_le_dialogue(&ctx);
        self.demander_le_rendu(&ctx);
        if std::mem::take(&mut self.fermer) {
            self.finir(Issue::Abandonner);
        }
        let session = self.session.as_mut()?;
        // Le champ qu'on vient de valider n'est plus là, mais egui ne l'oublie qu'à la passe
        // suivante.
        session.champ = ctx
            .memory(|m| m.focused())
            .is_some_and(|id| ctx.viewport(|v| v.this_pass.widgets.contains(id)));
        session.issue.take()
    }

    /// Le clavier de la session : les lettres des outils et l'édition, comme dans la fenêtre ;
    /// Entrée et Cmd+C copient et ferment, Cmd+S range, Cmd+P épingle, Échap renonce.
    fn clavier_sur_l_ecran(&mut self, ctx: &egui::Context) {
        let occupe = self.en_attente.is_some()
            || self.nouveau_theme.is_some()
            || self.personnalisation.is_some()
            || self.detourage.is_some()
            || egui::Popup::is_any_open(ctx);
        let (Some(session), Some(capture)) = (&mut self.session, &self.capture) else {
            return;
        };
        let saisie = occupe
            || session.champ
            || ctx.egui_wants_keyboard_input()
            || capture.edition.texte_en_cours().is_some();
        session.dessous = !saisie && ctx.input(|i| i.key_down(Key::Space));
        if saisie {
            return;
        }
        if self.apercu_au_clavier(ctx) {
            return;
        }
        self.profil_au_clavier(ctx);
        for evenement in ctx.input(|i| i.events.clone()) {
            match evenement {
                Event::Copy => self.finir(Issue::Copier),
                Event::Text(texte) => {
                    if let Some(outil) = texte
                        .chars()
                        .next()
                        .and_then(Outil::de_la_touche)
                        .filter(|o| *o != Outil::Rogner)
                    {
                        self.choisir_outil(outil);
                    }
                }
                Event::Key {
                    key, pressed: true, ..
                } => match key {
                    Key::Delete | Key::Backspace => self.effacer(),
                    Key::Enter => self.entree(),
                    Key::Escape => self.renoncer(),
                    _ => {}
                },
                _ => {}
            }
        }
        self.pousser_et_choisir(ctx);
        let commande = |touche| KeyboardShortcut::new(Modifiers::COMMAND, touche);
        let (ranger, epingler) = ctx.input_mut(|i| {
            (
                i.consume_shortcut(&commande(Key::S)),
                i.consume_shortcut(&commande(Key::P)),
            )
        });
        self.historique_au_clavier(ctx);
        if ranger {
            self.finir(Issue::Ranger);
        }
        if epingler {
            self.finir(Issue::Epingler);
        }
    }

    /// Entrée : ferme un lasso en cours ; sinon, copie, range et ferme.
    fn entree(&mut self) {
        match &mut self.capture {
            Some(c) if c.edition.lasso_en_cours() => {
                c.edition.fermer_lasso(&self.reglages);
            }
            _ => self.finir(Issue::Copier),
        }
    }

    /// Échap, un pas à la fois : le détourage, le geste ou le lasso en cours, ce qui est
    /// choisi ; puis la session, qui demande d'abord s'il y a quelque chose à perdre.
    fn renoncer(&mut self) {
        if std::mem::take(&mut self.reglages.detourer) {
            return;
        }
        let Some(c) = &mut self.capture else {
            return;
        };
        if c.edition.geste_en_cours() {
            c.edition.abandonner_geste();
        } else if !c.edition.selection().is_empty() {
            c.edition.selectionner(None);
        } else {
            self.demander_la_fermeture();
        }
    }

    // --- Les contrôles --------------------------------------------------------------------

    /// La barre de la session : les outils — sans « Recadrer », dont les poignées sont toujours
    /// là —, l'historique, les quatre sorties, la copie seule pleine ; au-dessous, les réglages de
    /// l'outil.
    fn barre_sur_l_ecran(&self, ctx: &egui::Context) -> chrome::Controles {
        let cmd = |touche| ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, touche));
        let t = &tr().sur_l_ecran;
        chrome::Controles {
            debut: vec![self.selecteur_de_profil()],
            outils: self.barre_du_profil(usize::MAX, true),
            reglages: self.reglages_et_theme(),
            sorties: vec![
                Element::Groupe(self.groupe_de_l_historique(ctx)),
                Element::Groupe(Groupe::new(
                    super::partage::APERCU,
                    Genre::Actions,
                    vec![super::partage::article(ctx)],
                )),
                Element::Groupe(Groupe::new(
                    FINIR,
                    Genre::Actions,
                    vec![
                        Article::new(Icone::Epingle, t.epingler)
                            .permis(!self.confidentielle())
                            .raccourci(Some(cmd(Key::P))),
                        Article::new(
                            Icone::Enregistrer,
                            if self.confidentielle() {
                                tr().editeur.exporter_en_png
                            } else {
                                t.enregistrer
                            },
                        )
                        .raccourci(Some(cmd(Key::S))),
                        Article::new(Icone::Fermer, t.fermer),
                    ],
                )),
                Element::Principal {
                    cle: COPIER,
                    icone: Icone::CopierEtFermer,
                    texte: tr().commun.copier.into(),
                    detail: if self.confidentielle() {
                        tr().partage.limites
                    } else {
                        t.copier
                    }
                    .into(),
                    // La plus courte des deux touches : ⌘C copie aussi.
                    raccourci: Some("↵".into()),
                    permis: true,
                    confirmation: Some(COPIE),
                },
            ],
        }
    }

    /// Montre la barre, le panneau de l'outil s'il en a un, et la pastille de l'état. Rend ce
    /// qui reste de l'écran au-dessus d'elle, où se lit un message.
    fn controles(&mut self, ui: &mut egui::Ui, ecran: Rect) -> Rect {
        let ctx = ui.ctx().clone();
        let zone = self.capture.as_ref().and_then(|c| {
            let (cadre, s) = c.cadre?;
            Some(sur_l_origine(cadre, s, c.edition.document().zone_gardee()))
        });
        let zone = zone.unwrap_or(Rect::NOTHING);
        let mut barre = self.barre_sur_l_ecran(&ctx);
        let bornes = utile(ecran);
        let inverse = self.session.as_ref().is_some_and(|s| s.inverse);
        let bord = flottant::bord_de_barre(bornes, zone, inverse);
        let cote = flottant::LARGEUR_LATERALE + flottant::ECART_DE_LA_ZONE;
        let basculable = matches!(
            bord,
            flottant::BordDeBarre::Haut | flottant::BordDeBarre::Bas
        ) || (bord.lateral()
            && zone.left() - bornes.left() >= cote
            && bornes.right() - zone.right() >= cote);
        if basculable {
            barre.debut.push(Element::Groupe(Groupe::new(
                BASCULER,
                Genre::Actions,
                vec![Article::new(Icone::Tiroir, tr().profils.basculer)],
            )));
        }
        let largeur = |c: &chrome::Controles| {
            chrome::largeur_de_la_barre(&ctx, c, chrome::Forme::Pleine)
                + 2.0 * flottant::AIR_DU_PANNEAU
        };
        // Réunir les actions secondaires avant de céder la place de Copier.
        let objectif = zone.width().clamp(656.0, 1100.0).min(bornes.width());
        let grouper = |c: &mut chrome::Controles| {
            let principal = c.sorties.pop().expect("copier");
            c.sorties = vec![
                chrome::regrouper(&c.sorties, "actions", tr().profils.commandes, Icone::Images),
                principal,
            ];
        };
        let replier = |c: &mut chrome::Controles| {
            c.reglages = vec![chrome::regrouper(
                &c.reglages,
                "proprietes",
                tr().profils.proprietes,
                Icone::Reglages,
            )];
        };
        let mut style = None;
        let place = if bord.lateral() {
            grouper(&mut barre);
            replier(&mut barre);
            let max = ((bornes.height() - 2.0 * flottant::AIR_DU_PANNEAU)
                / (flottant::COTE + flottant::ECART)) as usize;
            barre.outils = self.barre_du_profil(max.saturating_sub(3), false);
            bord.place(
                bornes,
                zone,
                Vec2::new(flottant::LARGEUR_LATERALE, chrome::hauteur_laterale(&barre)),
            )
        } else {
            if objectif < 520.0 {
                grouper(&mut barre);
            }
            if largeur(&barre) > objectif {
                for n in (0..=self.outils_du_profil().count()).rev() {
                    barre.outils = self.barre_du_profil(n, false);
                    if largeur(&barre) <= objectif {
                        break;
                    }
                }
            }
            let l = largeur(&barre).min(bornes.width());
            let total = bord.place(bornes, zone, Vec2::new(l, flottant::HAUTEUR_DES_DEUX));
            let outils = total.with_max_y(total.top() + flottant::HAUTEUR_DU_PANNEAU);
            let calculer = |c: &chrome::Controles| {
                chrome::place_des_reglages(
                    &ctx,
                    &c.reglages,
                    total.x_range(),
                    total.center().x,
                    total.bottom() - flottant::HAUTEUR_DU_PANNEAU,
                )
            };
            let mut reglages = calculer(&barre);
            if reglages.cadre.width() > l {
                replier(&mut barre);
                reglages = calculer(&barre);
            }
            style = Some(reglages);
            outils
        };
        let mut evenements = Vec::new();
        // Une zone flottante d'egui : rien de ce qu'on y fait n'atteint la toile dessous.
        egui::Area::new(Id::unique("barre-sur-l-ecran"))
            .order(Order::Middle)
            .fixed_pos(place.min)
            .constrain(false)
            .show(&ctx, |ui| {
                ui.set_min_size(place.size());
                ui.set_max_size(place.size());
                evenements = if bord.lateral() {
                    chrome::dessiner_palette(ui, &barre)
                } else {
                    chrome::dessiner_sur_l_ecran(ui, &barre).evenements
                };
            });
        let mut place = place;
        if let Some(style) = style {
            let reglages = style.cadre;
            egui::Area::new(Id::unique("reglages-sur-l-ecran"))
                .order(Order::Middle)
                .fixed_pos(reglages.min)
                .constrain(false)
                .show(&ctx, |ui| {
                    ui.set_min_size(reglages.size());
                    ui.set_max_size(reglages.size());
                    evenements.extend(chrome::dessiner_les_reglages(
                        ui,
                        &barre.reglages,
                        &style,
                        true,
                    ));
                });
            place = place.union(reglages);
        }
        self.appliquer_sur_l_ecran(&ctx, evenements);
        self.panneaux(&ctx, ecran, zone, place);
        let pastille = self.pastille_sur_l_ecran(ui, ecran, zone, place);
        // Un message se lit en bas, au-dessus de ce qui s'y tient.
        let mut bas = ecran.bottom();
        for r in [pastille, place] {
            if r.bottom() > bas - HAUTEUR_D_UN_MESSAGE && r.top() > ecran.center().y {
                bas = r.top();
            }
        }
        Rect::from_min_max(ecran.min, Pos2::new(ecran.max.x, bas))
    }

    fn appliquer_sur_l_ecran(&mut self, ctx: &egui::Context, evenements: Vec<Evenement>) {
        for evenement in evenements {
            match &evenement {
                Evenement::Clic { cle: BASCULER, .. } => {
                    if let Some(session) = &mut self.session {
                        session.inverse = !session.inverse;
                    }
                }
                Evenement::Clic { cle: COPIER, .. } => self.finir(Issue::Copier),
                Evenement::Clic { cle: FINIR, index } => match index {
                    0 => self.finir(Issue::Epingler),
                    1 => self.finir(Issue::Ranger),
                    _ => self.demander_la_fermeture(),
                },
                _ => self.appliquer(ctx, vec![evenement]),
            }
        }
    }

    /// Les tampons, quand leur outil est en main, et le masquage assisté : contre la zone, du
    /// côté qu'elle laisse le plus libre, pleins — on y lit des listes.
    fn panneaux(&mut self, ctx: &egui::Context, ecran: Rect, zone: Rect, barre: Rect) {
        let tampons = self.outil == Outil::Tampon;
        if !tampons && self.masquage.is_none() {
            return;
        }
        let j = apparence::jetons();
        let libre_a_droite = if barre.height() > flottant::HAUTEUR_DES_DEUX {
            barre.center().x < zone.center().x
        } else {
            ecran.right() - zone.right() >= zone.left() - ecran.left()
        };
        let montrer =
            |nom: &str, largeur: f32, a_droite: bool, contenu: &mut dyn FnMut(&mut egui::Ui)| {
                let place = place_du_panneau(ecran, zone, barre, largeur, a_droite);
                egui::Area::new(Id::unique(("panneau-sur-l-ecran", nom)))
                    .order(Order::Middle)
                    .fixed_pos(place.min)
                    .constrain(false)
                    .show(ctx, |ui| {
                        Frame::new()
                            .fill(j.chrome)
                            .stroke(Stroke::new(1.0, j.filet))
                            .corner_radius(CornerRadius::same(flottant::ARRONDI_PASTILLE))
                            .inner_margin(Margin::same(1))
                            .show(ui, |ui| {
                                ui.set_min_size(place.size());
                                ui.set_max_size(place.size());
                                contenu(ui);
                            });
                    });
            };
        if tampons {
            let detourage = self.reglages.detourer;
            let tiroir = &mut self.tampons;
            montrer(
                "tampons",
                tampons::LARGEUR_DU_TIROIR,
                libre_a_droite,
                &mut |ui| tiroir.afficher(ui, detourage, true),
            );
        }
        let mut demande = None;
        if let Some(m) = &mut self.masquage {
            montrer(
                "masquage",
                masquage_assiste::LARGEUR,
                // Les deux à la fois : chacun son côté.
                libre_a_droite != tampons,
                &mut |ui| demande = m.afficher(ui),
            );
        }
        match demande {
            Some(masquage_assiste::Demande::Fermer) => self.masquage = None,
            Some(masquage_assiste::Demande::Masquer) => self.masquer_les_propositions(),
            None => {}
        }
    }

    /// La pastille : la taille de ce qu'on garde, le nombre d'annotations, et les touches.
    /// Elle ne se clique pas, et s'efface sous le pointeur et pendant un geste : on annote
    /// aussi ce qu'elle couvre. Rend sa place.
    fn pastille_sur_l_ecran(&self, ui: &egui::Ui, ecran: Rect, sur: Rect, barre: Rect) -> Rect {
        let (Some(c), Some(session)) = (&self.capture, &self.session) else {
            return ecran;
        };
        const RETRAIT: f32 = 14.0;
        let t = &tr().sur_l_ecran;
        let teinte = flottant::pastille_sur_l_ecran();
        let zone = c.edition.rognage_affiche();
        let texte = format!(
            "{} × {} px  ·  {}  ·  {}",
            zone.largeur,
            zone.hauteur,
            nombre_d_annotations(c.edition.document().annotations.len()),
            if session.aplaties {
                t.aplaties
            } else {
                t.consigne
            }
        );
        let mut tache = egui::text::LayoutJob::simple(
            texte,
            egui::FontId::proportional(apparence::mesures().texte),
            teinte.encre,
            (ecran.width() - 2.0 * (flottant::MARGE + RETRAIT)).max(0.0),
        );
        tache.halign = Align::Center;
        let galee = ui.painter().layout_job(tache);
        let taille = Vec2::new(
            galee.size().x + 2.0 * RETRAIT,
            (galee.size().y + 14.0).max(flottant::HAUTEUR_PASTILLE),
        );
        let utile = Rect::from_min_max(
            Pos2::new(ecran.left(), ecran.top() + HAUT_DE_LA_BARRE),
            Pos2::new(ecran.right(), ecran.bottom() - BAS_DE_LA_CONSIGNE),
        );
        let place = flottant::place_de_la_pastille(utile, barre, sur, taille);
        let pointeur = ui.ctx().pointer_latest_pos();
        let gene =
            c.edition.geste_en_cours() || pointeur.is_some_and(|p| place.expand(24.0).contains(p));
        if !gene {
            let peintre = ui.painter();
            flottant::poser(peintre, place, flottant::ARRONDI_PASTILLE, &teinte);
            let haut = place.center().y - galee.size().y / 2.0;
            peintre.galley(Pos2::new(place.center().x, haut), galee, teinte.encre);
        }
        place
    }
}

/// Les outils de la session.
#[cfg(test)]
fn outils() -> impl Iterator<Item = Outil> {
    Outil::TOUS.into_iter().filter(|o| *o != Outil::Rogner)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use ccraft_coeur::Annotation;
    use egui::{Modifiers, pos2, vec2};

    use super::*;

    /// Un écran de 1 200 × 700 points, à deux pixels par point.
    const ECRAN: Vec2 = Vec2::new(1200.0, 700.0);
    const ZONE: RectPx = RectPx {
        x: 600,
        y: 400,
        largeur: 800,
        hauteur: 500,
    };
    /// Ce qui est hors de la zone, et ne doit sortir d'ici sous aucune forme.
    const SECRET: [u8; 4] = [255, 0, 255, 255];
    const DEDANS: [u8; 4] = [240, 240, 240, 255];

    fn ecran(zone: RectPx) -> Arc<ImageRvba> {
        let (l, h) = (2 * ECRAN.x as u32, 2 * ECRAN.y as u32);
        let mut octets = Vec::with_capacity((l * h * 4) as usize);
        for y in 0..h {
            for x in 0..l {
                let dedans = (zone.x..zone.x + zone.largeur).contains(&x)
                    && (zone.y..zone.y + zone.hauteur).contains(&y);
                octets.extend(if dedans { DEDANS } else { SECRET });
            }
        }
        Arc::new(ImageRvba::new(l, h, octets).unwrap())
    }

    /// La session dans sa fenêtre, rendue.
    struct Banc {
        ctx: egui::Context,
        appli: Appli,
        formes: Vec<egui::Shape>,
    }

    impl Banc {
        fn ouvrir(zone: RectPx) -> Banc {
            Banc::habille(zone, |_| Encadrement::default())
        }

        fn habille(zone: RectPx, cadre: impl FnOnce(&Document) -> Encadrement) -> Banc {
            let ctx = egui::Context::default();
            apparence::installer(&ctx);
            let depart = Depart {
                fenetre: egui::ViewportId::ROOT,
                image: ecran(zone),
                fond: None,
                nom: "14h05m07 — Safari.origine.png".into(),
                zone,
            };
            let configuration = Partage::depuis(Err("pas de fichier".into()));
            let appli = Appli::sur_l_ecran(&ctx, depart, cadre, configuration).unwrap();
            let mut banc = Banc {
                ctx,
                appli,
                formes: Vec::new(),
            };
            banc.attendre_le_rendu();
            banc
        }

        /// Laisse le rendu arriver de son fil : celui de la dernière demande.
        fn attendre_le_rendu(&mut self) {
            for _ in 0..1000 {
                self.passe(vec![]);
                let c = self.appli.capture.as_ref().unwrap();
                if c.texture.is_some() && c.gardee == self.zone() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(5));
            }
            panic!("le rendu n'est jamais arrivé");
        }

        fn passe(&mut self, events: Vec<Event>) -> Option<Issue> {
            let entree = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, ECRAN)),
                max_texture_side: Some(8192),
                events,
                ..Default::default()
            };
            let appli = &mut self.appli;
            let mut issue = None;
            let mut sortie = self.ctx.run_ui(entree, |ui| {
                issue = appli.afficher_sur_l_ecran(ui).or(issue)
            });
            sortie.textures_delta.clear();
            fn defaire(forme: egui::Shape, vers: &mut Vec<egui::Shape>) {
                match forme {
                    egui::Shape::Vec(formes) => formes.into_iter().for_each(|f| defaire(f, vers)),
                    forme => vers.push(forme),
                }
            }
            self.formes.clear();
            for c in sortie.shapes {
                defaire(c.shape, &mut self.formes);
            }
            issue
        }

        fn touche(&mut self, key: Key, modifiers: Modifiers) -> Option<Issue> {
            let evenement = |pressed| Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            };
            let issue = self.passe(vec![evenement(true)]);
            self.passe(vec![evenement(false)]).or(issue)
        }

        fn ecrire(&mut self, texte: &str) -> Option<Issue> {
            self.passe(vec![Event::Text(texte.into())])
        }

        fn bouton(pos: Pos2, pressed: bool) -> Event {
            Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }
        }

        fn glisser(&mut self, de: Pos2, vers: Pos2) {
            self.passe(vec![Event::PointerMoved(de)]);
            self.passe(vec![Banc::bouton(de, true)]);
            for pas in 1..=4 {
                self.passe(vec![Event::PointerMoved(de.lerp(vers, pas as f32 / 4.0))]);
            }
            self.passe(vec![Banc::bouton(vers, false)]);
            self.passe(vec![]);
        }

        fn cliquer(&mut self, en: Pos2) -> Option<Issue> {
            self.passe(vec![Event::PointerMoved(en)]);
            self.passe(vec![Banc::bouton(en, true)]);
            let issue = self.passe(vec![Banc::bouton(en, false)]);
            self.passe(vec![]).or(issue)
        }

        fn edition(&self) -> &crate::modele::Edition {
            &self.appli.capture.as_ref().unwrap().edition
        }

        fn zone(&self) -> RectPx {
            self.edition().document().zone_gardee()
        }

        fn annotations(&self) -> &[Annotation] {
            &self.edition().document().annotations
        }

        /// Où est peinte la barre.
        fn barre(&self) -> Option<Rect> {
            let id = Id::unique("barre-sur-l-ecran");
            self.ctx
                .memory(|m| {
                    m.areas()
                        .visible_last_frame(&egui::LayerId::new(Order::Middle, id))
                })
                .then(|| self.ctx.memory(|m| m.area_rect(id)))
                .flatten()
        }

        fn texte(&self, texte: &str) -> Option<Rect> {
            self.formes.iter().find_map(|f| match f {
                egui::Shape::Text(t) if t.galley.text() == texte => Some(t.visual_bounding_rect()),
                _ => None,
            })
        }
    }

    /// Un rectangle tracé dans la zone, en points de l'écran.
    const TRACE: (Pos2, Pos2) = (pos2(380.0, 260.0), pos2(520.0, 340.0));

    fn annote() -> Banc {
        let mut banc = Banc::ouvrir(ZONE);
        banc.ecrire("r");
        banc.glisser(TRACE.0, TRACE.1);
        assert_eq!(banc.annotations().len(), 1);
        banc
    }

    /// L'écran reste où il est : la zone n'a pas bougé d'un point, et l'annotation tombe sous
    /// le pointeur.
    #[test]
    fn la_capture_reste_a_sa_place_sur_l_ecran() {
        let banc = annote();
        let (cadre, s) = banc.appli.capture.as_ref().unwrap().cadre.unwrap();
        assert_eq!(cadre, Rect::from_min_size(Pos2::ZERO, ECRAN));
        assert_eq!(s, 0.5);
        let Annotation::Rectangle { zone, .. } = &banc.annotations()[0] else {
            panic!("{:?}", banc.annotations()[0]);
        };
        let trace = Rect::from_min_size(
            pos2(zone.x, zone.y) / 2.0,
            vec2(zone.largeur, zone.hauteur) / 2.0,
        );
        assert!((trace.min - TRACE.0).length() < 1.0, "{trace:?}");
        assert!((trace.max - TRACE.1).length() < 1.0, "{trace:?}");
    }

    /// Ce qui sort de la session est la zone, et elle seule : pas un pixel du reste.
    #[test]
    fn rien_du_reste_de_l_ecran_ne_sort_de_la_session() {
        let banc = annote();
        let (detachee, zone) = banc.appli.detacher().unwrap();
        assert_eq!(zone, ZONE);
        let origine = detachee.origine.image();
        assert_eq!((origine.largeur(), origine.hauteur()), (800, 500));
        let reste = |image: &ImageRvba| image.octets().chunks_exact(4).any(|p| p == SECRET);
        assert!(!reste(origine));
        assert!(!reste(
            &detachee.origine.aplatir(&detachee.document).unwrap()
        ));
        assert_eq!(detachee.document.rognage, None);
        assert_eq!(detachee.document.annotations.len(), 1);
    }

    /// Les poignées de la zone se tirent quel que soit l'outil, sans rien tracer.
    #[test]
    fn les_poignees_retaillent_avec_tous_les_outils() {
        for outil in outils() {
            let mut banc = Banc::ouvrir(ZONE);
            banc.appli.choisir_outil(outil);
            banc.glisser(pos2(700.0, 450.0), pos2(750.0, 500.0));
            assert!(banc.annotations().is_empty(), "{outil:?}");
            let attendue = RectPx {
                largeur: 900,
                hauteur: 600,
                ..ZONE
            };
            assert_eq!(banc.zone(), attendue, "{outil:?}");
        }
    }

    /// Un trait commencé hors de la zone ne s'y verrait pas, et serait perdu.
    #[test]
    fn rien_ne_se_trace_en_commencant_hors_de_la_zone() {
        for outil in outils() {
            let mut banc = Banc::ouvrir(ZONE);
            banc.appli.choisir_outil(outil);
            banc.glisser(pos2(120.0, 300.0), pos2(500.0, 320.0));
            banc.cliquer(pos2(120.0, 300.0));
            assert!(banc.annotations().is_empty(), "{outil:?}");
            assert!(banc.edition().texte_en_cours().is_none(), "{outil:?}");
            assert_eq!(banc.zone(), ZONE, "{outil:?}");
        }
    }

    /// La zone tient l'écran entier, la barre est dessus : ce qu'on y fait n'atteint pas la
    /// capture. Espace tenu, la barre s'efface, et l'on annote ce qu'elle couvrait.
    #[test]
    fn la_barre_ne_laisse_rien_passer_et_espace_l_efface() {
        let tout = RectPx {
            x: 0,
            y: 0,
            largeur: 2400,
            hauteur: 1400,
        };
        let mut banc = Banc::ouvrir(tout);
        banc.ecrire("r");
        banc.passe(vec![]);
        let barre = banc.barre().expect("la barre");
        // Sur ses boutons, et entre eux.
        let bords = barre.shrink(flottant::MARGE).x_range();
        for pas in 0..=24 {
            let x = egui::lerp(bords.min..=bords.max, pas as f32 / 24.0);
            let de = pos2(x, barre.center().y);
            banc.glisser(de, pos2(500.0, 400.0));
            assert!(banc.annotations().is_empty(), "un trait depuis {de:?}");
        }
        banc.appli.choisir_outil(Outil::Rectangle);
        banc.passe(vec![espace(true)]);
        banc.passe(vec![]);
        assert_eq!(banc.barre(), None);
        banc.appli.choisir_outil(Outil::Rectangle);
        banc.glisser(barre.left_center(), barre.center() + vec2(0.0, 60.0));
        assert_eq!(banc.annotations().len(), 1);
        banc.passe(vec![espace(false)]);
        banc.passe(vec![]);
        assert!(banc.barre().is_some());
    }

    fn espace(pressed: bool) -> Event {
        Event::Key {
            key: Key::Space,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    /// L'issue #87 : Espace tenu, un glisser déplace la zone, quel que soit l'outil et d'où
    /// qu'il parte ; il ne trace rien, ne change pas sa taille, et s'annule. Relâcher Espace
    /// avant le bouton ne l'interrompt pas.
    #[test]
    fn espace_tenu_un_glisser_deplace_la_zone() {
        let (dedans, dehors, poignee) =
            (pos2(420.0, 300.0), pos2(120.0, 100.0), pos2(707.0, 457.0));
        for outil in outils() {
            for de in [dedans, dehors, poignee] {
                let mut banc = Banc::ouvrir(ZONE);
                banc.appli.choisir_outil(outil);
                banc.passe(vec![espace(true)]);
                banc.glisser(de, de + vec2(60.0, -40.0));
                banc.passe(vec![espace(false)]);
                assert!(banc.annotations().is_empty(), "{outil:?} depuis {de:?}");
                let attendue = RectPx {
                    x: ZONE.x + 120,
                    y: ZONE.y - 80,
                    ..ZONE
                };
                assert_eq!(banc.zone(), attendue, "{outil:?} depuis {de:?}");
                banc.touche(Key::Z, Modifiers::COMMAND);
                assert_eq!(banc.zone(), ZONE, "{outil:?} : ça s'annule");
            }
        }
        let mut banc = Banc::ouvrir(ZONE);
        banc.passe(vec![Event::PointerMoved(dedans)]);
        banc.passe(vec![espace(true)]);
        banc.passe(vec![Banc::bouton(dedans, true)]);
        banc.passe(vec![Event::PointerMoved(dedans + vec2(30.0, 0.0))]);
        banc.passe(vec![espace(false)]);
        let fin = dedans + vec2(50.0, 10.0);
        banc.passe(vec![Event::PointerMoved(fin)]);
        banc.passe(vec![Banc::bouton(fin, false)]);
        assert_eq!((banc.zone().x, banc.zone().y), (ZONE.x + 100, ZONE.y + 20));
        assert!(banc.annotations().is_empty());
    }

    /// Ce qu'on a annoté montre quelque chose de l'écran : déplacer la zone ne l'en décolle pas.
    #[test]
    fn deplacer_la_zone_laisse_les_annotations_sur_l_ecran() {
        let mut banc = annote();
        let avant = banc.annotations().to_vec();
        banc.passe(vec![espace(true)]);
        banc.glisser(pos2(420.0, 300.0), pos2(450.0, 320.0));
        banc.passe(vec![espace(false)]);
        assert_eq!((banc.zone().x, banc.zone().y), (ZONE.x + 60, ZONE.y + 40));
        assert_eq!(banc.annotations(), avant);
    }

    /// L'issue #87 : la barre se tient contre la zone, pas au bord de l'écran. Elle la suit
    /// quand on la déplace ou qu'on la retaille, et s'efface le temps du geste.
    #[test]
    fn la_barre_suit_la_zone() {
        let contre = |banc: &Banc| {
            let z = banc.zone();
            let (haut, bas) = (z.y as f32 / 2.0, (z.y + z.hauteur) as f32 / 2.0);
            let barre = banc.barre().expect("la barre");
            let ecart = (barre.top() - bas).max(haut - barre.bottom());
            assert!((0.0..=30.0).contains(&ecart), "{barre:?} pour {z:?}");
        };
        let mut banc = Banc::ouvrir(ZONE);
        banc.passe(vec![]);
        contre(&banc);
        banc.passe(vec![espace(true)]);
        banc.glisser(pos2(420.0, 300.0), pos2(420.0, 420.0));
        banc.passe(vec![espace(false)]);
        banc.passe(vec![]);
        contre(&banc);
        let coin = pos2(700.0, (banc.zone().y + banc.zone().hauteur) as f32 / 2.0);
        banc.passe(vec![Event::PointerMoved(coin)]);
        banc.passe(vec![Banc::bouton(coin, true)]);
        banc.passe(vec![Event::PointerMoved(coin - vec2(20.0, 60.0))]);
        banc.passe(vec![Event::PointerMoved(coin - vec2(40.0, 120.0))]);
        assert_eq!(banc.barre(), None, "pendant le geste");
        banc.passe(vec![Banc::bouton(coin - vec2(40.0, 120.0), false)]);
        banc.passe(vec![]);
        contre(&banc);
    }

    /// Changer d'outil change ses menus, pas la place des outils.
    #[test]
    fn la_barre_ne_bouge_pas_d_un_outil_a_l_autre() {
        let mut banc = Banc::ouvrir(ZONE);
        let place = banc.barre().unwrap();
        for outil in outils() {
            banc.appli.choisir_outil(outil);
            for _ in 0..3 {
                banc.passe(vec![]);
            }
            let barre = banc.barre().unwrap();
            assert_eq!(barre.left(), place.left(), "{outil:?}");
            assert!(barre.right() <= ECRAN.x, "{outil:?} : {barre:?}");
        }
    }

    /// Les panneaux à la dernière passe : ce qui est peint d'un dégradé et en a la hauteur.
    fn panneaux(banc: &Banc) -> Vec<Rect> {
        let rects = banc.formes.iter().filter_map(|f| match f {
            egui::Shape::Rect(r) if r.brush.is_some() => Some(r.rect),
            _ => None,
        });
        rects
            .filter(|r| r.height() == flottant::HAUTEUR_DU_PANNEAU)
            .collect()
    }

    /// Deux panneaux l'un sous l'autre, pas une bande d'un bord à l'autre de l'écran (issue #89) :
    /// les outils et les sorties, puis les réglages de l'outil en main, sur le même milieu.
    /// L'action principale est écrite en toutes lettres.
    #[test]
    fn la_barre_et_ses_reglages_sont_deux_panneaux() {
        let mut banc = Banc::ouvrir(ZONE);
        banc.passe(vec![]);
        let vus = panneaux(&banc);
        let [barre, reglages] = vus[..] else {
            panic!("{vus:?}");
        };
        assert!(barre.left() >= flottant::MARGE && barre.right() < ECRAN.x);
        let ecart = reglages.top() - barre.bottom();
        assert_eq!(ecart, flottant::ENTRE_PANNEAUX);
        assert!((barre.center().x - reglages.center().x).abs() <= 1.0);
        let copier = banc.texte(tr().commun.copier).expect("« Copier » écrit");
        assert!(barre.contains_rect(copier), "{copier:?} hors de {barre:?}");
    }

    /// L'outil en main seul a un fond (issue #89), dans la barre ; les autres n'ont que leur icône.
    #[test]
    fn l_outil_en_main_seul_a_un_fond() {
        let mut banc = Banc::ouvrir(ZONE);
        banc.appli.choisir_outil(Outil::Fleche);
        // La barre paraît en fondu : on la regarde une fois là.
        for _ in 0..30 {
            banc.passe(vec![]);
        }
        let barre = panneaux(&banc)[0];
        let boutons: Vec<_> = banc
            .formes
            .iter()
            .filter_map(|f| match f {
                egui::Shape::Rect(r) if r.brush.is_none() && r.fill.a() > 0 => Some(r),
                _ => None,
            })
            .filter(|r| r.rect.height() == flottant::COTE && barre.contains_rect(r.rect))
            .collect();
        let [seul] = boutons[..] else {
            panic!("{boutons:?}");
        };
        assert_eq!(seul.fill, crate::apparence::Jetons::NUIT.choisi);
        assert!(seul.stroke.is_empty());
    }

    /// Un panneau se tient contre la zone, dans l'écran, et jamais sous la barre.
    #[test]
    fn un_panneau_ne_passe_pas_sous_la_barre() {
        let ecran = Rect::from_min_size(Pos2::ZERO, vec2(2560.0, 1440.0));
        for (x, y, l, h) in [
            (900.0, 500.0, 400.0, 300.0),
            (20.0, 60.0, 300.0, 200.0),
            (2200.0, 1100.0, 340.0, 320.0),
            (0.0, 0.0, 2560.0, 1440.0),
        ] {
            let zone = Rect::from_min_size(pos2(x, y), vec2(l, h));
            let barre = flottant::contre_la_zone(
                utile(ecran),
                zone,
                vec2(1100.0, flottant::HAUTEUR_DU_PANNEAU),
            );
            for a_droite in [false, true] {
                let p = place_du_panneau(ecran, zone, barre, 300.0, a_droite);
                assert!(ecran.contains_rect(p), "{p:?} pour {zone:?}");
                assert!(!p.intersects(barre), "{p:?} sous {barre:?}");
            }
        }
    }

    /// Les quatre sorties, au clavier.
    #[test]
    fn le_clavier_finit_la_session() {
        let finir = |geste: &dyn Fn(&mut Banc) -> Option<Issue>| geste(&mut annote());
        assert_eq!(
            finir(&|b| b.touche(Key::Enter, Modifiers::NONE)),
            Some(Issue::Copier)
        );
        assert_eq!(finir(&|b| b.passe(vec![Event::Copy])), Some(Issue::Copier));
        assert_eq!(
            finir(&|b| b.touche(Key::S, Modifiers::COMMAND)),
            Some(Issue::Ranger)
        );
        assert_eq!(
            finir(&|b| b.touche(Key::P, Modifiers::COMMAND)),
            Some(Issue::Epingler)
        );
        // Rien à perdre : Échap ferme, même si la zone a été retaillée.
        let mut banc = Banc::ouvrir(ZONE);
        banc.glisser(pos2(700.0, 450.0), pos2(750.0, 500.0));
        assert_ne!(banc.zone(), ZONE);
        assert_eq!(
            banc.touche(Key::Escape, Modifiers::NONE),
            Some(Issue::Abandonner)
        );
    }

    /// Les mêmes, à la souris : « Copier » au bout de la barre, et les trois boutons avant lui.
    #[test]
    fn les_boutons_finissent_la_session() {
        use flottant::{COTE, ECART};
        for (rang, issue) in [
            (3, Some(Issue::Epingler)),
            (2, Some(Issue::Ranger)),
            // Fermer pose la question : il y a une annotation.
            (1, None),
            (0, Some(Issue::Copier)),
        ] {
            let mut banc = annote();
            let y = panneaux(&banc)[0].center().y;
            let copier = banc.texte(tr().commun.copier).expect("« Copier » écrit");
            let x = if rang == 0 {
                copier.center().x
            } else {
                // Le bouton de « Copier » commence par son icône.
                let bord = copier.left() - 14.0 - flottant::ICONE;
                bord - rang as f32 * (COTE + ECART) + COTE / 2.0
            };
            assert_eq!(banc.cliquer(pos2(x, y)), issue, "{rang}");
            assert_eq!(banc.appli.attend_une_reponse(), issue.is_none(), "{rang}");
        }
    }

    /// Échap défait un pas à la fois, et ne jette pas une annotation sans le demander.
    #[test]
    fn echap_ne_jette_rien_sans_le_demander() {
        let mut banc = annote();
        banc.appli.choisir_outil(Outil::Selection);
        // Son bord : le rectangle n'est pas plein.
        banc.cliquer(pos2(TRACE.0.x, 300.0));
        assert_eq!(banc.edition().selection().len(), 1);
        assert_eq!(banc.touche(Key::Escape, Modifiers::NONE), None);
        assert!(banc.edition().selection().is_empty());
        assert!(!banc.appli.attend_une_reponse());
        assert_eq!(banc.touche(Key::Escape, Modifiers::NONE), None);
        assert!(banc.appli.attend_une_reponse(), "la question est posée");
        // La question tient le clavier : rien ne finit la session sans sa réponse.
        assert_eq!(banc.passe(vec![Event::Copy]), None);
        for _ in 0..4 {
            banc.passe(vec![]);
        }
        let non = banc
            .texte(tr().commun.ne_pas_enregistrer)
            .expect("la question est dessinée par egui");
        assert_eq!(banc.cliquer(non.center()), Some(Issue::Abandonner));
    }

    /// Enregistrer, à la question, range la capture et finit la session.
    #[test]
    fn enregistrer_a_la_question_range_la_capture() {
        let mut banc = annote();
        assert_eq!(banc.touche(Key::Escape, Modifiers::NONE), None);
        assert!(banc.appli.attend_une_reponse());
        for _ in 0..4 {
            banc.passe(vec![]);
        }
        let oui = banc.texte(tr().commun.enregistrer).unwrap();
        assert_eq!(banc.cliquer(oui.center()), Some(Issue::Ranger));
    }

    /// Pendant qu'on écrit, Entrée, la copie et les lettres vont au texte ; Échap le quitte,
    /// sans fermer la session.
    #[test]
    fn le_texte_en_cours_garde_le_clavier() {
        let mut banc = Banc::ouvrir(ZONE);
        banc.appli.choisir_outil(Outil::Texte);
        banc.cliquer(pos2(450.0, 300.0));
        banc.passe(vec![]);
        assert!(banc.edition().texte_en_cours().is_some());
        assert_eq!(banc.ecrire("rx"), None);
        assert_eq!(banc.passe(vec![Event::Copy]), None);
        assert_eq!(banc.appli.outil, Outil::Texte);
        assert_eq!(banc.touche(Key::Escape, Modifiers::NONE), None);
        assert!(!banc.appli.attend_une_reponse());
        assert!(banc.edition().texte_en_cours().is_none());
        assert!(banc.annotations().is_empty());
        // Entrée pose le texte ; la suivante finit la session.
        banc.cliquer(pos2(450.0, 300.0));
        banc.passe(vec![]);
        banc.ecrire("rx");
        assert_eq!(banc.touche(Key::Enter, Modifiers::NONE), None);
        assert_eq!(banc.annotations().len(), 1);
        assert_eq!(
            banc.touche(Key::Enter, Modifiers::NONE),
            Some(Issue::Copier)
        );
    }

    /// « Recadrer » n'a pas sa place ici : les poignées sont toujours là.
    #[test]
    fn la_touche_de_l_outil_recadrer_ne_fait_rien() {
        let mut banc = Banc::ouvrir(ZONE);
        banc.ecrire("r");
        banc.ecrire("x");
        assert_eq!(banc.appli.outil, Outil::Rectangle);
    }

    /// La fenêtre fermée par le système demande, elle aussi.
    #[test]
    fn fermer_la_fenetre_demande_s_il_y_a_a_perdre() {
        let fermer = |banc: &mut Banc| {
            let mut entree = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, ECRAN)),
                ..Default::default()
            };
            let vue = entree.viewports.entry(egui::ViewportId::ROOT).or_default();
            vue.events.push(egui::ViewportEvent::Close);
            let appli = &mut banc.appli;
            let mut issue = None;
            let mut sortie = banc.ctx.run_ui(entree, |ui| {
                issue = appli.afficher_sur_l_ecran(ui).or(issue)
            });
            sortie.textures_delta.clear();
            issue
        };
        assert_eq!(
            fermer(&mut Banc::ouvrir(ZONE)),
            Some(Issue::Abandonner),
            "rien à perdre"
        );
        let mut banc = annote();
        assert_eq!(fermer(&mut banc), None);
        assert!(banc.appli.attend_une_reponse());
    }

    /// Le détourage d'une fenêtre épouse ses coins : une zone retaillée ne le garde pas. Un
    /// cadre qu'on a choisi soi-même reste.
    #[test]
    fn le_detourage_d_une_fenetre_ne_suit_pas_une_zone_retaillee() {
        let detourage = crate::cadres::de_fenetre(10.0, 2.0);
        let mut banc = Banc::habille(ZONE, |_| Encadrement {
            cadre: Some(detourage.clone()),
            sans_detourage: Some(None),
        });
        let detachee = banc.appli.detacher().unwrap().0;
        assert_eq!(detachee.document.cadre, Some(detourage));
        banc.glisser(pos2(700.0, 450.0), pos2(750.0, 500.0));
        assert_ne!(banc.zone(), ZONE);
        assert_eq!(banc.appli.detacher().unwrap().0.document.cadre, None);
    }

    /// Un échec de la sortie se lit, et l'annotation est toujours là.
    #[test]
    fn un_echec_garde_la_session() {
        let mut banc = annote();
        assert_eq!(
            banc.touche(Key::Enter, Modifiers::NONE),
            Some(Issue::Copier)
        );
        banc.appli.relayer("le disque est plein", true);
        assert_eq!(banc.passe(vec![]), None, "elle ne se redemande pas seule");
        banc.passe(vec![]);
        assert!(banc.texte("le disque est plein").is_some());
        assert_eq!(banc.annotations().len(), 1);
    }
    #[test]
    fn la_palette_laterale_change_de_cote_sans_toucher_a_la_zone() {
        let zone = RectPx {
            x: 880,
            y: 0,
            largeur: 640,
            hauteur: 1398,
        };
        let mut banc = Banc::ouvrir(zone);
        for _ in 0..4 {
            banc.passe(vec![]);
        }
        let avant = banc.barre().unwrap();
        assert!(avant.left() > 760.0, "{avant:?}");
        assert!(avant.height() > avant.width());
        assert!(avant.bottom() <= ECRAN.y);
        assert!(banc.texte(tr().outils.fleche).is_some());
        let nom = banc.texte(tr().profils.complet).unwrap();
        banc.cliquer(pos2(nom.right() + 48.0, nom.center().y));
        for _ in 0..3 {
            banc.passe(vec![]);
        }
        let apres = banc.barre().unwrap();
        assert!(apres.right() < 440.0, "{apres:?}");
        assert_eq!(banc.zone(), zone);
        assert!(banc.annotations().is_empty());
        let bouton = banc.texte(tr().outils.texte).unwrap();
        banc.cliquer(bouton.center());
        assert_eq!(banc.appli.outil, Outil::Texte);
        assert_eq!(banc.barre().unwrap(), apres);
        let copier = banc.texte(tr().commun.copier).unwrap();
        assert_eq!(banc.cliquer(copier.center()), Some(Issue::Copier));
    }

    fn attendre_la_verification(banc: &mut Banc) {
        for _ in 0..800 {
            assert_eq!(banc.passe(vec![]), None);
            if banc.texte(tr().partage.conseils[4]).is_some() {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        panic!("le contrôle devait signaler le moteur absent");
    }

    #[test]
    fn confidentiel_attend_l_accord_et_n_autorise_qu_un_png_aplati() {
        let mut banc = annote();
        let d = std::env::temp_dir().join(format!("ccraft-confidentiel-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        banc.appli.configuration = Partage::depuis(Ok(d.join("reglages.json")));
        banc.appli.activer_le_profil(ccraft_coeur::CONFIDENTIEL);
        assert!(banc.appli.confidentielle());
        assert_eq!(banc.touche(Key::P, Modifiers::COMMAND), None);
        assert_eq!(banc.passe(vec![Event::Copy]), None);
        attendre_la_verification(&mut banc);
        assert_eq!(banc.touche(Key::Enter, Modifiers::NONE), None);
        assert_eq!(banc.touche(Key::Escape, Modifiers::NONE), None);
        assert!(banc.appli.apercu_partage.is_none());
        assert_eq!(banc.annotations().len(), 1);
        banc.appli.activer_le_profil(0);
        assert!(banc.appli.confidentielle());
        assert_eq!(banc.touche(Key::S, Modifiers::COMMAND), None);
        attendre_la_verification(&mut banc);
        let bouton = banc.texte(tr().partage.continuer).unwrap();
        assert_eq!(banc.cliquer(bouton.center()), None);
        assert_eq!(crate::dialogues::essai::ouverts().len(), 1);
        let fichier = d.join("sortie.png");
        crate::dialogues::essai::repondre(Some(&fichier));
        banc.passe(vec![]);
        let image = ccraft_coeur::decoder_png(&std::fs::read(&fichier).unwrap())
            .unwrap()
            .image;
        assert_eq!(
            (image.largeur(), image.hauteur()),
            (ZONE.largeur, ZONE.hauteur)
        );
        assert!(!image.octets().chunks_exact(4).any(|p| p == SECRET));
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 2);
        assert_eq!(banc.passe(vec![Event::Copy]), None);
        attendre_la_verification(&mut banc);
        let bouton = banc.texte(tr().partage.continuer).unwrap();
        assert_eq!(banc.cliquer(bouton.center()), Some(Issue::Abandonner));
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 2);
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// Les trois moments d'un détourage, par les gestes de l'écran figé.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Moment {
        Bouton,
        Trace,
        Dialogue,
    }

    /// Détoure ce que TRACE entoure et l'ajoute aux tampons ; `avant` agit juste avant chaque
    /// moment. S'arrête au premier refus. Rend ce que le dossier des tampons contient ensuite.
    fn detourer(
        banc: &mut Banc,
        dossier: &std::path::Path,
        mut avant: impl FnMut(&mut Banc, Moment),
    ) -> Vec<std::path::PathBuf> {
        let t = &tr().tampons;
        banc.appli.choisir_outil(Outil::Tampon);
        banc.passe(vec![]);
        banc.passe(vec![]);
        avant(banc, Moment::Bouton);
        let bouton = banc.texte(t.detourer).expect("le bouton du détourage");
        banc.cliquer(bouton.center());
        if banc.appli.reglages.detourer {
            avant(banc, Moment::Trace);
            banc.glisser(TRACE.0 - vec2(10.0, 10.0), TRACE.1 + vec2(10.0, 10.0));
            banc.passe(vec![]);
        }
        if banc.appli.detourage.is_some() {
            avant(banc, Moment::Dialogue);
            let ajouter = banc.texte(t.ajouter).expect("le bouton d'ajout");
            banc.cliquer(ajouter.center());
        }
        assert!(banc.appli.detourage.is_none() && !banc.appli.reglages.detourer);
        std::fs::read_dir(dossier)
            .into_iter()
            .flatten()
            .map(|e| e.unwrap().path())
            .collect()
    }

    /// Une session annotée, dont la configuration et les tampons vivent dans `dossier`.
    fn annote_dans(dossier: &std::path::Path) -> Banc {
        let _ = std::fs::remove_dir_all(dossier);
        std::fs::create_dir_all(dossier).unwrap();
        let mut banc = annote();
        banc.appli.configuration = Partage::depuis(Ok(dossier.join("reglages.json")));
        banc.appli.tampons = tampons::Tiroir::new(Ok(dossier.join("tampons")));
        banc.appli.tampons.sans_import();
        banc
    }

    /// Un tampon s'écrit sur le disque et y reste après la capture. En Confidentiel, rien ne
    /// s'y écrit, même revenu sur un autre profil ; ailleurs, le morceau tracé s'y range.
    #[test]
    fn le_detourage_n_ecrit_rien_de_confidentiel() {
        let d = std::env::temp_dir().join(format!("ccraft-tampon-prive-{}", std::process::id()));
        let tampons = d.join("tampons");
        let mut banc = annote_dans(&d);
        let ranges = detourer(&mut banc, &tampons, |_, _| {});
        assert_eq!(ranges.len(), 1, "le détourage ordinaire se range");
        let image = ccraft_coeur::decoder_png(&std::fs::read(&ranges[0]).unwrap())
            .unwrap()
            .image;
        // Le contour tracé, à deux pixels par point : pas un morceau voisin.
        let (l, h) = (image.largeur() as f32, image.hauteur() as f32);
        let trace = (TRACE.1 - TRACE.0) * 2.0;
        assert!((l - trace.x).abs() < 20.0 && (h - trace.y).abs() < 20.0);

        // Confidentielle avant le geste, pendant, ou dialogue ouvert : le profil peut changer
        // dans la fenêtre des réglages.
        for moment in [Moment::Bouton, Moment::Trace, Moment::Dialogue] {
            let mut banc = annote_dans(&d);
            let ranges = detourer(&mut banc, &tampons, |banc, m| {
                // Refusé au plus tôt : rien à régler dans un dialogue qui n'aboutira pas.
                assert!(m == moment || m != Moment::Dialogue, "{moment:?}");
                if m == moment {
                    banc.appli.activer_le_profil(ccraft_coeur::CONFIDENTIEL);
                    // Revenue sur un autre profil, la capture reste confidentielle.
                    banc.appli.activer_le_profil(0);
                    banc.appli.message = None;
                }
            });
            assert!(ranges.is_empty(), "{moment:?} : {ranges:?}");
            let dit = banc.appli.message.as_ref().expect("le refus se dit");
            assert!(dit.erreur, "{moment:?}");
            assert_eq!(dit.texte, tr().partage.tampon_confidentiel, "{moment:?}");
        }
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// Une illustration à revoir ne sort sous aucun profil : un tampon la ferait sortir, et n'en
    /// garderait rien.
    #[test]
    fn un_tampon_ne_se_detoure_pas_dans_une_illustration_a_revoir() {
        let d = std::env::temp_dir().join(format!("ccraft-tampon-revoir-{}", std::process::id()));
        let tampons = d.join("tampons");
        for moment in [Moment::Bouton, Moment::Trace, Moment::Dialogue] {
            let mut banc = annote_dans(&d);
            let ranges = detourer(&mut banc, &tampons, |banc, m| {
                assert!(m == moment || m != Moment::Dialogue, "{moment:?}");
                if m == moment {
                    let c = banc.appli.capture.as_mut().unwrap();
                    c.edition.illustrer(Some(Default::default()));
                    banc.appli.message = None;
                }
            });
            assert!(ranges.is_empty(), "{moment:?} : {ranges:?}");
            let dit = banc.appli.message.as_ref().expect("le refus se dit");
            assert_eq!(dit.texte, tr().illustration.revoir, "{moment:?}");
        }
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// Un profil qui bloque une alerte bloque aussi le tampon qui la porte, et le dit. Le
    /// dialogue du détourage vaut aperçu : une ouverture « toujours », sans blocage, n'empêche
    /// pas de ranger ce qu'on vient d'y accepter.
    #[test]
    fn un_profil_bloquant_refuse_le_tampon_qu_il_bloque_et_lui_seul() {
        let d = std::env::temp_dir().join(format!("ccraft-tampon-bloque-{}", std::process::id()));
        let tampons = d.join("tampons");
        for (lecture, ranges_attendus) in [(true, 0), (false, 1)] {
            let mut banc = annote_dans(&d);
            let mut c = ccraft_coeur::Configuration::default();
            let partage = &mut c.profils.liste[2].partage;
            partage.ouverture = ccraft_coeur::OuvertureApercu::Toujours;
            partage.lecture = lecture;
            banc.appli.configuration.appliquer(c).unwrap();
            let ranges = detourer(&mut banc, &tampons, |_, _| {});
            assert_eq!(ranges.len(), ranges_attendus, "lecture bloquée : {lecture}");
            let dit = banc.appli.message.as_ref().unwrap();
            assert_eq!(dit.erreur, lecture);
            assert_eq!(dit.texte == tr().partage.tampon_bloque, lecture);
        }
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn le_blocage_ocr_interdit_entree_et_copie_et_reagit_aux_reglages() {
        let mut banc = annote();
        let mut c = ccraft_coeur::Configuration::default();
        c.profils.liste[2].partage.lecture = true;
        banc.appli.configuration.appliquer(c.clone()).unwrap();
        assert_eq!(banc.touche(Key::Enter, Modifiers::NONE), None);
        attendre_la_verification(&mut banc);
        assert!(banc.texte(tr().partage.bloque).is_some());
        assert!(banc.texte(tr().partage.continuer).is_none());
        assert_eq!(banc.passe(vec![Event::Copy]), None);
        assert_eq!(banc.touche(Key::Enter, Modifiers::NONE), None);
        c.profils.liste[2].partage.lecture = false;
        banc.appli.configuration.appliquer(c).unwrap();
        attendre_la_verification(&mut banc);
        assert!(banc.texte(tr().partage.bloque).is_none());
        assert!(banc.texte(tr().partage.revoir).is_some());
        assert_eq!(banc.touche(Key::Escape, Modifiers::NONE), None);
        assert_eq!(banc.annotations().len(), 1);
    }

    /// Un rendu qui échoue se lit dans l'aperçu, ne laisse rien sortir, et rend l'annotation.
    #[test]
    fn un_rendu_qui_echoue_se_dit_et_ne_laisse_rien_sortir() {
        let mut banc = annote();
        // Une autre image que celle du document : le cœur refuse de rendre.
        let autre = ImageRvba::new(8, 8, [9, 9, 9, 255].repeat(64)).unwrap();
        let (_, autre) = ccraft_coeur::OrigineChargee::en_memoire("autre.png", Arc::new(autre));
        banc.appli.capture.as_mut().unwrap().ouvert.origine = Arc::new(autre);
        banc.appli
            .ouvrir_apercu(crate::appli::partage::But::Finir(Issue::Copier));
        let debut = (tr().editeur.rendu_echoue)("");
        let lu = |banc: &mut Banc| {
            banc.passe(vec![]);
            banc.formes
                .iter()
                .any(|f| matches!(f, egui::Shape::Text(t) if t.galley.text().starts_with(&debut)))
        };
        let depart = std::time::Instant::now();
        while !lu(&mut banc) {
            assert!(
                depart.elapsed() < Duration::from_secs(20),
                "l'échec doit se lire"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        // Le bouton qui valide reste là, éteint : un clic n'y fait rien.
        assert!(banc.texte(tr().partage.continuer).is_none());
        let valider = banc
            .texte(tr().partage.ranger_copier)
            .expect("le bouton éteint");
        assert_eq!(banc.cliquer(valider.center()), None);
        assert!(lu(&mut banc), "le clic ne ferme pas l'aperçu");
        assert_eq!(banc.touche(Key::Enter, Modifiers::NONE), None);
        assert_eq!(banc.passe(vec![Event::Copy]), None);
        assert!(lu(&mut banc), "l'aperçu reste ouvert sur l'échec");
        assert_eq!(banc.touche(Key::Escape, Modifiers::NONE), None);
        assert!(banc.appli.apercu_partage.is_none());
        assert_eq!(banc.annotations().len(), 1);
    }

    /// L'aperçu montre l'alerte du filigrane avant toute copie, avec ce qui la corrige.
    #[test]
    fn l_apercu_signale_un_filigrane_sur_une_seule_destination() {
        for a_l_enregistrement in [true, false] {
            let mut banc = annote();
            let mut c = ccraft_coeur::Configuration::default();
            c.filigrane.dessin.texte = "Essai".into();
            c.filigrane.a_la_copie = true;
            c.filigrane.a_l_enregistrement = a_l_enregistrement;
            banc.appli.configuration.appliquer(c).unwrap();
            banc.appli.ouvrir_apercu(crate::appli::partage::But::Apercu);
            attendre_la_verification(&mut banc);
            assert_eq!(
                banc.texte(tr().partage.conseils[2]).is_some(),
                !a_l_enregistrement
            );
        }
    }

    /// Un caractère qui se compose — touche morte, méthode de saisie — passe par la touche J
    /// sans être un J tapé : le profil ne bouge pas, et rien ne devient confidentiel.
    #[test]
    fn un_caractere_qui_se_compose_ne_change_pas_de_profil() {
        let dossier = std::env::temp_dir().join(format!("ccraft-compose-{}", std::process::id()));
        let mut banc = annote_dans(&dossier);
        // Relâchée à chaque fois : tenue, egui la dirait répétée, et le test passerait à vide.
        let j = |pressed| Event::Key {
            key: Key::J,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let depart = banc.appli.profils.actif;
        for compose in [
            egui::ImeEvent::Preedit {
                text: "^".into(),
                active_range_chars: None,
            },
            egui::ImeEvent::Commit("ĵ".into()),
        ]
        .map(Event::Ime)
        {
            assert_eq!(banc.passe(vec![compose, j(true)]), None);
            assert_eq!(banc.passe(vec![j(false)]), None);
            assert_eq!(banc.appli.profils.actif, depart);
            assert!(!banc.appli.confidentielle());
        }
        assert_eq!(banc.passe(vec![j(true)]), None);
        assert_ne!(banc.appli.profils.actif, depart, "seul, J change de profil");
        std::fs::remove_dir_all(&dossier).unwrap();
    }

    #[test]
    fn le_menu_des_profils_garde_entree_et_echap_et_j_boucle() {
        let mut banc = annote();
        let chemin =
            std::env::temp_dir().join(format!("ccraft-profils-ecran-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&chemin);
        banc.appli.configuration = Partage::depuis(Ok(chemin.clone()));
        let avant = banc.annotations().to_vec();
        let ouvrir = |b: &mut Banc| {
            for _ in 0..3 {
                b.passe(vec![]);
            }
            let nom = super::super::nom_du_profil(&b.appli.profils, b.appli.profils.actif);
            let r = b.texte(nom).unwrap();
            b.cliquer(r.center());
            b.passe(vec![]);
            assert!(egui::Popup::is_any_open(&b.ctx));
        };
        assert_eq!(banc.touche(Key::J, Modifiers::NONE), None);
        assert_eq!(banc.appli.profils.actif, ccraft_coeur::CONFIDENTIEL);
        assert_eq!(banc.touche(Key::J, Modifiers::NONE), None);
        assert_eq!(banc.appli.profils.actif, 0);
        ouvrir(&mut banc);
        banc.touche(Key::ArrowDown, Modifiers::NONE);
        assert_eq!(banc.touche(Key::Enter, Modifiers::NONE), None);
        assert_eq!(banc.appli.profils.actif, 1);
        ouvrir(&mut banc);
        banc.touche(Key::ArrowUp, Modifiers::NONE);
        assert_eq!(banc.touche(Key::Escape, Modifiers::NONE), None);
        assert_eq!(banc.appli.profils.actif, 1);
        banc.passe(vec![]);
        banc.touche(Key::J, Modifiers::SHIFT);
        assert_eq!(banc.appli.profils.actif, 0);
        banc.touche(Key::J, Modifiers::SHIFT);
        assert_eq!(banc.appli.profils.actif, ccraft_coeur::CONFIDENTIEL);
        banc.touche(Key::J, Modifiers::SHIFT);
        assert_eq!(banc.appli.profils.actif, 2);
        assert!(banc.appli.confidentielle());
        assert_eq!(banc.annotations(), avant);
        assert!(banc.edition().peut_annuler());
        assert_eq!(banc.zone(), ZONE);
        let _ = std::fs::remove_file(chemin);
    }
}
