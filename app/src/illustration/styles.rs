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
    /// Les versions dépassées de chaque préréglage, de la plus ancienne à la plus récente. Une
    /// illustration ne porte que ses réglages : c'est par eux qu'on sait d'où elle vient.
    /// Présentes, elles font la version 2 du fichier.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    anciens: BTreeMap<String, Vec<Style>>,
}
/// Assez pour retrouver une vieille illustration, sans que le fichier grossisse sans fin.
const VERSIONS_GARDEES: usize = 32;
#[derive(Default)]
pub(super) struct Catalogue {
    recettes: Recettes,
    actif: String,
    fichier: Option<PathBuf>,
    nom: String,
    choisi: Option<String>,
    associer: bool,
    origine: Option<Vec<u8>>,
    /// La suppression du préréglage choisi attend une réponse.
    suppression: bool,
}
/// Ce que l'auteur vient de demander aux préréglages.
pub(super) enum Choix {
    Rien,
    Appliquer(Style),
    Enregistre,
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
                Ok(r) if (1..=2).contains(&r.version) && r.styles.values().all(Style::valide) => r,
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
            suppression: false,
        }
    }
    pub fn associe(&self) -> Option<Style> {
        self.recettes
            .styles
            .get(self.recettes.profils.get(&self.actif)?)
            .cloned()
    }
    fn enregistrer(&mut self, c: &Partage, mut r: Recettes) -> Result<(), ()> {
        let f = self.fichier.as_ref().ok_or(())?;
        if c.profils().confidentiel() || std::fs::read(f).ok() != self.origine {
            return Err(());
        }
        r.version = if r.anciens.is_empty() { 1 } else { 2 };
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
    pub fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage, style: &Style) -> Result<Choix, ()> {
        let t = &tr().illustration;
        let mut choix = Choix::Rien;
        egui::ComboBox::from_id_salt("styles-illustration")
            .selected_text(self.choisi.as_deref().unwrap_or(t.styles))
            .show_ui(ui, |ui| {
                for (n, s) in &self.recettes.styles {
                    if ui
                        .selectable_label(self.choisi.as_ref() == Some(n), n)
                        .clicked()
                    {
                        self.nom = n.clone();
                        self.choisi = Some(n.clone());
                        self.associer = self.recettes.profils.get(&self.actif) == Some(n);
                        self.suppression = false;
                        // Choisir, c'est appliquer. Sans cela, les réglages du moment restaient
                        // ceux d'avant, et « Enregistrer » les écrivait sous le nom choisi.
                        choix = Choix::Appliquer(s.clone());
                    }
                }
            });
        if let Some(n) = self.choisi.clone() {
            let enregistre = &self.recettes.styles[&n];
            if ui
                .add_enabled(enregistre != style, egui::Button::new(t.charger))
                .clicked()
            {
                choix = Choix::Appliquer(enregistre.clone());
            }
            if ui.button(t.style_dupliquer).clicked() {
                choix = Choix::Appliquer(enregistre.clone());
                self.nom = format!("{n} 2");
                self.choisi = None;
                self.associer = false;
                self.suppression = false;
            }
            if ui
                .add_enabled(!self.suppression, egui::Button::new(t.style_supprimer))
                .clicked()
            {
                self.suppression = true;
            }
            if self.suppression
                && composants::question(
                    ui,
                    &mut self.suppression,
                    &(t.style_question)(&n),
                    t.style_oui,
                    t.style_non,
                )
            {
                self.retirer(c, &n)?;
            }
        }
        ui.add(
            egui::TextEdit::singleline(&mut self.nom)
                .id_salt("nom-du-style")
                .hint_text(t.nom)
                .char_limit(64),
        );
        ui.checkbox(&mut self.associer, t.associer);
        let nom = self.nom.trim().to_owned();
        let remplace = self.choisi.as_ref() == Some(&nom);
        let a_ecrire = match self.recettes.styles.get(&nom) {
            Some(s) => {
                let associe = self.recettes.profils.get(&self.actif) == Some(&nom);
                remplace && (s != style || associe != self.associer)
            }
            None => !nom.is_empty(),
        };
        let bouton = if remplace {
            t.style_remplacer
        } else {
            t.style_enregistrer
        };
        if ui
            .add_enabled(a_ecrire, egui::Button::new(bouton))
            .clicked()
        {
            self.poser(c, nom, style)?;
            choix = Choix::Enregistre;
        }
        Ok(choix)
    }
    pub(super) fn poser(&mut self, c: &Partage, nom: String, style: &Style) -> Result<(), ()> {
        let mut r = self.recettes.clone();
        if let Some(ancien) = r.styles.insert(nom.clone(), style.clone())
            && ancien != *style
        {
            let versions = r.anciens.entry(nom.clone()).or_default();
            versions.retain(|v| *v != ancien && v != style);
            versions.push(ancien);
            if versions.len() > VERSIONS_GARDEES {
                versions.remove(0);
            }
        }
        if self.associer {
            r.profils.insert(self.actif.clone(), nom.clone());
        } else if r.profils.get(&self.actif) == Some(&nom) {
            r.profils.remove(&self.actif);
        }
        self.enregistrer(c, r)?;
        self.choisi = Some(nom);
        Ok(())
    }
    fn retirer(&mut self, c: &Partage, nom: &str) -> Result<(), ()> {
        let mut r = self.recettes.clone();
        r.styles.remove(nom);
        r.anciens.remove(nom);
        r.profils.retain(|_, val| val != nom);
        self.enregistrer(c, r)?;
        self.choisi = None;
        self.nom.clear();
        Ok(())
    }
    /// Le préréglage dont `style` est une version dépassée, et sa version actuelle.
    pub fn remplacement(&self, style: &Style) -> Option<(&str, &Style)> {
        let r = &self.recettes;
        if r.styles.values().any(|s| s == style) {
            return None;
        }
        let (nom, _) = r.anciens.iter().find(|(_, v)| v.contains(style))?;
        r.styles.get_key_value(nom).map(|(n, s)| (n.as_str(), s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une illustration faite avec un préréglage garde ses réglages quand il change ; on peut
    /// alors proposer la nouvelle version, sans jamais l'appliquer d'office.
    #[test]
    fn un_prereglage_modifie_se_propose_aux_illustrations_qui_l_ont_suivi() {
        let dossier =
            std::env::temp_dir().join(format!("ccraft-prereglages-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dossier);
        std::fs::create_dir_all(&dossier).unwrap();
        let c = Partage::depuis(Ok(dossier.join("configuration.json")));
        let fichier = dossier.join("simplifications.json");
        let version = || {
            let texte = std::fs::read_to_string(&fichier).unwrap();
            serde_json::from_str::<serde_json::Value>(&texte).unwrap()["version"].clone()
        };
        let style = |detail| Style {
            detail,
            garder_cibles: false,
            ..Default::default()
        };

        let mut k = Catalogue::ouvrir(&c, false);
        k.poser(&c, "manuel".into(), &style(1)).unwrap();
        assert_eq!(k.remplacement(&style(1)), None);
        // Sans version dépassée, le fichier reste lisible par une application plus ancienne.
        assert_eq!(version(), 1);

        k.poser(&c, "manuel".into(), &style(2)).unwrap();
        k.poser(&c, "manuel".into(), &style(3)).unwrap();
        for k in [k, Catalogue::ouvrir(&c, false)] {
            for ancien in [1, 2] {
                assert_eq!(
                    k.remplacement(&style(ancien)),
                    Some(("manuel", &style(3))),
                    "{ancien}"
                );
            }
            assert_eq!(k.remplacement(&style(3)), None);
            assert_eq!(k.remplacement(&Style::default()), None);
        }

        // Revenir à une version dépassée ne la propose plus à la place d'elle-même.
        let mut k = Catalogue::ouvrir(&c, false);
        k.poser(&c, "manuel".into(), &style(1)).unwrap();
        assert_eq!(k.remplacement(&style(1)), None);
        assert_eq!(k.remplacement(&style(3)), Some(("manuel", &style(1))));

        // Un préréglage supprimé n'a plus rien à proposer.
        k.retirer(&c, "manuel").unwrap();
        assert_eq!(k.remplacement(&style(3)), None);
        assert_eq!(version(), 1);
        std::fs::remove_dir_all(&dossier).unwrap();
    }
}
