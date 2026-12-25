//! Chaque exécution explicitement conservée est un dossier immuable. On
//! rouvrira les deux PNG et on vérifiera leur identité avant tout recalcul.
use super::*;
use crate::{
    disque,
    selection::{DerniereZone, Reprise},
};
use ccraft_coeur::comparaison::Reference;
use std::fs;
use std::path::PathBuf;

#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Resultat {
    date: String,
    reference: String,
    candidat: String,
    zone: Option<DerniereZone>,
    bilan: Result<Bilan, String>,
}

#[derive(Default)]
pub(super) struct Essais {
    pub(super) ouverts: bool,
    pub(super) nom: String,
    historique: Vec<(PathBuf, String)>,
    confirmer: bool,
    associe: bool,
    pub(super) invalide: bool,
    pub(super) rejouer: Option<Dialogue<()>>,
    pub(super) recapturer: bool,
    pub(super) memoriser: bool,
}

impl Essais {
    pub(super) fn dissocier(&mut self) {
        self.associe = false;
        self.memoriser = false;
        self.confirmer = false;
    }
}

fn racine(configuration: &Partage) -> Result<PathBuf, String> {
    Ok(configuration.fichier()?.with_file_name("essais-visuels"))
}

fn lire<T: serde::de::DeserializeOwned>(p: &Path) -> Result<T, String> {
    serde_json::from_slice(&fs::read(p).map_err(|e| e.to_string())?)
        .map_err(|_| tr().comparaison.introuvable.into())
}

fn verdict(b: &Result<Bilan, String>) -> &'static str {
    tr().comparaison.verdicts[match b.as_ref().map(|b| b.verdict) {
        Ok(Verdict::Identique) => 0,
        Ok(Verdict::AccepteAvecEcarts) => 1,
        Ok(Verdict::Regression) => 2,
        Err(_) => 3,
    }]
}

fn catalogue(configuration: &Partage) -> Result<Vec<(PathBuf, String)>, String> {
    let d = racine(configuration)?;
    if !d.exists() {
        return Ok(vec![]);
    }
    let mut lignes = Vec::new();
    for f in fs::read_dir(d).map_err(|e| e.to_string())?.flatten() {
        if !f.file_type().is_ok_and(|t| t.is_dir())
            || !f.file_name().to_string_lossy().starts_with("essai-")
        {
            continue;
        }
        let p = f.path();
        let ligne = match (
            lire::<Reference>(&p.join("reference.json")),
            lire::<Resultat>(&p.join("resultat.json")),
        ) {
            (Ok(r), Ok(b)) => format!("{} · {} · {}", b.date, r.nom, verdict(&b.bilan)),
            _ => tr().comparaison.introuvable.to_owned(),
        };
        lignes.push((p, ligne));
    }
    lignes.sort_by(|a, b| b.0.cmp(&a.0));
    Ok(lignes)
}

fn ecrire(p: &Path, octets: &[u8]) -> Result<(), String> {
    disque::ecrire(p, octets).map_err(|e| e.to_string())
}

impl Comparaison {
    pub(super) fn sauver(&self, configuration: &Partage, adopter: bool) -> Result<PathBuf, String> {
        if self.prive || configuration.profils().confidentiel() {
            return Err(tr().comparaison.prive.into());
        }
        if self.configuration != configuration.generation() {
            return Err(tr().comparaison.invalide.into());
        }
        let Some(bilan) = &self.bilan else {
            return Err(tr().comparaison.attente.into());
        };
        if adopter && (bilan.is_err() || self.sources[0].taille() != self.sources[1].taille()) {
            return Err(tr().comparaison.incompatible.into());
        }
        let a = &self.sources[usize::from(adopter)];
        let b = &self.sources[1];
        for s in [a, b] {
            partage::verifier_sortie(configuration, s.document.as_ref(), &s.image)?;
        }
        let mut regles = self.regles.clone();
        if adopter {
            regles.calage = Calage::Aucun;
        }
        let reference = Reference::nouvelle(&self.essais.nom, &a.image, regles)?;
        let date = chrono::Local::now();
        let resultat = Resultat {
            date: format!("{} {}", date.format("%F"), date.format("%T")),
            reference: reference.empreinte.clone(),
            candidat: ccraft_coeur::empreinte_sha256(b.image.octets()),
            zone: b.prise.clone().or_else(|| a.prise.clone()),
            bilan: if adopter {
                comparaison::comparer(&a.image, &b.image, &reference.regles)
            } else {
                bilan.clone()
            }
            .map_err(|e| e.to_string()),
        };
        let dossier = racine(configuration)?;
        let id = date
            .timestamp_nanos_opt()
            .ok_or(tr().comparaison.impossible)?;
        let tmp = dossier.join(format!(".essai-{id}"));
        let dest = dossier.join(format!("essai-{id}"));
        fs::create_dir_all(&dossier).map_err(|e| e.to_string())?;
        fs::create_dir(&tmp).map_err(|e| e.to_string())?;
        let action = || {
            ecrire(
                &tmp.join("avant.png"),
                &ccraft_coeur::encoder_png(&a.image).map_err(|e| e.to_string())?,
            )?;
            ecrire(
                &tmp.join("apres.png"),
                &ccraft_coeur::encoder_png(&b.image).map_err(|e| e.to_string())?,
            )?;
            ecrire(
                &tmp.join("reference.json"),
                &serde_json::to_vec_pretty(&reference).map_err(|e| e.to_string())?,
            )?;
            ecrire(
                &tmp.join("resultat.json"),
                &serde_json::to_vec_pretty(&resultat).map_err(|e| e.to_string())?,
            )?;
            if self.configuration != configuration.generation() {
                return Err(tr().comparaison.invalide.into());
            }
            fs::rename(&tmp, &dest).map_err(|e| e.to_string())
        };
        let r = action();
        if r.is_err() {
            let _ = fs::remove_dir_all(&tmp);
        }
        r.map(|_| dest)
    }

