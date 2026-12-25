//! Ce qu'on a tapé dans « Classer » sans l'appliquer. Choisir une autre capture ne l'efface pas :
//! la saisie attend celles pour qui elle a été écrite.
use super::{actions::description, *};

#[derive(Clone, Default, PartialEq)]
pub(super) struct Saisie {
    captures: Vec<PathBuf>,
    modif: Modification,
    ajouter: String,
    retirer: String,
}
fn memes(a: &[PathBuf], b: &[PathBuf]) -> bool {
    a.len() == b.len() && a.iter().collect::<BTreeSet<_>>() == b.iter().collect()
}
impl Panneau {
    /// La saisie des captures `identites`, si elle n'a pas été appliquée.
    fn saisie_a_garder(&self) -> bool {
        !self.identites.is_empty()
            && self.modif != Modification::default()
            && self.appliquee.as_ref() != Some(&self.modif)
    }
    pub(in crate::gestionnaire) fn saisie_en_question(&self) -> bool {
        self.fermeture.is_some()
    }
    /// Toutes les saisies que fermer perdrait, telles qu'elles sont.
    fn saisies_a_appliquer(&self) -> Vec<Saisie> {
        let courante = self.saisie_a_garder().then(|| Saisie {
            captures: self.identites.clone(),
            modif: self.modif.clone(),
            ajouter: self.ajouter.clone(),
            retirer: self.retirer.clone(),
        });
        self.attente.iter().cloned().chain(courante).collect()
    }
    /// Passe aux captures `choisies` : met de côté ce qui restait à appliquer, et rend ce qu'on
    /// avait déjà écrit pour elles. Vrai si une saisie vient d'être mise de côté.
    pub(super) fn changer_de_captures(&mut self, choisies: &[PathBuf]) -> bool {
        let gardee = self.saisie_a_garder();
        let ancienne = Saisie {
            captures: std::mem::take(&mut self.identites),
            modif: std::mem::take(&mut self.modif),
            ajouter: std::mem::take(&mut self.ajouter),
            retirer: std::mem::take(&mut self.retirer),
        };
        if gardee {
            self.attente.push(ancienne);
        }
        self.appliquee = None;
        self.identites = choisies.to_vec();
        let mut attente = self.attente.iter();
        if let Some(n) = attente.position(|s| memes(&s.captures, choisies)) {
            let s = self.attente.remove(n);
            (self.modif, self.ajouter, self.retirer) = (s.modif, s.ajouter, s.retirer);
        }
        gardee
    }
    /// Les captures d'une saisie ont pu changer de projet depuis.
    pub(super) fn suivre_les_deplacements(&mut self, racine: &Path, registre: &Registre) {
        let demandees = self.fermeture.iter_mut().flatten();
        for v in (self.attente.iter_mut().chain(demandees)).flat_map(|s| &mut s.captures) {
            if let Ok(cle) = catalogue::cle(racine, v)
                && let Some(la) = registre.deplacements.get(&cle)
                && !v.is_file()
            {
                *v = racine.join(la);
            }
        }
    }
}
impl Gestionnaire {
    /// Les saisies qui attendent d'autres captures que celles qu'on a choisies.
    pub(super) fn saisies_en_attente(&mut self, ui: &mut egui::Ui) {
        let t = &tr().classement;
        let mut geste = None;
        for (n, s) in self.classement.attente.iter().enumerate() {
            ui.group(|ui| {
                ui.set_width(ui.available_width());
                ui.strong(t.en_attente);
                match s.captures.as_slice() {
                    [seule] => ui.label(seule.file_stem().unwrap_or_default().to_string_lossy()),
                    autres => ui.label(format!("{} · {}", t.cibles, autres.len())),
                };
                ui.weak(description(&s.modif));
                ui.horizontal_wrapped(|ui| {
                    for (nom, reprendre) in [(t.reprendre, true), (t.abandonner, false)] {
                        if ui.button(nom).clicked() {
                            geste = Some((n, reprendre));
                        }
                    }
                });
            });
        }
        match geste {
            Some((n, true)) => self.reprendre_la_saisie(n),
            Some((n, false)) => drop(self.classement.attente.remove(n)),
            None => {}
        }
    }
    /// Choisit de nouveau les captures d'une saisie : elle leur revient à la passe suivante.
    fn reprendre_la_saisie(&mut self, n: usize) {
        let Some(inv) = &self.inventaire else { return };
        let connues: HashSet<_> = inv.captures.iter().map(|f| &f.visible).collect();
        let s = &mut self.classement.attente[n];
        let presentes: Vec<_> = s.captures.iter().filter(|v| connues.contains(v)).collect();
        if presentes.is_empty() {
            self.signaler(tr().classement.saisie_sans_capture);
            return;
        }
        s.captures = presentes.into_iter().cloned().collect();
        self.choisies.clone_from(&s.captures);
        // Un filtre ou un autre projet les cacherait, et déferait ce choix.
        let positions = &self.classement.positions;
        if !self.choisies.iter().all(|v| positions.contains_key(v)) {
            self.ouvrir_collection(Criteres::default());
        }
        self.defiler_vers_la_choisie = true;
    }
    /// Une note tapée et pas encore appliquée, pour un essai mené d'ailleurs.
    #[cfg(test)]
    pub(crate) fn taper_une_note(&mut self) {
        self.classement.identites = vec!["prise.png".into()];
        self.retaper_la_note("À joindre au ticket");
    }
    #[cfg(test)]
    pub(crate) fn retaper_la_note(&mut self, note: &str) {
        self.classement.modif.note = Some(note.into());
    }
    /// Vrai si fermer la fenêtre perdrait une saisie : la question se pose, et dit comment la
    /// garder. Fermer encore pendant qu'elle est à l'écran et que rien n'a changé l'abandonne.
    pub(in crate::gestionnaire) fn saisie_retient_la_fermeture(&mut self) -> bool {
        let p = &mut self.classement;
        let saisies = p.saisies_a_appliquer();
        if saisies.is_empty() || p.fermeture.as_ref() == Some(&saisies) {
            return false;
        }
        p.fermeture = Some(saisies);
        p.outil = Some(Outil::Classer);
        p.rapide = None;
        true
    }
    /// La question, au-dessus de la bibliothèque, tant qu'il reste une saisie à perdre.
    pub(in crate::gestionnaire) fn question_de_la_saisie(&mut self, ui: &mut egui::Ui) {
        if self.classement.fermeture.is_none() {
            return;
        }
        let t = &tr().classement;
        let mut posee = !self.classement.saisies_a_appliquer().is_empty();
        let mut abandon = false;
        if posee {
            let dit = if self.configuration.profils().confidentiel() {
                t.saisie_privee_a_la_fermeture
            } else {
                t.saisie_a_la_fermeture
            };
            let (oui, non) = (t.fermer_sans_appliquer, tr().direct.rester);
            egui::Panel::top("saisie-a-la-fermeture")
                .resizable(false)
                .show(ui, |ui| {
                    abandon = composants::question(ui, &mut posee, dit, oui, non)
                });
        }
        if abandon {
            let p = &mut self.classement;
            p.attente.clear();
            p.modif = Modification::default();
            self.reprendre_la_fermeture();
        }
        if !posee {
            self.classement.fermeture = None;
            self.ctx.request_repaint();
        }
    }
}
