//! Une file d'identifiants, indépendante des rangs. Une nouvelle image ne
//! rejoint son étape qu'après examen et crée un brouillon distinct.
use super::*;
use crate::{
    actualisation::{Actualisation, Issue as Decision, Prise},
    fichiers,
};
use ccraft_coeur::{guide::parcours::Reference, illustration::Illustration};

#[derive(Default)]
pub(super) struct Serie {
    file: std::collections::VecDeque<String>,
    en_cours: Option<(String, Actualisation)>,
    pause: bool,
    lot: bool,
}
impl Dialogue {
    pub(crate) fn actualisation(&mut self) -> Option<&mut Actualisation> {
        if self.atelier.serie.pause {
            return None;
        }
        self.atelier.serie.en_cours.as_mut().map(|(_, a)| a)
    }

    pub(super) fn actualiser(&mut self, rang: Option<usize>) {
        let s = &mut self.atelier.serie;
        s.lot = rang.is_none();
        s.pause = false;
        s.en_cours = None;
        s.file = self
            .etapes
            .iter()
            .enumerate()
            .filter(|(i, _)| rang.is_none_or(|r| r == *i))
            .map(|(_, e)| e.id.clone())
            .collect();
    }

    pub(super) fn commandes_serie(&mut self, ui: &mut egui::Ui) {
        let t = &tr().actualisation;
        if self.atelier.serie.pause {
            if ui.button(t.reprendre).clicked() {
                self.atelier.serie.pause = false;
            }
            if ui.button(t.arreter).clicked() {
                self.atelier.serie = Default::default();
            }
        } else if ui.button(t.lot).clicked() {
            self.actualiser(None);
        }
    }

    fn etape_attendue(&mut self) -> Result<(), String> {
        let Some(id) = self.atelier.serie.file.front().cloned() else {
            return Ok(());
        };
        let Some((i, e)) = self.etapes.iter().enumerate().find(|(_, e)| e.id == id) else {
            self.atelier.serie.file.pop_front();
            return Ok(());
        };
        let prise = e.prise_nommee(i)?;
        let mut a = Actualisation::nouvelle(prise);
        a.titre = Some(format!(
            "{} {} / {} · {}",
            tr().mode_operatoire.etape,
            i + 1,
            self.etapes.len(),
            e.nom
        ));
        a.legende = Some(e.legende.clone());
        a.usages = usages(&self.etapes, i);
        a.lot = self.atelier.serie.lot;
        self.atelier.serie.en_cours = Some((id, a));
        Ok(())
    }

    pub(super) fn suivre_actualisation(&mut self, ctx: &egui::Context, c: &Partage) -> bool {
        if self.atelier.prive {
            self.atelier.serie = Default::default();
            return false;
        }
        if self.en_cours() || self.atelier.serie.pause {
            return false;
        }
        if self.atelier.serie.en_cours.is_none() {
            if let Err(e) = self.etape_attendue() {
                self.echec = Some(e);
                if let Some(id) = self.atelier.serie.file.pop_front() {
                    self.sauter(&id);
                }
                self.atelier.serie.pause = !self.atelier.serie.file.is_empty();
                return false;
            }
        }
        let Some((_, a)) = &mut self.atelier.serie.en_cours else {
            return false;
        };
        let issue = egui::Modal::new(Id::unique("recapture-guide"))
            .show(ctx, |ui| {
                ui.set_width((ctx.content_rect().width() - 72.).clamp(380., 1280.));
                // Sans hauteur, une fenêtre modale se cale sur son contenu : les images, qui
                // prennent la place restante, s'y réduisent à leur minimum.
                ui.set_height((ctx.content_rect().height() - 76.).max(200.));
                a.afficher(ui, c)
            })
            .inner;
        if let Some(decision) = issue {
            ctx.request_repaint();
            if matches!(decision, Decision::Pause) {
                self.atelier.serie.pause = true;
                return true;
            }
            let Some((id, a)) = self.atelier.serie.en_cours.take() else {
                return true;
            };
            self.atelier.serie.file.pop_front();
            match decision {
                Decision::Sauter => {
                    self.sauter(&id);
                    self.sauvegarder(ctx, c, false);
                }
                Decision::Accepter(p) => {
                    if p.prive || c.profils().confidentiel() {
                        self.atelier.serie = Default::default();
                        return true;
                    }
                    if let Some(e) = self.etapes.iter_mut().find(|e| e.id == id) {
                        if let Some(l) = a.legende {
                            e.legende = l;
                        }
                        e.variante = Some(p);
                        e.suivi = None;
                        self.sauvegarder(ctx, c, false);
                    }
                }
                _ => self.atelier.serie = Default::default(),
            }
        }
        true
    }

