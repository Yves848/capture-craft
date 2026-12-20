//! L'auteur choisit les textes et l'image. Le sélecteur d'export n'affecte
//! jamais la langue de Capture-Craft, les fichiers de travail ou le lecteur.
use super::*;
use ccraft_coeur::guide::{langues::LANGUES, parcours::Parcours};

pub(super) fn editer(
    ui: &mut egui::Ui,
    etapes: &[Etape],
    rang: usize,
    p: &mut Parcours,
    index: &mut usize,
) {
    let t = &tr().lecture_guide;
    let e = &etapes[rang];
    let j = apparence::jetons();
    ui.collapsing(t.langues, |ui| {
        let Some(s) = &e.suivi else {
            ui.label(t.brouillon);
            return;
        };
        let mut info = s.info.clone();
        info.legende = e.legende.clone();
        info.parcours = p.clone();
        ui.horizontal_wrapped(|ui| {
            ui.strong(t.redaction);
            for (i, code) in LANGUES.iter().enumerate() {
                let indicateur = match p.traductions.get(*code) {
                    None => "＋",
                    Some(v) if v.valide(code, &info) => "✓",
                    _ => "○",
                };
                ui.selectable_value(index, i, format!("{} {indicateur}", code.to_uppercase()));
            }
        });
        let code = LANGUES[*index];
        if !p.traductions.contains_key(code) {
            if ui.button(t.traduire).clicked() {
                p.traductions.insert(code.to_owned(), Default::default());
            }
            return;
        }
        let v = p.traductions.get_mut(code).unwrap();
        ui.push_id((rang, code), |ui| {
            ui.label(t.neutre);
            ui.horizontal_wrapped(|ui| {
                ui.label(t.autre_image);
                super::parcours::lien(ui, t.autre_image, &mut v.illustration, etapes, rang);
            });
            for (nom, champ) in [
                (t.interface, &mut v.application),
                (t.instruction, &mut v.consigne),
                (t.sous_titre, &mut v.legende),
                (t.alternative_traduction, &mut v.description),
                (t.resultat, &mut v.resultat),
                (t.depannage, &mut v.depannage),
            ] {
                if (nom == t.resultat && p.resultat.is_empty())
                    || (nom == t.depannage && p.depannage.is_empty())
                {
                    continue;
                }
                ui.label(nom);
                ui.add(
                    egui::TextEdit::multiline(champ)
                        .desired_rows(1)
                        .desired_width(f32::INFINITY),
                );
            }
            v.choix.resize(p.choix.len(), String::new());
            for (choix, nom) in p.choix.iter().zip(&mut v.choix) {
                ui.label(&choix.libelle);
                ui.add(egui::TextEdit::singleline(nom).desired_width(f32::INFINITY));
            }
            if v.sensible() {
                ui.colored_label(j.erreur, t.sensible);
            } else if v.valide(code, &info) {
                ui.strong(t.relu);
            } else {
                ui.label(t.revoir);
                if ui.button(t.confirmer_traduction).clicked() {
                    v.valider(code, &info);
                }
            }
        });
        if ui.button(t.enlever).clicked() {
            p.traductions.remove(code);
        }
    });
}
impl Dialogue {
    pub(super) fn choisir_langue(&mut self, ui: &mut egui::Ui) {
        if !self
            .etapes
            .iter()
            .any(|e| !e.parcours.traductions.is_empty())
        {
            self.atelier.langue = None;
            return;
        }
        let t = &tr().lecture_guide;
        let g = self.proposition();
        ui.horizontal_wrapped(|ui| {
            ui.strong(t.choisir_langue);
            ui.selectable_value(
                &mut self.atelier.langue,
                Some("original".into()),
                t.originale,
            );
            for code in LANGUES {
                let ok = g.as_ref().is_some_and(|g| g.lecture(Some(code)).is_some());
                ui.add_enabled_ui(ok, |ui| {
                    ui.selectable_value(
                        &mut self.atelier.langue,
                        Some(code.into()),
                        code.to_uppercase(),
                    );
                });
            }
        });
        if !g.is_some_and(|g| g.lecture(self.atelier.langue.as_deref()).is_some()) {
            ui.label(t.manque_traduction);
        }
    }
    pub(super) fn export_pret(&self) -> bool {
        self.version_prete()
            && self.atelier.version.as_ref().is_none_or(|v| {
                !v.guide.multilingue() || v.guide.lecture(self.atelier.langue.as_deref()).is_some()
            })
    }
}
