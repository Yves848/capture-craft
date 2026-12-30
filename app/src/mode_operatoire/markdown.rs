//! L'auteur rapproche une copie de lecture de la révision ouverte. Le
//! fichier choisi reste en lecture seule et son empreinte suit les décisions.
use super::*;
use crate::dialogues::{self, Demande, Place};
use ccraft_coeur::{
    empreinte_sha256,
    guide::{Guide, fusion::Fusion},
};

pub(super) fn intact(guide: &Guide) -> bool {
    guide
        .fusion
        .as_ref()
        .is_none_or(|f| fs::read(&f.fichier).is_ok_and(|b| empreinte_sha256(&b) == f.empreinte))
}

impl Dialogue {
    pub(super) fn proposition(&self) -> Option<Guide> {
        let mut g = self.atelier.version.as_ref()?.guide.clone();
        g.titre = self.titre_ou_defaut();
        g.titres = self.titres.clone();
        g.terme = tr().mode_operatoire.etape.into();
        g.fusion = None;
        g.etapes = self
            .etapes
            .iter()
            .map(|e| {
                let mut info = e.suivi.as_ref()?.info.clone();
                info.legende = e.legende.clone();
                info.parcours = e.parcours.clone();
                Some(info)
            })
            .collect::<Option<_>>()?;
        Some(g)
    }

    fn rapprocher(&mut self, fichier: PathBuf) {
        if let (Ok(texte), Some(v), Some(suite)) = (
            fs::read_to_string(&fichier),
            self.atelier.version.as_ref(),
            self.proposition(),
        ) {
            let base = versions::exportee(v).unwrap_or_else(|| v.guide.clone());
            self.atelier.fusion = Some(Fusion::nouvelle(fichier, &texte, &base, &suite));
            self.atelier.comparer_texte = true;
            self.echec = None;
        } else {
            self.echec = Some(tr().mode_operatoire.texte_change.into());
        }
    }

    pub(super) fn commandes_texte(&mut self, ui: &mut egui::Ui) {
        let t = &tr().mode_operatoire;
        let j = apparence::jetons();
        if self.atelier.prive {
            return;
        }
        if let Some(((), Some(fichier))) =
            dialogues::suivre(&mut self.atelier.dialogue_texte, ui.ctx(), Place::Fenetre)
        {
            self.rapprocher(fichier);
        }
        ui.horizontal_wrapped(|ui| {
            self.commandes_serie(ui);
            if ui
                .add_enabled(
                    self.etapes.iter().all(|e| e.suivi.is_some())
                        && self.atelier.dialogue_texte.is_none(),
                    egui::Button::new(t.rapprocher),
                )
                .clicked()
            {
                self.atelier.dialogue_texte = Some(dialogues::Dialogue::nouveau(
                    Demande::ouvrir(t.rapprocher, t.fusion, &["md", "markdown"]),
                    (),
                ));
            }
            if let Some(f) = &self.atelier.fusion {
                let n = f.blocs.iter().filter(|b| !b.resolu).count();
                if ui
                    .button(if self.atelier.comparer_texte {
                        t.termine
                    } else {
                        t.choix_texte
                    })
                    .clicked()
                {
                    self.atelier.comparer_texte = !self.atelier.comparer_texte;
                }
                if n > 0 {
                    ui.colored_label(j.erreur, format!("{}  {n}", t.progression));
                }
                if self.proposition().is_none_or(|g| {
                    f.proposition != empreinte_sha256(g.plan_brut().texte.as_bytes())
                }) {
                    ui.colored_label(j.erreur, t.texte_perime);
                }
            }
        });
    }

