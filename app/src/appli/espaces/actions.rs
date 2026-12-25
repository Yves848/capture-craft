//! Même exécution depuis la palette et depuis les panneaux. Le partage reste
//! toujours soumis à la vérification du profil et de la capture.
use super::*;
use ccraft_coeur::classement::normaliser;

#[derive(Default)]
pub(super) struct Palette {
    requete: String,
    rang: usize,
    focus: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Action {
    Ouvrir,
    Sortie(usize),
    Copier,
    Exporter,
    Personnaliser,
    Annuler,
    Retablir,
    Selectionner,
    Supprimer,
    Outil(Outil),
    Panneau(Panneau),
    Espace(Espace),
    Reinitialiser,
    Concentration,
    Masques,
    Ajuster,
    Reel,
    Plus,
    Moins,
    Groupe(bool),
    Plan(Plan),
    Aligner(usize),
    Repartir(usize),
}
struct Ligne {
    action: Action,
    titre: String,
    touche: String,
    permis: bool,
}
fn correspond(nom: &str, q: &str) -> bool {
    let n = normaliser(nom);
    q.split_whitespace().all(|mot| n.contains(mot))
}
impl Appli {
    pub(super) fn autorise(&self, a: Action) -> bool {
        use Action::*;
        let edition = self.capture.as_ref().map(|c| &c.edition);
        match a {
            Ouvrir | Panneau(_) | Espace(_) | Reinitialiser | Concentration | Personnaliser => true,
            Annuler => edition.is_some_and(Edition::peut_annuler),
            Retablir => edition.is_some_and(Edition::peut_retablir),
            Selectionner => edition.is_some_and(|e| {
                e.document()
                    .annotations
                    .iter()
                    .enumerate()
                    .any(|(i, a)| e.disponible(i) && !a.est_un_masque())
            }),
            Supprimer | Aligner(_) => edition.is_some_and(Edition::peut_organiser),
            Plan(p) => edition.is_some_and(|e| e.peut_ordonner(p)),
            Repartir(_) => edition.is_some_and(|e| {
                let min = if self.disposition.ecart == 0
                    && self.disposition.reference == Reference::Selection
                {
                    3
                } else {
                    2
                };
                e.peut_organiser()
                    && crate::mise_en_page::boites(e.document(), e.selection()).len() >= min
            }),
            Groupe(oui) => edition.is_some_and(|e| {
                if !e.peut_organiser() || e.selection().len() < 2 {
                    return false;
                }
                let mut ids = e
                    .selection()
                    .iter()
                    .map(|i| e.document().objets.get(i).and_then(|v| v.groupe));
                let premier = ids.next().flatten();
                if oui {
                    premier.is_none() || ids.any(|g| g != premier)
                } else {
                    premier.is_some() || ids.any(|g| g.is_some())
                }
            }),
            Masques => edition.is_some_and(|e| {
                e.document()
                    .annotations
                    .iter()
                    .any(Annotation::est_un_masque)
            }),
            Sortie(17) => true,
            _ => edition.is_some(),
        }
    }