    fn rouvrir(&mut self, configuration: &Partage, p: &Path) -> Result<(), String> {
        if self.prive || configuration.profils().confidentiel() {
            return Err(tr().comparaison.prive.into());
        }
        // Une ancienne réponse du calcul ou une erreur à la lecture
        // ne doit pas laisser le voyant vert de la comparaison précédente.
        self.recalculer();
        self.essais.dissocier();
        self.essais.invalide = true;
        let refus = || tr().comparaison.introuvable.to_owned();
        let charger = |nom: &str| -> Result<ImageRvba, String> {
            let octets = fs::read(p.join(nom)).map_err(|_| refus())?;
            Ok(ccraft_coeur::decoder_png(&octets)
                .map_err(|_| refus())?
                .image)
        };
        let a = charger("avant.png")?;
        let b = charger("apres.png")?;
        let r = Reference::lire(
            &fs::read_to_string(p.join("reference.json")).map_err(|_| refus())?,
            &a,
        )
        .map_err(|_| refus())?;
        let resultat: Resultat = lire(&p.join("resultat.json"))?;
        if resultat.reference != r.empreinte
            || resultat.candidat != ccraft_coeur::empreinte_sha256(b.octets())
        {
            return Err(refus());
        }
        self.regles = r.regles;
        self.essais.nom = r.nom.clone();
        self.essais.associe = true;
        let mut avant = Source::nouvelle(a, r.nom, None);
        avant.prise = resultat.zone;
        self.sources = [avant, Source::nouvelle(b, resultat.date, None)];
        self.configuration = configuration.generation();
        self.inverses = None;
        self.zone = None;
        self.depart = None;
        self.trace = None;
        self.essais.confirmer = false;
        self.essais.memoriser = false;
        self.vue = Vue::Cote;
        self.ajuster();
        self.recalculer();
        Ok(())
    }

    pub fn remplacer_apres(&mut self, b: Source) {
        self.sources[1] = b;
        self.inverses = None;
        self.essais.confirmer = false;
        self.essais.memoriser = !self.prive && self.essais.associe;
        self.ajuster();
        self.recalculer();
    }

    pub(super) fn suivre_essais(&mut self, ctx: &egui::Context, configuration: &Partage) {
        if configuration.profils().confidentiel() {
            self.prive = true;
        }
        if let Some(((), Some(p))) =
            dialogues::suivre(&mut self.essais.rejouer, ctx, Place::Fenetre)
        {
            match Source::fichier(&p, configuration) {
                Ok(b) => self.remplacer_apres(b),
                Err(e) => self.message = Some(e),
            }
        }
        if self.bilan.is_some() && self.essais.memoriser {
            self.essais.memoriser = false;
            self.conserver(configuration, false);
        }
    }

    fn conserver(&mut self, configuration: &Partage, adopter: bool) {
        match self.sauver(configuration, adopter) {
            Ok(p) => {
                self.essais.associe = true;
                self.essais.historique = catalogue(configuration).unwrap_or_default();
                if adopter && let Err(e) = self.rouvrir(configuration, &p) {
                    self.message = Some(e);
                    return;
                }
                self.message = Some(tr().comparaison.enregistre.into());
            }
            Err(e) => self.message = Some(e),
        }
    }