    fn sauter(&mut self, id: &str) {
        if let Some(e) = self.etapes.iter_mut().find(|e| e.id == id)
            && let Some(s) = &mut e.suivi
        {
            s.info.etat = Etat::NonVerifiee;
            s.info.approbation = None;
        }
    }
}

/// Les étapes et les langues qui montrent la même capture que l'étape `rang` : `Étape 3
/// (EN, DE)`. Vide quand l'étape est seule à la montrer.
fn usages(etapes: &[Etape], rang: usize) -> Vec<String> {
    let Some(source) = etapes[rang].source() else {
        return vec![];
    };
    let montre = |r: &Reference| {
        etapes
            .iter()
            .any(|e| e.id == r.etape && e.source() == Some(source))
    };
    let mut lignes = vec![];
    for (i, e) in etapes.iter().enumerate() {
        let p = &e.parcours;
        let langues: Vec<_> = p
            .traductions
            .iter()
            .filter(|(_, t)| match (&t.ecran, &t.illustration) {
                (Some(ecran), _) => ecran.capture.origine == source,
                (None, Some(r)) => montre(r),
                (None, None) => e.source() == Some(source),
            })
            .map(|(code, _)| code.to_uppercase())
            .collect();
        let resultats = p.choix.iter().map(|c| &c.image).chain([&p.image]);
        if e.source() != Some(source) && langues.is_empty() && !resultats.flatten().any(&montre) {
            continue;
        }
        let mut ligne = format!("{} {}", tr().mode_operatoire.etape, i + 1);
        if !langues.is_empty() {
            ligne.push_str(&format!(" ({})", langues.join(", ")));
        }
        lignes.push(ligne);
    }
    if lignes.len() == 1 && etapes[rang].parcours.traductions.is_empty() {
        lignes.clear();
    }
    lignes
}

