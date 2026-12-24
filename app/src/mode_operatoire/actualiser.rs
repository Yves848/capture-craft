//! Une file d'identifiants, indépendante des rangs. Une nouvelle image ne
//! rejoint son étape qu'après examen et crée un brouillon distinct.
use super::*;
use crate::{
    actualisation::{Actualisation, Issue as Decision, Prise},
    fichiers,
};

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
        let prise = e.prise()?;
        let mut a = Actualisation::nouvelle(prise);
        a.titre = Some(format!(
            "{} {} / {} · {}",
            tr().mode_operatoire.etape,
            i + 1,
            self.etapes.len(),
            e.nom
        ));
        a.legende = Some(e.legende.clone());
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

impl Etape {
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