    pub(super) fn essais(&mut self, ui: &mut egui::Ui, configuration: &Partage) {
        let t = &tr().comparaison;
        if !self.essais.ouverts {
            return;
        }
        ui.separator();
        if self.prive {
            ui.label(t.prive);
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(
                    egui::TextEdit::singleline(&mut self.essais.nom)
                        .id_salt("nom-de-l-essai")
                        .hint_text(t.nom_essai)
                        .char_limit(120)
                        .desired_width(165.),
                )
                .changed()
            {
                self.essais.dissocier();
            }
            if ui
                .add_enabled(
                    !self.essais.nom.trim().is_empty() && self.bilan.is_some(),
                    egui::Button::new(t.definir),
                )
                .clicked()
            {
                self.conserver(configuration, false);
            }
            if ui.button(t.rejouer).clicked() {
                self.essais.rejouer = Some(Dialogue::nouveau(
                    dialogues::Demande::ouvrir(
                        t.rejouer,
                        tr().editeur.capture_ou_document,
                        &["png", "json"],
                    ),
                    (),
                ));
            }
            if ui
                .button(
                    if self.sources[0].prise.is_some() || self.sources[1].prise.is_some() {
                        t.rejouer_zone
                    } else {
                        t.reprendre
                    },
                )
                .clicked()
            {
                self.essais.recapturer = true;
                ui.ctx().request_repaint_of(egui::ViewportId::ROOT);
            }
            if ui
                .add_enabled(
                    self.resultat().is_some() && !self.essais.nom.trim().is_empty(),
                    egui::Button::new(t.adopter),
                )
                .clicked()
            {
                self.vue = Vue::Cote;
                self.ajuster();
                self.essais.confirmer = true;
            }
        });
        if self.essais.confirmer {
            ui.label(t.confirmation);
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr().commun.annuler).clicked() {
                    self.essais.confirmer = false;
                }
                if ui
                    .add_enabled(self.vue == Vue::Cote, egui::Button::new(t.confirmer))
                    .clicked()
                {
                    self.essais.confirmer = false;
                    self.conserver(configuration, true);
                }
            });
        }
        let mut ouvrir = None;
        ui.horizontal_wrapped(|ui| {
            ui.label(t.version);
            egui::ComboBox::from_id_salt("versions-essai")
                .width(340.)
                .selected_text(t.restaurer)
                .show_ui(ui, |ui| {
                    for (p, nom) in &self.essais.historique {
                        if ui.selectable_label(false, nom).clicked() {
                            ouvrir = Some(p.clone());
                        }
                    }
                });
        });
        if let Some(p) = ouvrir
            && let Err(e) = self.rouvrir(configuration, &p)
        {
            self.message = Some(e);
        }
    }

    pub(super) fn basculer_essais(&mut self, configuration: &Partage) {
        self.essais.ouverts = !self.essais.ouverts;
        if self.essais.ouverts && !self.prive {
            match catalogue(configuration) {
                Ok(liste) => self.essais.historique = liste,
                Err(e) => self.message = Some(e),
            }
        }
    }

    pub fn demande_de_prise(&mut self) -> Option<Reprise> {
        std::mem::take(&mut self.essais.recapturer).then(|| {
            let [avant, apres] = &self.sources;
            Reprise {
                zone: apres.prise.clone().or_else(|| avant.prise.clone()),
                taille: Some([avant.image.largeur(), avant.image.hauteur()]),
            }
        })
    }
}