impl Etape {
    /// L'empreinte de la capture d'origine : deux étapes qui la partagent montrent la même.
    pub(super) fn source(&self) -> Option<&str> {
        if let Some(p) = &self.variante {
            return Some(&p.document.origine.sha256);
        }
        match &self.suivi {
            Some(s) => Some(&s.info.capture.origine),
            None => self.fiche.empreinte.as_deref(),
        }
    }
    /// Son illustration, sans charger les pixels.
    pub(super) fn illustration(&self) -> Option<Illustration> {
        if let Some(p) = &self.variante {
            return p.document.illustration.clone();
        }
        let texte = (self.fiche.avec_document)
            .then(|| fs::read_to_string(&self.fiche.document).ok())
            .flatten()?;
        ccraft_coeur::Document::lire(&texte).ok()?.illustration
    }
    /// Sa prise, pour l'étape au rang `rang`. Le chemin du fichier et le message du système ne
    /// disent pas à l'auteur quelle étape manque : l'échec la nomme.
    pub(super) fn prise_nommee(&self, rang: usize) -> Result<Prise, String> {
        self.prise().map_err(|_| {
            let numero = format!("{} {}", tr().mode_operatoire.etape, rang + 1);
            let etape = match self.nom.trim() {
                "" => numero,
                nom if nom == numero => numero,
                nom => format!("{numero} · {nom}"),
            };
            (tr().illustration.source_absente)(&etape)
        })
    }
    pub(crate) fn prise(&self) -> Result<Prise, String> {
        let e = self;
        let prise = if let Some(p) = &e.variante {
            p.clone()
        } else {
            let chemin = if e.fiche.avec_document {
                &e.fiche.document
            } else {
                &e.fiche.visible
            };
            let o = fichiers::ouvrir(chemin)?;
            Prise {
                document: o.document,
                png: o.png,
                prive: false,
                zone: e
                    .suivi
                    .as_ref()
                    .and_then(|s| s.info.zone.as_ref())
                    .and_then(|z| serde_json::from_value(z.clone()).ok()),
            }
        };
        Ok(prise)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::guide::langues::Traduction;

    #[test]
    fn les_etapes_et_les_langues_qui_montrent_la_capture_se_nomment() {
        let etape = |id: &str, empreinte: &str| {
            let fiche =
                versions::representation(Path::new(""), id, true, Some(empreinte.to_owned()));
            let mut e = Etape::nouvelle(fiche, id.into());
            e.id = id.into();
            e
        };
        let vers = |id: &str| Reference {
            etape: id.into(),
            rendu: String::new(),
        };
        let traduite = |image: Option<Reference>| Traduction {
            illustration: image,
            ..Default::default()
        };
        // La première et la troisième montrent la même capture ; la deuxième en montre une
        // autre, sauf en allemand ; la quatrième la donne pour résultat.
        let mut etapes = vec![
            etape("a", "ecran"),
            etape("b", "autre"),
            etape("c", "ecran"),
            etape("d", "encore"),
            etape("e", "seule"),
        ];
        let langues = &mut etapes[0].parcours.traductions;
        langues.insert("en".into(), traduite(None));
        langues.insert("de".into(), traduite(Some(vers("b"))));
        let langues = &mut etapes[1].parcours.traductions;
        langues.insert("en".into(), traduite(None));
        langues.insert("de".into(), traduite(Some(vers("c"))));
        etapes[3].parcours.image = Some(vers("a"));
        let nom = |n: usize| format!("{} {n}", tr().mode_operatoire.etape);
        assert_eq!(
            usages(&etapes, 0),
            [
                format!("{} (EN)", nom(1)),
                format!("{} (DE)", nom(2)),
                nom(3),
                nom(4)
            ]
        );
        assert!(usages(&etapes, 4).is_empty());
    }

    /// La fenêtre s'ouvre avant la nouvelle prise, donc presque vide. Elle prend quand même la
    /// hauteur de l'écran : sinon les deux vues restent des vignettes, et la liste des formes
    /// à revoir se cache sous une fente.
    #[test]
    fn la_liste_des_formes_se_voit_des_que_la_prise_arrive() {
        use ccraft_coeur::{
            ImageRvba, RectPx,
            illustration::{Forme, Objet},
        };
        fn dessine(forme: &egui::Shape, texte: &str) -> bool {
            match forme {
                egui::Shape::Text(t) => t.galley.text() == texte,
                egui::Shape::Vec(formes) => formes.iter().any(|f| dessine(f, texte)),
                _ => false,
            }
        }
        let image = ImageRvba::new(400, 240, [240; 400 * 240 * 4].to_vec()).unwrap();
        let mut avant = Prise::image(&image).unwrap();
        avant.document.annotations.push(
            serde_json::from_value(serde_json::json!({
                "type": "fleche", "de": [150.0, 150.0], "vers": [54.0, 54.0],
                "trace": { "couleur": "#ff0000", "epaisseur": 4.0 }
            }))
            .unwrap(),
        );
        let cadre = RectPx {
            x: 40,
            y: 40,
            largeur: 28,
            hauteur: 28,
        };
        avant.document.illustration = Some(Illustration {
            objets: vec![Objet::nouveau(1, cadre, Forme::Image, 2)],
            ..Default::default()
        });
        let fiche = versions::representation(Path::new(""), "a", true, None);
        let mut etape = Etape::nouvelle(fiche, "a".into());
        etape.variante = Some(avant);
        let mut dialogue = Dialogue::new(vec![etape]);
        dialogue.actualiser(Some(0));

        let c = Partage::depuis(Err("vierge".into()));
        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let mut visible = false;
        for passe in 0..8 {
            if passe == 3 {
                let prise = Prise::image(&image).unwrap();
                dialogue
                    .actualisation()
                    .unwrap()
                    .recevoir(Ok(prise), &c, &ctx);
            }
            let entree = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::Vec2::new(1280., 900.),
                )),
                ..Default::default()
            };
            let mut sortie = ctx.run_ui(entree, |ui| {
                dialogue.suivre_actualisation(ui.ctx(), &c);
            });
            sortie.textures_delta.clear();
            let titre = tr().illustration.trouver;
            visible = sortie.shapes.iter().any(|f| dessine(&f.shape, titre));
        }
        assert!(visible);
    }
}