    pub(super) fn arbitrer(&mut self, ui: &mut egui::Ui) {
        let t = &tr().mode_operatoire;
        let j = apparence::jetons();
        let Some(f) = &mut self.atelier.fusion else {
            return;
        };
        egui::ScrollArea::vertical()
            .id_salt("corriger-guide")
            .max_height((ui.ctx().content_rect().height() - 440.).clamp(120., 470.))
            .show(ui, |ui| {
                for (i, b) in f.blocs.iter_mut().enumerate() {
                    if b.resolu && b.base == b.manuel && b.propose == b.texte && !b.conflit {
                        continue;
                    }
                    ui.push_id(i, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if let Some(id) = &b.etape
                                && let Some(n) = self.etapes.iter().position(|e| &e.id == id)
                            {
                                ui.strong(format!("{} {}", t.etape, n + 1));
                            }
                            if b.resolu {
                                ui.colored_label(j.reussite, t.resolu);
                            } else if b.conflit {
                                ui.colored_label(j.erreur, t.conflit);
                            }
                        });
                        ui.columns(3, |cols| {
                            for (col, (titre, texte)) in cols.iter_mut().zip([
                                (t.base, &b.base),
                                (t.auteur, &b.manuel),
                                (t.proposition, &b.propose),
                            ]) {
                                col.strong(titre);
                                col.add(egui::Label::new(texte.as_str()).wrap());
                            }
                        });
                        for (suivi, titre, couleur) in [
                            (true, t.renvoi_suivi, j.texte_second),
                            (false, t.renvoi_a_verifier, j.erreur),
                        ] {
                            let liste: Vec<_> = b
                                .renvois
                                .iter()
                                .filter(|r| r.suivi == suivi)
                                .map(|r| {
                                    let devient = r.devient.as_deref().unwrap_or(t.etape_retiree);
                                    format!("{} → {devient}", r.ecrit)
                                })
                                .collect();
                            if !liste.is_empty() {
                                let texte =
                                    (tr().commun.deux_points)(titre, &liste.join("   ·   "));
                                ui.colored_label(couleur, texte);
                            }
                        }
                        ui.label(t.fusion);
                        if ui
                            .add(
                                egui::TextEdit::multiline(&mut b.texte)
                                    .id_salt(("texte-fusionne", i))
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(3),
                            )
                            .changed()
                        {
                            b.resolu = false;
                        }
                        ui.horizontal_wrapped(|ui| {
                            if ui.button(t.conserver).clicked() {
                                b.texte = b.manuel.clone();
                                b.resolu = true;
                            }
                            if ui.button(t.refuser).clicked() {
                                b.texte = b.propose.clone();
                                b.resolu = true;
                            }
                            if ui.button(t.garder).clicked() {
                                b.resolu = true;
                            }
                        });
                        ui.separator();
                    });
                }
                ui.collapsing(t.fusion, |ui| {
                    ui.add(egui::Label::new(f.texte()).wrap());
                });
            });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bibliotheque::Bibliotheque;
    use ccraft_coeur::ImageRvba;

    /// Actualiser une capture garde un brouillon à chaque prise. Le README de l'auteur vient
    /// pourtant de la dernière version validée : la seule qui s'exporte.
    #[test]
    fn un_brouillon_garde_entre_temps_ne_ramene_pas_l_ancienne_consigne() {
        let dir = std::env::temp_dir().join(versions::identifiant());
        let c = Partage::depuis(Ok(dir.join("prive/configuration.json")));
        let inv = Bibliotheque::a(dir.join("images")).inventaire();
        let etape = |legende: &str| {
            let image = ImageRvba::new(12, 8, [80, 90, 30, 255].repeat(96)).unwrap();
            let mut e = Etape::nouvelle(
                versions::representation(Path::new(""), legende, true, None),
                legende.into(),
            );
            e.legende = legende.into();
            e.variante = Some(crate::actualisation::Prise::image(&image).unwrap());
            e
        };
        let mut d = Dialogue::new(vec![etape("Exporter."), etape("Fermer.")]);
        let garder = |d: &mut Dialogue, valider| {
            let parent = d.atelier.version.as_ref().map(|v| v.guide.revision.clone());
            let titre = "Notice".to_owned();
            let v = versions::sauver(
                &c,
                "g".into(),
                parent,
                titre.as_str().into(),
                &d.etapes,
                None,
                valider,
            )
            .unwrap();
            d.ouvrir_version(v, &inv);
        };
        garder(&mut d, false);
        for e in &mut d.etapes {
            assert!(e.suivi.as_mut().unwrap().info.valider());
        }
        garder(&mut d, true);
        let exporte = d.atelier.version.as_ref().unwrap().guide.plan().texte;
        let readme = dir.join("README.md");
        fs::write(
            &readme,
            exporte.replace("Exporter.\n", "Exporter.\n\nAu format `CSV`.\n"),
        )
        .unwrap();
        d.etapes[0].legende = "Télécharger.".into();
        d.monter(1);
        garder(&mut d, false);
        d.rapprocher(readme);
        let texte = d.atelier.fusion.as_ref().unwrap().texte();
        assert!(
            texte.contains("## Étape 1\n\nFermer.\n") || texte.contains("## Step 1\n\nFermer.\n"),
            "{texte}"
        );
        assert!(
            texte.contains("2\n\nTélécharger.\n\nAu format `CSV`.\n"),
            "{texte}"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
