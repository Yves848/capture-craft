use super::*;
use crate::langue::{Langue, courante};
use std::{fs, io::Write, path::Path};
fn ecrire(f: &Path, octets: &[u8]) -> Option<()> {
    let mut op = fs::OpenOptions::new();
    op.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        op.mode(0o600);
    }
    let mut flux = op.open(f).ok()?;
    if flux
        .write_all(octets)
        .and_then(|_| crate::disque::forcer(&flux))
        .is_err()
    {
        drop(flux);
        let _ = fs::remove_file(f);
        return None;
    }
    Some(())
}
fn champ(ui: &mut egui::Ui, nom: &str, s: &mut String) -> bool {
    ui.horizontal_wrapped(|ui| {
        ui.label(nom);
        ui.add(
            egui::TextEdit::singleline(s)
                .id_salt(("mesures", nom))
                .desired_width(135.)
                .char_limit(56),
        )
        .changed()
    })
    .inner
}
fn critere(ui: &mut egui::Ui, p: Propriete, v: &mut f64, tol: &mut f64) {
    let t = &tr().mesures;
    if let Propriete::Contraste { usage, aaa } = p {
        *v = usage.seuil(aaa).unwrap_or_default();
        *tol = 0.;
        ui.strong(format!(
            "{} ≥ {}",
            if aaa { "AAA" } else { "AA" },
            a_la_virgule(v)
        ));
    } else {
        if p != Propriete::Couleur {
            ui.horizontal_wrapped(|ui| {
                ui.label(t.exigence);
                ui.add(
                    egui::DragValue::new(v)
                        .speed(0.1)
                        .range(0.0..=1e8)
                        .decimales(),
                );
            });
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(t.tolerance);
            ui.add(
                egui::DragValue::new(tol)
                    .speed(0.1)
                    .range(0.0..=1e8)
                    .prefix("± ")
                    .decimales(),
            );
        });
    }
}
fn verdict(v: Verdict) -> &'static str {
    let t = &tr().mesures;
    match v {
        Verdict::Exact => t.exact,
        Verdict::Tolere => t.tolere,
        Verdict::Ecart => t.ecart,
        Verdict::NonVerifie => t.manque,
    }
}
fn motif(m: Motif) -> &'static str {
    let t = &tr().mesures;
    match m {
        Motif::Conflit => t.conflit,
        Motif::Densite => t.inconnu,
        Motif::Ambigu => t.ambigu,
        Motif::Absent => t.absent,
        Motif::Indetermine => t.indetermine,
        Motif::HorsChamp | Motif::Masque => t.partiel,
        Motif::Contexte => t.contexte_absent,
        Motif::Source => t.source,
        Motif::Conforme => t.exact,
        Motif::DansTolerance => t.tolere,
        Motif::HorsTolerance => t.ecart,
    }
}
fn contexte(ui: &mut egui::Ui, c: &mut Contexte) {
    let t = &tr().mesures;
    for (n, v) in [(t.theme, &mut c.theme), (t.etat, &mut c.etat)] {
        let mut s = v.clone().unwrap_or_default();
        if champ(ui, n, &mut s) {
            *v = (!s.is_empty()).then_some(s);
        }
    }
    ui.horizontal_wrapped(|ui| {
        ui.label(t.decalage);
        for (i, p) in c.decalage.iter_mut().enumerate() {
            ui.add(egui::DragValue::new(p).prefix(["x ", "y "][i]));
        }
    });
}
impl Inspecteur {
    fn reinitialiser(&mut self) {
        let z = self.vue.photo.zone();
        self.etalonnage = self.vue.contexte.echelle.unwrap_or(1.);
        self.selection = cote_initiale(z);
        self.tuiles.clear();
        self.active = None;
        self.groupe.clear();
        self.repere = [z.x, z.y];
        self.suggestions.clear();
        self.echantillons = [None, None];
        self.styles = [true, true];
        self.gradient = None;
        self.revue = None;
        self.brouillon = None;
        self.guides = [false; 2];
        self.point = 1;
    }
    pub(super) fn revenir(&mut self) {
        if let Some(v) = self.depart.take() {
            self.vue = v;
            self.reinitialiser();
        }
    }
    fn demander(&mut self, f: Fichier) {
        if self.dialogue.is_some() {
            return;
        }
        let t = &tr().mesures;
        let d = match f {
            Fichier::Sauver => Demande::enregistrer(t.sauver, "regles.json", "json"),
            Fichier::Ouvrir => Demande::ouvrir(t.ouvrir, "json", &["json"]),
            Fichier::Candidat => Demande::ouvrir(t.candidat, "json", &["json"]),
            Fichier::Rapport => Demande::dossier(t.rapport),
        };
        self.dialogue = Some(Dialogue::nouveau(d, f));
    }
    pub(super) fn traiter(&mut self, choix: Fichier, f: &Path, c: &Partage) -> Option<()> {
        match choix {
            Fichier::Ouvrir => {
                let p = Projet::lire(&fs::read_to_string(f).ok()?)?;
                self.projet = p;
                self.brouillon = None;
                self.revue = None;
                self.historique.clear();
                self.modifie = false;
            }
            Fichier::Sauver if !self.prive && self.projet.valide() => {
                ecrire(f, &serde_json::to_vec_pretty(&self.projet).ok()?)?;
                self.modifie = false;
                self.sortir = false;
                self.message = Some(tr().mesures.ecrit);
            }
            Fichier::Candidat => {
                let f = fs::canonicalize(f).ok()?;
                if !f.extension()?.eq_ignore_ascii_case("json") {
                    return None;
                }
                let ouvert = crate::fichiers::ouvrir(&f).ok()?;
                let autre = Vue {
                    photo: Observation::nouvelle(&ouvert.document, &ouvert.origine).ok()?,
                    doc: ouvert.document,
                    contexte: Contexte::default(),
                    lue: None,
                };
                let ancienne = std::mem::replace(&mut self.vue, autre);
                self.depart.get_or_insert(ancienne);
                self.reinitialiser();
            }
            Fichier::Rapport if !self.prive => {
                let r = &self.historique.get(self.revue?)?.revue;
                let dossier = f.join(format!("revue-{}-{}", r.revision, r.source));
                if dossier.exists() {
                    self.message = Some(tr().mesures.revue_deja_la);
                    return Some(());
                }
                let mut fichiers =
                    vec![("revue.json".to_owned(), serde_json::to_vec_pretty(r).ok()?)];
                let generation = c.generation();
                let tampon = c.tampon(ccraft_coeur::SortieDeLImage::Enregistrement);
                if tampon.change_l_image() || tampon.alerte() {
                    return None;
                }
                for (i, controle) in r.resultats.iter().enumerate() {
                    let systeme = r.contexte.systeme;
                    let image = controle.schema(systeme, courante() == Langue::Anglais)?;
                    partage::verifier_sortie(c, None, &image).ok()?;
                    fichiers.push((
                        format!("{:03}.png", i + 1),
                        ccraft_coeur::encoder_png(&image).ok()?,
                    ));
                }
                if generation != c.generation() || c.profils().confidentiel() {
                    return None;
                }
                fs::create_dir(&dossier).ok()?;
                let mut faits = vec![];
                for (nom, octets) in fichiers {
                    let chemin = dossier.join(nom);
                    if ecrire(&chemin, &octets).is_none() {
                        for f in faits {
                            let _ = fs::remove_file(f);
                        }
                        let _ = fs::remove_dir(&dossier);
                        return None;
                    }
                    faits.push(chemin);
                }
                self.message = Some(tr().mesures.ecrit);
            }
            _ => return None,
        }
        Some(())
    }
    pub(super) fn suivre(&mut self, ui: &egui::Ui, c: &Partage) {
        if let Some((choix, Some(f))) =
            dialogues::suivre(&mut self.dialogue, ui.ctx(), Place::Fenetre)
        {
            self.message = None;
            if self.traiter(choix, &f, c).is_none() {
                self.message = Some(tr().mesures.alerte);
            }
        }
    }
    fn enregistrer(&mut self, p: Projet) {
        let mut p = p;
        p.revision = self.projet.revision.saturating_add(1);
        self.projet = p;
        self.modifie = true;
        self.sortir = false;
        self.revue = None;
        self.message = None;
    }
    fn id(&self) -> String {
        (1..)
            .map(|i| format!("r{i}"))
            .find(|s| !self.projet.regles.iter().any(|r| &r.id == s))
            .unwrap()
    }
    pub(super) fn nouvelle_regle(&self) -> Regle {
        let c = &self.selection;
        let propriete = match c.axe {
            Axe::Horizontal | Axe::Zone => Propriete::Largeur,
            Axe::Vertical => Propriete::Hauteur,
            _ => Propriete::Distance,
        };
        Regle {
            id: self.id(),
            composant: "item".into(),
            active: true,
            propriete,
            a: c.a,
            b: c.b,
            echelle: c.echelle.or(self.vue.contexte.echelle),
            unite: if c.echelle.is_some() {
                Unite::Logique
            } else {
                Unite::Px
            },
            attendu: c.valeur().unwrap_or(0.),
            tolerance: 0.,
            teinte: None,
            origine: "mesure".into(),
            reference: Some(ccraft_coeur::guide::identite(&self.vue.doc)),
            exceptions: vec![],
        }
    }
    fn remplir(&mut self, ui: &mut egui::Ui) {
        let t = &tr().mesures;
        let Some((indice, mut r)) = self.brouillon.take() else {
            return;
        };
        champ(ui, t.identifiant, &mut r.id);
        champ(ui, t.composant, &mut r.composant);
        champ(ui, t.source, &mut r.origine);
        ui.strong(t.propriete);
        let avant = r.propriete;
        use Propriete::*;
        ui.horizontal_wrapped(|ui| {
            for (p, n) in [
                (Largeur, t.largeur),
                (Hauteur, t.hauteur),
                (Distance, t.libre),
                (AlignementX, t.alignement_x),
                (AlignementY, t.alignement_y),
                (Taille, t.taille),
                (Base, t.base),
                (Rayon, t.rayon),
                (Interligne, t.interligne),
                (Couleur, t.couleurs),
            ] {
                ui.selectable_value(&mut r.propriete, p, n);
            }
            if let Some(usage) = self.usage {
                for aaa in [false, true] {
                    if usage.seuil(aaa).is_some() {
                        ui.selectable_value(
                            &mut r.propriete,
                            Contraste { usage, aaa },
                            if aaa { "AAA" } else { "AA" },
                        );
                    }
                }
            } else if ui.button(t.contraste).clicked() {
                self.onglet = Onglet::Contraste;
                self.message = Some(t.categorie);
            }
        });
        if avant != r.propriete {
            r.teinte = None;
            r.exceptions.clear();
            r.tolerance = 0.;
            match r.propriete {
                Couleur => {
                    r.teinte = Some(self.couleurs[0]);
                    r.attendu = 0.;
                    r.unite = Unite::Canal;
                }
                Contraste { .. } => {
                    r.unite = Unite::Rapport;
                }
                _ => {
                    r.unite = if self.selection.echelle.is_some() {
                        Unite::Logique
                    } else {
                        Unite::Px
                    }
                }
            }
        }
        if r.propriete.estimation() {
            ui.weak(t.estimation);
        }
        if let Some(c) = r.teinte {
            ui.label(c.to_string());
        }
        if r.propriete.longueur() {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut r.unite, Unite::Px, "px");
                if r.echelle.is_some() {
                    ui.selectable_value(&mut r.unite, Unite::Logique, t.logique);
                }
            });
        }
        if ui.button(t.observer).clicked() {
            r.a = self.selection.a;
            r.b = self.selection.b;
            r.echelle = self.vue.contexte.echelle;
            if matches!(r.propriete, Couleur | Contraste { .. }) {
                for (i, p) in [&mut r.a, &mut r.b].into_iter().enumerate() {
                    if let Some(e) = &self.echantillons[i] {
                        *p = [e.zone.x + e.zone.largeur / 2, e.zone.y + e.zone.hauteur / 2];
                    }
                }
            }
            r.reference = Some(ccraft_coeur::guide::identite(&self.vue.doc));
        }
        ui.monospace(format!("{} {:?}   {} {:?}", "A", r.a, "B", r.b));
        critere(ui, r.propriete, &mut r.attendu, &mut r.tolerance);
        let c = &self.vue.contexte;
        if bouton(
            ui,
            t.exception,
            c.systeme.is_some() || c.etat.is_some() || c.theme.is_some(),
        ) {
            r.exceptions.push(Exception {
                systeme: c.systeme,
                theme: c.theme.clone(),
                etat: c.etat.clone(),
                attendu: r.attendu,
                tolerance: r.tolerance,
            });
        }
        let mut enlever = None;
        for (i, e) in r.exceptions.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                systeme(ui, &mut e.systeme);
                for (label, v) in [(t.theme, &mut e.theme), (t.etat, &mut e.etat)] {
                    let mut s = v.clone().unwrap_or_default();
                    if champ(ui, label, &mut s) {
                        *v = (!s.is_empty()).then_some(s)
                    }
                }
                critere(ui, r.propriete, &mut e.attendu, &mut e.tolerance);
                if ui.small_button(t.supprimer).clicked() {
                    enlever = Some(i)
                }
            });
        }
        if let Some(i) = enlever {
            r.exceptions.remove(i);
        }
        let mut p = self.projet.clone();
        if let Some(i) = indice {
            p.regles[i] = r.clone()
        } else {
            p.regles.push(r.clone())
        }
        if let Some(revue) = p.verifier(0, Some(&self.vue.photo), c.clone())
            && let Some(s) = revue.resultats.iter().find(|x| x.id == r.id)
        {
            ui.strong(verdict(s.verdict));
            if let Some(m) = s.mesure {
                ui.label(a_la_virgule(format_args!("{m:.3}")));
            } else {
                ui.weak(motif(s.motif));
            }
        } else if !p.valide() {
            ui.weak(t.invalide);
        }
        if bouton(ui, t.creer, p.valide()) {
            self.enregistrer(p);
            return;
        }
        if ui.button(t.annuler).clicked() {
            return;
        }
        self.brouillon = Some((indice, r));
    }
    pub(super) fn regles(&mut self, ui: &mut egui::Ui) {
        let t = &tr().mesures;
        self.densite(ui);
        contexte(ui, &mut self.vue.contexte);
        ui.separator();
        if self.brouillon.is_some() {
            self.remplir(ui);
            return;
        }
        if champ(ui, t.projet, &mut self.projet.projet) {
            self.modifie = true;
            self.sortir = false;
            self.revue = None;
            self.historique.clear();
        }
        ui.horizontal_wrapped(|ui| {
            if bouton(ui, t.ouvrir, !self.modifie) {
                self.demander(Fichier::Ouvrir)
            }
            if bouton(ui, t.sauver, self.projet.valide() && !self.prive) {
                self.demander(Fichier::Sauver)
            }
            if bouton(ui, t.candidat, true) {
                self.demander(Fichier::Candidat)
            }
        });
        ui.separator();
        ui.strong(format!("{} {}", t.revision, self.projet.revision));
        let mut maj = None;
        let prochain = self.id();
        for (i, r) in self.projet.regles.iter().enumerate() {
            ui.push_id(i, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let mut active = r.active;
                    if ui
                        .checkbox(&mut active, format!("{} · {}", r.id, r.composant))
                        .changed()
                    {
                        let mut p = self.projet.clone();
                        p.regles[i].active = active;
                        maj = Some(p);
                    }
                    if ui.small_button(t.modifier).clicked() {
                        self.brouillon = Some((Some(i), r.clone()));
                    }
                    if ui.small_button(t.dupliquer).clicked() {
                        let mut r = r.clone();
                        r.id = prochain.clone();
                        self.brouillon = Some((None, r));
                    }
                    if ui.small_button("×").on_hover_text(t.supprimer).clicked() {
                        let mut p = self.projet.clone();
                        p.regles.remove(i);
                        maj = Some(p);
                    }
                });
            });
        }
        if let Some(p) = maj {
            self.enregistrer(p)
        }
        if ui.button(t.regle).clicked() {
            self.brouillon = Some((None, self.nouvelle_regle()));
        }
        if bouton(
            ui,
            t.relire,
            self.projet.valide() && self.projet.regles.iter().any(|r| r.active),
        ) {
            if let Some(r) = self.projet.verifier(
                self.historique.len() + 1,
                Some(&self.vue.photo),
                self.vue.contexte.clone(),
            ) {
                self.revue = Some(self.historique.len());
                let fichier = std::path::Path::new(&self.vue.doc.origine.fichier);
                self.historique.push(Passee {
                    revue: r,
                    capture: self.vue.capture(),
                    nom: fichier
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned(),
                    heure: chrono::Local::now().format("%H:%M").to_string(),
                });
            } else {
                self.message = Some(t.invalide);
            }
        }
        if self.historique.is_empty() {
            return;
        }
        ui.separator();
        ui.strong(t.conserver);
        for (i, p) in self.historique.iter().enumerate() {
            let mut mots = vec![(i + 1).to_string(), p.nom.clone()];
            mots.extend(p.revue.contexte.systeme.map(|s| nom_du_systeme(s).into()));
            mots.extend([p.heure.clone(), format!("v{}", p.revue.revision)]);
            ui.selectable_value(&mut self.revue, Some(i), mots.join(" · "));
        }
        if let Some(i) = self.revue {
            let p = &self.historique[i];
            let r = &p.revue;
            let ouverte = p.capture == self.vue.capture();
            if !ouverte {
                ui.label((t.revue_ailleurs)(&p.nom));
            }
            for x in &r.resultats {
                ui.strong(format!("{} · {}", x.id, verdict(x.verdict)));
                if let Some(v) = x.mesure {
                    ui.label(a_la_virgule(format_args!(
                        "{v:.3}   /   {:.3} ± {:.3}",
                        x.attendu, x.tolerance
                    )));
                } else {
                    ui.weak(motif(x.motif));
                }
                if let Some(e) = x.exception {
                    ui.weak(format!("{} {e}", t.exception));
                }
                if let Some([a, b]) = x.points
                    && ui
                        .add_enabled(
                            ouverte,
                            egui::Button::new(format!("{} {a:?}  {} {b:?}", "A", "B")).small(),
                        )
                        .clicked()
                {
                    self.selection.a = a;
                    self.selection.b = b;
                    self.selection.axe = Axe::Libre;
                }
            }
            if bouton(ui, t.rapport, !self.prive) {
                self.demander(Fichier::Rapport)
            }
        }
    }
}
