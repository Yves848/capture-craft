//! Les décisions de parcours sont des corrections du brouillon, au même
//! titre que sa légende. Une comparaison ne suffit jamais à valider l'étape.
use super::*;
use crate::comparaison::{Comparaison, Source};
use ccraft_coeur::{
    ImageRvba,
    comparaison::Regle,
    decoder_png, empreinte_sha256,
    guide::{
        Guide,
        parcours::{Choix, Observation, Parcours, Probleme, Reference},
    },
};

#[derive(Default)]
pub(super) struct Auteur {
    rang: usize,
    langue: usize,
    examen: Option<Comparaison>,
    message: Option<String>,
    suggestion: Option<(Observation, String)>,
}

pub(super) fn rendu(dir: &Path, info: &ccraft_coeur::guide::Etape) -> Result<ImageRvba, String> {
    if info.masque_a_controler() {
        return Err(tr().lecture_guide.masques.into());
    }
    illustration(dir, info)
}
pub(super) fn illustration(
    dir: &Path,
    info: &ccraft_coeur::guide::Etape,
) -> Result<ImageRvba, String> {
    let erreur = tr().mode_operatoire.guide_invalide;
    let png = fs::read(dir.join(&info.id).join("rendu.png")).map_err(|_| erreur)?;
    if empreinte_sha256(&png) != info.capture.rendu {
        return Err(erreur.into());
    }
    decoder_png(&png)
        .map(|p| p.image)
        .map_err(|_| erreur.into())
}

pub(super) fn diagnostic(g: &Guide) -> Option<String> {
    let t = &tr().lecture_guide;
    let (rang, probleme) = g.verifier_parcours().err()?;
    let message = match probleme {
        Probleme::Destination => t.manque,
        Probleme::Boucle => t.impasse,
        Probleme::Reference => t.perime,
        Probleme::Inaccessible => t.inaccessible,
        Probleme::Libelle => t.doublon,
        Probleme::Zone => t.zone,
    };
    Some(format!(
        "{} {} · {message}",
        tr().mode_operatoire.etape,
        rang + 1
    ))
}

fn intitule(i: usize, e: &Etape) -> String {
    let label = if e.legende.trim().is_empty() {
        &e.nom
    } else {
        &e.legende
    };
    format!("{} · {}", i + 1, label.chars().take(40).collect::<String>())
}

pub(super) fn lien(
    ui: &mut egui::Ui,
    libelle: &str,
    choix: &mut Option<Reference>,
    etapes: &[Etape],
    rang: usize,
) {
    let t = &tr().lecture_guide;
    let nom = choix.as_ref().map_or_else(
        || t.aucune.to_owned(),
        |r| {
            etapes
                .iter()
                .enumerate()
                .find(|(_, e)| {
                    e.id == r.etape
                        && e.suivi
                            .as_ref()
                            .is_some_and(|s| s.info.capture.rendu == r.rendu)
                })
                .map_or_else(|| t.perime.to_owned(), |(i, e)| intitule(i, e))
        },
    );
    egui::ComboBox::from_id_salt(libelle)
        .selected_text(nom)
        .width(265.)
        .show_ui(ui, |ui| {
            ui.selectable_value(choix, None, t.aucune);
            for (i, e) in etapes.iter().enumerate() {
                if i != rang
                    && let Some(s) = &e.suivi
                    && s.incident.is_none()
                {
                    ui.selectable_value(choix, Some(Reference::de(&s.info)), intitule(i, e));
                }
            }
        });
}

fn branches(ui: &mut egui::Ui, p: &mut Parcours, etapes: &[Etape], rang: usize) {
    let t = &tr().lecture_guide;
    let mut geste = None;
    let n = p.choix.len();
    for (i, c) in p.choix.iter_mut().enumerate() {
        ui.push_id(i, |ui| {
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut c.libelle)
                        .hint_text(t.libelle)
                        .desired_width(190.),
                );
                ui.label(t.vers);
                let label = c.vers.as_ref().map_or_else(
                    || t.fin.into(),
                    |id| {
                        etapes
                            .iter()
                            .enumerate()
                            .find(|(_, e)| &e.id == id)
                            .map_or_else(|| t.manque.into(), |(i, e)| intitule(i, e))
                    },
                );
                egui::ComboBox::from_id_salt("vers")
                    .selected_text(label)
                    .width(200.)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut c.vers, None, t.fin);
                        for (i, e) in etapes.iter().enumerate() {
                            ui.selectable_value(&mut c.vers, Some(e.id.clone()), intitule(i, e));
                        }
                    });
                for (d, actif, label) in [
                    (-1, i > 0, tr().mode_operatoire.monter),
                    (1, i + 1 < n, tr().mode_operatoire.descendre),
                    (0, true, tr().mode_operatoire.retirer),
                ] {
                    if ui.add_enabled(actif, egui::Button::new(label)).clicked() {
                        geste = Some((i, d));
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(t.alternative);
                lien(ui, t.alternative, &mut c.image, etapes, rang);
            });
        });
    }
    match geste {
        Some((i, -1)) => p.choix.swap(i, i - 1),
        Some((i, 1)) => p.choix.swap(i, i + 1),
        Some((i, _)) => {
            p.choix.remove(i);
        }
        None => {}
    }
    if ui.button(t.choix).clicked() {
        p.choix.push(Choix::default());
    }
}

