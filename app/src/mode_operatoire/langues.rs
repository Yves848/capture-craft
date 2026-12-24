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
    // Dit ce qui se lit encore sur l'image de l'étape donnée.
    restants: &mut dyn FnMut(&mut egui::Ui, &ccraft_coeur::guide::Etape),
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
                    None => "+",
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
            // L'image que verra cette langue : la sienne, sinon celle de l'étape.
            let image = match &v.illustration {
                None => Some(&s.info),
                Some(r) => (etapes.iter())
                    .filter_map(|e| e.suivi.as_ref())
                    .map(|s| &s.info)
                    .find(|i| i.id == r.etape && i.capture.rendu == r.rendu),
            };
            if let Some(image) = image {
                restants(ui, image);
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// L'état de chaque langue tient dans un signe : la police doit l'avoir, sinon « à
    /// traduire » n'est plus qu'un carré vide.
    #[test]
    fn l_etat_de_chaque_langue_se_montre_par_un_signe_de_la_police() {
        fn lire(forme: &egui::Shape, vers: &mut Vec<String>) {
            match forme {
                egui::Shape::Text(t) => vers.push(t.galley.text().to_owned()),
                egui::Shape::Vec(formes) => formes.iter().for_each(|f| lire(f, vers)),
                _ => {}
            }
        }
        let info: ccraft_coeur::guide::Etape = serde_json::from_value(serde_json::json!({
            "id": "a", "nom": "a", "legende": "", "source": "@revision",
            "capture": { "origine": "", "document": null, "rendu": "", "masques": 0 },
            "etat": "a_revoir", "approbation": null, "masque_verifie": null,
            "conflit": false, "ajout": null, "zone": null
        }))
        .unwrap();
        let fiche = versions::representation(Path::new(""), "a", true, None);
        let mut etape = Etape::nouvelle(fiche, "a".into());
        etape.suivi = Some(versions::Suivi {
            info,
            incident: None,
            numerotee: false,
        });
        let mut parcours = Parcours::default();
        parcours
            .traductions
            .insert(LANGUES[0].into(), Default::default());

        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let mut index = 1;
        let mut vus = vec![];
        // Le titre s'ouvre au clic : une passe pour le trouver, trois pour le presser.
        let mut clic = None;
        for passe in 0..12 {
            let evenements = match (passe, clic) {
                (1, Some(p)) => vec![egui::Event::PointerMoved(p)],
                (2 | 3, Some(pos)) => vec![egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: passe == 2,
                    modifiers: Default::default(),
                }],
                _ => vec![],
            };
            let entree = egui::RawInput {
                time: Some(f64::from(passe) * 0.2),
                events: evenements,
                ..Default::default()
            };
            let mut sortie = ctx.run_ui(entree, |ui| {
                let debut = ui.next_widget_position();
                editer(
                    ui,
                    std::slice::from_ref(&etape),
                    0,
                    &mut parcours,
                    &mut index,
                    &mut |_, _| {},
                );
                clic.get_or_insert(debut + egui::Vec2::new(40., 10.));
            });
            sortie.textures_delta.clear();
            vus.clear();
            for f in &sortie.shapes {
                lire(&f.shape, &mut vus);
            }
        }
        let police = egui::FontId::proportional(14.);
        for code in LANGUES {
            let code = code.to_uppercase();
            let bouton = vus.iter().find(|v| v.starts_with(&format!("{code} ")));
            let bouton = bouton.unwrap_or_else(|| panic!("{code} manque : {vus:?}"));
            let absents: String = bouton
                .chars()
                .filter(|c| !ctx.fonts_mut(|f| f.has_glyph(&police, *c)))
                .collect();
            assert_eq!(absents, "", "{bouton}");
        }
    }
}