/// Deux captures de bibliothèque dont le document retient quelque chose : une illustration jamais
/// relue, et un masque pixelisé.
#[cfg(test)]
pub(crate) fn captures_a_retenir(racine: &Path) -> [PathBuf; 2] {
    use ccraft_coeur::{Annotation, GenreMasque, Provenance, ZoneMasque};
    let mut minute = 0;
    [true, false].map(|illustree| {
        minute += 1;
        let entree = bibliotheque::Bibliotheque::a(racine.to_owned())
            .ranger(
                &ImageRvba::new(40, 30, [210; 40 * 30 * 4].to_vec()).unwrap(),
                ccraft_coeur::Horodatage::new(2026, 11, 19, 14, minute, 0).unwrap(),
                Provenance {
                    date: "2026-11-19T14:02:00+01:00".into(),
                    application: None,
                    fenetre: None,
                },
                &crate::configuration::Tampon::AUCUN,
            )
            .unwrap();
        let mut d = Document::lire(&fs::read_to_string(&entree.document).unwrap()).unwrap();
        if illustree {
            d.illustration = Some(Default::default());
        } else {
            d.annotations.push(Annotation::Masque {
                zone: ZoneMasque::Rectangle(RectPx {
                    x: 2,
                    y: 2,
                    largeur: 12,
                    hauteur: 12,
                }),
                motif: GenreMasque::Pixelisation { grain: 6 },
            });
        }
        fs::write(&entree.document, d.ecrire()).unwrap();
        entree.visible
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn composant(nom: &str) -> (PathBuf, Partage, Comparaison) {
        let dir = std::env::temp_dir().join(format!(
            "ccraft-comparaison-{}-{nom}-{}",
            std::process::id(),
            chrono::Local::now().timestamp_nanos_opt().unwrap()
        ));
        let config = Partage::depuis(Ok(dir.join("configuration.json")));
        let mut c = Comparaison::nouvelle(source(12), source(43), &config);
        c.essais.nom = "Page de commande".to_string();
        c.regles.seuil_pourcent = 0.5;
        calculer(&mut c);
        (dir, config, c)
    }

    fn source(val: u8) -> Source {
        Source::nouvelle(
            ImageRvba::new(8, 8, [val, 0, 0, 255].repeat(64)).unwrap(),
            val.to_string(),
            None,
        )
    }

    fn calculer(c: &mut Comparaison) {
        c.bilan = Some(comparaison::comparer(
            &c.sources[0].image,
            &c.sources[1].image,
            &c.regles,
        ));
    }

    /// Une seule région se dit au singulier, dans les deux langues.
    #[test]
    fn une_seule_region_se_dit_au_singulier() {
        use crate::langue::Langue;
        for (langue, une, deux) in [
            (Langue::Francais, "1 région ", "2 régions "),
            (Langue::Anglais, "1 region ", "2 regions "),
        ] {
            let bilan = langue.textes().comparaison.bilan;
            for (n, attendu) in [(1, une), (2, deux)] {
                let texte = bilan(n, 1, 2, 50.);
                assert!(texte.starts_with(attendu), "{texte}");
            }
        }
    }

    #[test]
    fn anciennes_references_intactes_et_images_alterees_refusees() {
        let (dir, config, mut c) = composant("historique");
        let p = c.sauver(&config, false).unwrap();
        let ancien = fs::read(p.join("avant.png")).unwrap();
        let apres = c.sauver(&config, true).unwrap();
        assert_ne!(p, apres);
        assert_eq!(catalogue(&config).unwrap().len(), 2);
        let config = Partage::depuis(config.fichier());
        c.rouvrir(&config, &apres).unwrap();
        calculer(&mut c);
        assert_eq!(c.resultat().unwrap().verdict, Verdict::Identique);
        assert_eq!(fs::read(p.join("avant.png")).unwrap(), ancien);
        c.rouvrir(&config, &p).unwrap();
        calculer(&mut c);
        assert_eq!(c.resultat().unwrap().verdict, Verdict::Regression);
        assert_eq!(c.regles.seuil_pourcent, 0.5);
        assert_eq!(c.sources[0].image, source(12).image);
        c.remplacer_apres(source(12));
        assert!(c.essais.memoriser);
        calculer(&mut c);
        c.suivre_essais(&egui::Context::default(), &config);
        assert_eq!(catalogue(&config).unwrap().len(), 3);
        fs::copy(apres.join("avant.png"), p.join("avant.png")).unwrap();
        assert!(c.rouvrir(&config, &p).is_err());
        assert!(c.resultat().is_none());
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn nom_seul_et_mode_confidentiel_ne_conservent_rien() {
        let (dir, config, mut c) = composant("prive");
        c.remplacer_apres(source(22));
        assert!(!c.essais.memoriser);
        calculer(&mut c);
        c.proteger();
        assert!(c.sauver(&config, false).is_err());
        assert!(c.sauver(&config, true).is_err());
        assert!(c.exporter(&dir.join("rapport.png"), &config).is_err());
        assert!(!racine(&config).unwrap().exists());
        assert!(!dir.join("rapport.png").exists());
    }

    #[test]
    fn le_fichier_lie_au_document_ne_contourne_pas_les_masques() {
        let (_, config, _) = composant("protege");
        let essai = Path::new(env!("CARGO_MANIFEST_DIR")).join("../essai");
        assert!(Source::fichier(&essai.join("capture.png"), &config).is_err());
        assert!(Source::fichier(&essai.join("capture.json"), &config).is_ok());
    }
}