fn reconnaitre(image: &ImageRvba, c: &Partage) -> Option<(Observation, String)> {
    let t = &tr().lecture_guide;
    let lignes = crate::lecture::lire_les_mots(image, c.langue_du_texte().as_deref()).ok()?;
    let mut reconnues = lignes.iter().filter_map(|l| {
        let s = l.texte.trim().trim_end_matches(['.', '…']).to_lowercase();
        [
            (t.pret, Observation::Reponse),
            (t.refus, Observation::Erreur),
            (t.charge, Observation::EnCours),
        ]
        .into_iter()
        .find(|(nom, _)| s == nom.to_lowercase())
        .map(|(nom, etat)| (etat, nom.to_owned()))
    });
    let r = reconnues.next()?;
    reconnues.next().is_none().then_some(r)
}

impl Auteur {
    fn panneau(
        &mut self,
        ui: &mut egui::Ui,
        d: &mut Dialogue,
        c: &Partage,
    ) -> Result<bool, String> {
        let t = &tr().lecture_guide;
        let m = &tr().mode_operatoire;
        let mut fermer = false;
        if let Some(examen) = &mut self.examen {
            let mut sortir = false;
            if let Some(zones) = examen.zones_du_guide() {
                let strictes: Vec<_> = zones.iter().filter(|z| z.regle == Regle::Stricte).collect();
                if strictes.len() > 1 {
                    ui.colored_label(apparence::jetons().erreur, t.zone);
                } else if ui.button(t.conserver).clicked() {
                    let mut p = d.etapes[self.rang].parcours.clone();
                    p.zone = strictes.first().map(|z| z.cadre);
                    p.ignorer = zones
                        .iter()
                        .filter(|z| z.regle == Regle::Ignoree)
                        .map(|z| z.cadre)
                        .collect();
                    d.etapes[self.rang].modifier_parcours(p);
                    sortir = true;
                }
            }
            if sortir || !examen.afficher(ui, c) {
                self.examen = None;
            }
            return Ok(false);
        }
        let etapes = &d.etapes;
        ui.horizontal_wrapped(|ui| {
            ui.heading(t.titre);
            let ancien = self.rang;
            egui::ComboBox::from_id_salt("choix-parcours")
                .selected_text(intitule(self.rang, &etapes[self.rang]))
                .width(244.)
                .show_ui(ui, |ui| {
                    for (i, e) in etapes.iter().enumerate() {
                        ui.selectable_value(&mut self.rang, i, intitule(i, e));
                    }
                });
            if ancien != self.rang {
                self.message = None;
                self.suggestion = None;
            }
            if ui.button(m.termine).clicked() {
                fermer = true;
            }
        });
        if let Some(g) = d.proposition()
            && let Some(erreur) = diagnostic(&g)
        {
            ui.colored_label(apparence::jetons().erreur, erreur);
        }
        if let Some(message) = &self.message {
            ui.label(message);
        }
        let e = &etapes[self.rang];
        let mut p = e.parcours.clone();
        ui.separator();
        ui.strong(&e.legende);
        super::langues::editer(ui, etapes, self.rang, &mut p, &mut self.langue);
        ui.checkbox(&mut p.facultative, t.facultative);
        ui.horizontal_wrapped(|ui| {
            ui.label(t.image);
            let avant = p.image.clone();
            lien(ui, t.image, &mut p.image, etapes, self.rang);
            if p.image != avant {
                self.suggestion = None;
                self.message = None;
                p.observation = Observation::Inconnue;
                p.zone = None;
                p.ignorer.clear();
            }
            if (p.zone.is_some() || !p.ignorer.is_empty()) && ui.button(t.retirer).clicked() {
                p.zone = None;
                p.ignorer.clear();
            }
        });
        if let (Some(r), Some(v), Some(s)) = (&p.image, &d.atelier.version, &e.suivi) {
            let mut comparer = false;
            let mut chercher = false;
            ui.horizontal_wrapped(|ui| {
                comparer = ui.button(t.comparer).clicked();
                chercher = ui.button(t.lecture).clicked();
            });
            if chercher || comparer {
                let b = etapes
                    .iter()
                    .find(|e| e.id == r.etape)
                    .and_then(|e| e.suivi.as_ref())
                    .filter(|s| s.incident.is_none() && s.info.capture.rendu == r.rendu)
                    .ok_or(t.perime)?;
                let resultat = rendu(&v.dossier, &b.info)?;
                if chercher {
                    self.suggestion = reconnaitre(&resultat, c);
                    self.message = self.suggestion.is_none().then(|| t.aucun.into());
                } else {
                    let a = Source::nouvelle(rendu(&v.dossier, &s.info)?, s.info.nom.clone(), None);
                    let b = Source::nouvelle(resultat, b.info.nom.clone(), None);
                    let mut examen = Comparaison::nouvelle(a, b, c);
                    examen.regler_pour_le_guide(p.regles());
                    self.examen = Some(examen);
                }
            }
        }
        ui.weak(t.controle);
        if let Some((etat, texte)) = &self.suggestion {
            let mut terminer = false;
            ui.horizontal(|ui| {
                if ui.button(texte).clicked() {
                    p.observation = *etat;
                    if *etat == Observation::Erreur {
                        p.depannage = texte.clone();
                    } else {
                        p.resultat = texte.clone();
                    }
                    terminer = true;
                }
                if ui.button(m.refuser).clicked() {
                    terminer = true;
                }
            });
            if terminer {
                self.suggestion = None;
            }
        }
        ui.horizontal_wrapped(|ui| {
            for (etat, nom) in [
                (Observation::Inconnue, t.inconnue),
                (Observation::EnCours, t.attente),
                (Observation::Reponse, t.reponse),
                (Observation::Erreur, t.erreur),
            ] {
                let j = apparence::jetons();
                let actif = p.observation == etat;
                if ui
                    .add(
                        egui::Button::new(RichText::new(nom).color(if actif {
                            j.sur_accent
                        } else {
                            j.texte
                        }))
                        .fill(if actif { j.accent } else { j.chrome }),
                    )
                    .clicked()
                {
                    p.observation = etat;
                }
            }
        });
        for (titre, texte) in [
            (t.resultat, &mut p.resultat),
            (t.depannage, &mut p.depannage),
        ] {
            let j = apparence::jetons();
            ui.add_space(6.);
            ui.strong(titre);
            ui.add(
                egui::TextEdit::multiline(texte)
                    .frame(
                        egui::Frame::new()
                            .fill(j.champ)
                            .stroke(Stroke::new(1., j.bord_champ))
                            .corner_radius(6)
                            .inner_margin(8.),
                    )
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );
        }
        branches(ui, &mut p, etapes, self.rang);
        d.etapes[self.rang].modifier_parcours(p);
        Ok(fermer)
    }
}
impl Etape {
    fn modifier_parcours(&mut self, p: Parcours) {
        if p != self.parcours {
            self.parcours = p;
            if let Some(s) = &mut self.suivi {
                s.info.parcours = self.parcours.clone();
                s.info.rouvrir();
            }
        }
    }
}

impl Dialogue {
    pub(super) fn suivre_parcours(&mut self, ctx: &egui::Context, c: &Partage) -> bool {
        let Some(mut auteur) = self.atelier.parcours.take() else {
            return false;
        };
        if self.atelier.prive || self.etapes.is_empty() {
            return false;
        }
        let mut fermer = false;
        egui::Modal::new(Id::unique("ecrire-parcours")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 72.).clamp(320., 940.));
            let h = (ctx.content_rect().height() - 80.).max(200.);
            ui.set_height(h);
            ui.spacing_mut().item_spacing = Vec2::new(8., 7.);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .max_height(h)
                .show(ui, |ui| match auteur.panneau(ui, self, c) {
                    Ok(f) => fermer = f,
                    Err(e) => auteur.message = Some(e),
                });
        });
        if !fermer {
            self.atelier.parcours = Some(auteur);
        }
        true
    }
}