    fn lignes(&self, ctx: &egui::Context, q: &str) -> Vec<Ligne> {
        let t = &tr().espaces;
        let mut resultats = vec![];
        let q = normaliser(q);
        let mut ajouter = |action, titre: String, touche: String| {
            if correspond(&titre, &q) {
                resultats.push(Ligne {
                    action,
                    titre,
                    touche,
                    permis: self.autorise(action),
                });
            }
        };
        let cmd = |k| ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, k));
        let modifie = |k| {
            ctx.format_shortcut(&KeyboardShortcut::new(
                Modifiers::COMMAND | Modifiers::SHIFT,
                k,
            ))
        };
        for (a, nom, touche) in [
            (Action::Sortie(2), t.apercu, modifie(Key::P)),
            (
                Action::Masques,
                if self.poste.reperer {
                    t.repere
                } else {
                    t.reperer
                },
                String::new(),
            ),
            (
                Action::Concentration,
                if self.poste.concentration {
                    t.sortir
                } else {
                    t.concentration
                },
                "F10".into(),
            ),
            (Action::Ajuster, t.ajuster, String::new()),
            (Action::Reel, t.reel, String::new()),
            (Action::Plus, t.zoomer, cmd(Key::Plus)),
            (Action::Moins, t.dezoomer, cmd(Key::Minus)),
            (Action::Ouvrir, t.ouvrir, cmd(Key::O)),
            (Action::Sortie(0), tr().commun.enregistrer, cmd(Key::S)),
            (Action::Exporter, t.exporter, cmd(Key::E)),
            (Action::Copier, t.copier, cmd(Key::C)),
            (Action::Annuler, t.annuler, cmd(Key::Z)),
            (Action::Retablir, t.retablir, modifie(Key::Z)),
            (Action::Selectionner, t.tout, String::new()),
            (Action::Supprimer, t.supprimer, String::new()),
            (Action::Groupe(true), t.grouper, String::new()),
            (Action::Groupe(false), t.dissocier, String::new()),
            (Action::Plan(Plan::Monter), t.monter, String::new()),
            (Action::Plan(Plan::Descendre), t.descendre, String::new()),
            (Action::Plan(Plan::Premier), t.premier, String::new()),
            (Action::Plan(Plan::Dernier), t.dernier, String::new()),
            (Action::Repartir(0), t.horizontal, String::new()),
            (Action::Repartir(1), t.vertical, String::new()),
            (Action::Personnaliser, t.modifier_profil, String::new()),
            (Action::Reinitialiser, t.reinitialiser, String::new()),
        ] {
            ajouter(a, nom.into(), touche);
        }
        for (i, n) in [t.gauche, t.milieu, t.droite, t.haut, t.centre, t.bas]
            .into_iter()
            .enumerate()
        {
            ajouter(
                Action::Aligner(i),
                format!("{} · {n}", t.aligner),
                String::new(),
            );
        }
        for (index, nom) in [
            (3, tr().comparaison.autre),
            (4, tr().comparaison.coller),
            (5, tr().comparaison.reprendre),
            (6, tr().actualisation.actualiser),
            (7, tr().illustration.titre),
            (8, tr().maquette.titre),
            (9, tr().defilement.pages),
            (10, tr().mesures.titre),
            (11, t.presentation),
            (12, tr().extraction.titre),
            (13, tr().recette.titre),
            (14, tr().synthese.titre),
            (15, tr().relecture.titre),
            (16, tr().diffusion.titre),
            (17, tr().montage.titre),
        ] {
            ajouter(Action::Sortie(index), nom.into(), String::new());
        }
        for p in Panneau::TOUS {
            let touche = if p == Panneau::Bibliotheque {
                cmd(Key::B)
            } else {
                String::new()
            };
            ajouter(
                Action::Panneau(p),
                format!("{} · {}", t.navigation, p.nom()),
                touche,
            );
        }
        for e in Espace::TOUS {
            ajouter(
                Action::Espace(e),
                format!("{} · {}", t.titre, e.nom()),
                String::new(),
            );
        }
        for o in Outil::TOUS {
            ajouter(
                Action::Outil(o),
                format!("{} · {}", tr().menus.outil, nom_outil(o)),
                o.touche().to_ascii_uppercase().to_string(),
            );
        }
        resultats.sort_by_key(|l| !l.permis);
        resultats
    }

    pub(super) fn executer_action(&mut self, a: Action, ctx: &egui::Context) {
        if !self.autorise(a) {
            return;
        }
        let clic = |cle, index| Evenement::Clic { cle, index };
        match a {
            Action::Espace(e) => self.espace(e, ctx),
            Action::Panneau(p) => self.basculer_panneau(p, ctx),
            Action::Reinitialiser => {
                self.poste.memoire.ecran.reinitialiser();
                self.poste.revision += 1;
                self.ecrire_plan(ctx);
            }
            Action::Concentration => self.concentrer(),
            Action::Masques => self.poste.reperer = !self.poste.reperer,
            Action::Ouvrir => self.dialogue_ouvrir(),
            Action::Outil(o) => self.choisir_outil(o),
            Action::Copier => {
                self.copier(ctx);
            }
            Action::Exporter => self.exporter(),
            Action::Sortie(i) => self.appliquer_un(ctx, clic(AUTRES_SORTIES, i)),
            Action::Personnaliser => self.personnaliser(),
            Action::Annuler => self.annuler(),
            Action::Retablir => self.retablir(),
            Action::Supprimer => self.supprimer(),
            Action::Aligner(i) => self.appliquer_un(ctx, clic(ALIGNER, i)),
            Action::Repartir(i) => self.appliquer_un(ctx, clic(REPARTIR, i)),
            Action::Selectionner => {
                self.choisir_outil(Outil::Selection);
                if let Some(c) = &mut self.capture {
                    c.edition.choisir_objets();
                }
            }
            reste => {
                if let Some(c) = &mut self.capture {
                    match reste {
                        Action::Groupe(v) => {
                            c.edition.grouper(v);
                        }
                        Action::Plan(p) => {
                            c.edition.ordonner(p);
                        }
                        Action::Ajuster => c.commandes.push(Commande::Ajuster),
                        Action::Reel => c.commandes.push(Commande::CentPourCent),
                        Action::Plus => c.commandes.push(Commande::Plus),
                        Action::Moins => c.commandes.push(Commande::Moins),
                        _ => unreachable!(),
                    }
                }
            }
        }
        ctx.request_repaint();
    }

    pub(super) fn palette_actions(&mut self, ctx: &egui::Context) {
        let Some(mut palette) = self.poste.palette.take() else {
            return;
        };
        let j = apparence::jetons();
        let t = &tr().espaces;
        let mut action = None;
        let (haut, bas, entree, echap) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::ArrowUp),
                i.consume_key(Modifiers::NONE, Key::ArrowDown),
                i.consume_key(Modifiers::NONE, Key::Enter),
                i.consume_key(Modifiers::NONE, Key::Escape),
            )
        });
        let modal = egui::Modal::new(Id::unique("actions-editeur"))
            .frame(
                Frame::new()
                    .fill(j.chrome)
                    .corner_radius(12)
                    .stroke(Stroke::new(1., j.bord))
                    .inner_margin(14),
            )
            .show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 60.).clamp(220., 515.));
                ui.spacing_mut().interact_size.y = 30.;
                let champ = ui.add(
                    TextEdit::singleline(&mut palette.requete)
                        .id_salt("action-cherchee")
                        .hint_text(t.chercher)
                        .desired_width(f32::INFINITY)
                        .char_limit(90),
                );
                if !palette.focus {
                    champ.request_focus();
                    palette.focus = true;
                }
                let lignes = self.lignes(ctx, &palette.requete);
                if champ.changed() {
                    palette.rang = 0;
                }
                if !lignes.is_empty() {
                    let n = lignes.len();
                    if haut {
                        palette.rang = (palette.rang + n - 1) % n;
                    }
                    if bas {
                        palette.rang = (palette.rang + 1) % n;
                    }
                    palette.rang = palette.rang.min(n - 1);
                    if entree && lignes[palette.rang].permis {
                        action = Some(lignes[palette.rang].action);
                    }
                } else {
                    ui.weak(t.aucun);
                }
                ui.add_space(6.);
                egui::ScrollArea::vertical()
                    .max_height((ctx.content_rect().height() - 176.).clamp(92., 358.))
                    .show(ui, |ui| {
                        for (i, l) in lignes.iter().enumerate() {
                            let r = ui
                                .add_enabled(
                                    l.permis,
                                    egui::Button::selectable(i == palette.rang, libelle(&l.titre))
                                        .right_text(&l.touche)
                                        .min_size(Vec2::new(ui.available_width(), 31.))
                                        .wrap_mode(egui::TextWrapMode::Truncate),
                                )
                                .on_disabled_hover_text(t.indisponible);
                            if i == palette.rang && (haut || bas || champ.changed()) {
                                r.scroll_to_me(None);
                            }
                            if r.clicked() {
                                action = Some(l.action);
                            }
                        }
                    });
                ui.separator();
                ui.weak(t.clavier);
            });
        if echap || modal.backdrop_response.clicked() {
            return;
        }
        if let Some(a) = action {
            self.executer_action(a, ctx);
        } else {
            self.poste.palette = Some(palette);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::appli::tests::{annoter, sans_configuration};

    #[test]
    fn palette_filtre_les_accents_et_ne_lance_pas_une_commande_indisponible() {
        assert!(correspond(
            "Répartir à l’horizontale",
            &normaliser("HORIZ repartir")
        ));
        assert!(correspond("Répartir", "repartir"));
        assert!(!correspond("Répartir", "repartir ici"));
        let ctx = egui::Context::default();
        let mut a = Appli::new(
            &ctx,
            None,
            Err("sans bibliothèque".into()),
            sans_configuration(),
        );
        // Sur Mac, le formatage de ⌘ vérifie sa présence dans la police.
        // Comme dans l’éditeur, construire la liste pendant une passe egui.
        let mut lignes = Vec::new();
        let mut sortie = ctx.run_ui(Default::default(), |ui| {
            lignes = a.lignes(ui.ctx(), "");
        });
        sortie.textures_delta.clear();
        assert!(
            lignes
                .iter()
                .any(|l| l.action == Action::Copier && !l.permis)
        );
        assert_eq!(
            lignes
                .iter()
                .filter(|l| matches!(l.action, Action::Espace(_)) && l.permis)
                .count(),
            6
        );
        for action in [
            Action::Copier,
            Action::Exporter,
            Action::Supprimer,
            Action::Masques,
        ] {
            assert!(!a.autorise(action));
            a.executer_action(action, &ctx);
        }
        assert!(!a.dialogue_ouvert() && !a.poste.reperer);
    }

    #[test]
    fn espaces_et_concentration_preservent_capture_privee_selection_zoom_et_historique() {
        let ctx = egui::Context::default();
        let mut a = Appli::new(
            &ctx,
            None,
            Err("sans bibliothèque".into()),
            sans_configuration(),
        );
        let image =
            ccraft_coeur::ImageRvba::new(40, 30, [25, 30, 40, 255].repeat(40 * 30)).unwrap();
        a.charger(Source::Image(image));
        annoter(&mut a);
        let c = a.capture.as_mut().unwrap();
        c.confidentielle = true;
        c.edition.selectionner(Some(0));
        c.vue.commander(
            Commande::Plus,
            &crate::vue::Geometrie {
                zone: Rect::from_min_size(egui::Pos2::ZERO, Vec2::splat(500.)),
                taille: Vec2::splat(800.),
                origine: Vec2::ZERO,
                ppp: 2.,
            },
        );
        let (source, vue) = (c.edition.document().clone(), c.vue);
        assert_ne!(vue, Vue::default());
        for e in Espace::TOUS {
            a.executer_action(Action::Espace(e), &ctx);
            assert!(a.confidentielle());
            assert_eq!(a.plan(), DispositionEspace::initiale(e));
            a.executer_action(Action::Panneau(Panneau::Objets), &ctx);
            let change = a.plan();
            a.executer_action(Action::Concentration, &ctx);
            assert!(a.poste.concentration);
            a.capture.as_mut().unwrap().vue = Vue::default();
            a.executer_action(Action::Concentration, &ctx);
            let c = a.capture.as_ref().unwrap();
            assert_eq!(c.vue, vue);
            assert_eq!(c.edition.selection(), [0]);
            assert_eq!(c.edition.document(), &source);
            assert_eq!(a.plan(), change);
            a.executer_action(Action::Reinitialiser, &ctx);
            assert_eq!(a.plan(), DispositionEspace::initiale(e));
        }
        a.executer_action(Action::Annuler, &ctx);
        assert!(
            a.capture
                .as_ref()
                .unwrap()
                .edition
                .document()
                .annotations
                .is_empty()
        );
        a.executer_action(Action::Retablir, &ctx);
        assert_eq!(a.capture.as_ref().unwrap().edition.document(), &source);
    }
}
