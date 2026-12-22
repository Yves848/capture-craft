//! Une recette ne peut contenir que des préférences graphiques. Ses formes
//! déjà produites restent des valeurs indépendantes dans chaque document.
use super::*;
use ccraft_coeur::illustration::Style;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Recettes {
    version: u32,
    styles: BTreeMap<String, Style>,
    profils: BTreeMap<String, String>,
}
#[derive(Default)]
pub(super) struct Catalogue {
    recettes: Recettes,
    actif: String,
    fichier: Option<PathBuf>,
    nom: String,
    choisi: Option<String>,
    associer: bool,
    origine: Option<Vec<u8>>,
}
impl Catalogue {
    pub fn ouvrir(c: &Partage, prive: bool) -> Self {
        if prive || c.profils().confidentiel() {
            return Self::default();
        }
        let Ok(config) = c.fichier() else {
            return Self::default();
        };
        let fichier = config.with_file_name("simplifications.json");
        let origine = std::fs::read(&fichier).ok();
        let recettes = match &origine {
            None if !fichier.exists() => Recettes {
                version: 1,
                ..Default::default()
            },
            Some(b) => match serde_json::from_slice::<Recettes>(b) {
                Ok(r) if r.version == 1 && r.styles.values().all(Style::valide) => r,
                _ => return Self::default(),
            },
            _ => return Self::default(),
        };
        let profils = c.profils();
        let actif = profils.liste[profils.actif].nom.clone();
        let choisi = recettes.profils.get(&actif).cloned();
        Self {
            nom: choisi.clone().unwrap_or_default(),
            associer: choisi.is_some(),
            recettes,
            choisi,
            actif,
            fichier: Some(fichier),
            origine,
        }
    }
    pub fn associe(&self) -> Option<Style> {
        self.recettes
            .styles
            .get(self.recettes.profils.get(&self.actif)?)
            .cloned()
    }
    fn enregistrer(&mut self, c: &Partage, r: Recettes) -> Result<(), ()> {
        let f = self.fichier.as_ref().ok_or(())?;
        if c.profils().confidentiel() || std::fs::read(f).ok() != self.origine {
            return Err(());
        }
        let b = serde_json::to_vec_pretty(&r).map_err(|_| ())?;
        std::fs::create_dir_all(f.parent().ok_or(())?).map_err(|_| ())?;
        crate::disque::poser(
            &f.with_extension(format!("tmp-{}", std::process::id())),
            f,
            &b,
        )
        .map_err(|_| ())?;
        self.recettes = r;
        self.origine = Some(b);
        Ok(())
    }
    pub fn afficher(
        &mut self,
        ui: &mut egui::Ui,
        c: &Partage,
        style: &mut Style,
    ) -> Result<(), ()> {
        let t = &tr().illustration;
        egui::ComboBox::from_id_salt("styles-illustration")
            .selected_text(self.choisi.as_deref().unwrap_or(t.styles))
            .show_ui(ui, |ui| {
                for n in self.recettes.styles.keys() {
                    if ui
                        .selectable_label(self.choisi.as_ref() == Some(n), n)
                        .clicked()
                    {
                        self.nom = n.clone();
                        self.choisi = Some(n.clone());
                        self.associer = self.recettes.profils.get(&self.actif) == Some(n);
                    }
                }
            });
        if let Some(n) = self.choisi.clone() {
            if ui.button(t.charger).clicked()
                && let Some(s) = self.recettes.styles.get(&n)
            {
                *style = s.clone();
            }
            if ui.button(tr().mode_operatoire.dupliquer).clicked() {
                *style = self.recettes.styles[&n].clone();
                self.nom = format!("{n} 2");
                self.choisi = None;
                self.associer = false;
            } else if ui.button(tr().mode_operatoire.retirer).clicked() {
                let mut r = self.recettes.clone();
                r.styles.remove(&n);
                r.profils.retain(|_, val| val != &n);
                self.enregistrer(c, r)?;
                self.choisi = None;
                self.nom.clear();
            }
        }
        ui.add(
            egui::TextEdit::singleline(&mut self.nom)
                .hint_text(t.nom)
                .char_limit(64),
        );
        ui.checkbox(&mut self.associer, t.associer);
        let nom = self.nom.trim().to_owned();
        if ui
            .add_enabled(
                !nom.is_empty()
                    && (!self.recettes.styles.contains_key(&nom)
                        || self.choisi.as_ref() == Some(&nom)),
                egui::Button::new(tr().commun.enregistrer),
            )
            .clicked()
        {
            let mut r = self.recettes.clone();
            r.styles.insert(nom.clone(), style.clone());
            if self.associer {
                r.profils.insert(self.actif.clone(), nom.clone());
            } else if r.profils.get(&self.actif) == Some(&nom) {
                r.profils.remove(&self.actif);
            }
            self.enregistrer(c, r)?;
            self.choisi = Some(nom);
        }
        Ok(())
    }
}
