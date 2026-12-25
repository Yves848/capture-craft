use super::*;
use ccraft_coeur::decoder_png;
use std::{fs, io::Write, path::Path};
fn enregistrer(f: &Path, octets: &[u8]) -> Resultat<()> {
    let mut options = fs::OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut flux = options.open(f).map_err(|_| Refus::Fichier)?;
    if flux
        .write_all(octets)
        .and_then(|_| crate::disque::forcer(&flux))
        .is_err()
    {
        drop(flux);
        let _ = fs::remove_file(f);
        return Err(Refus::Fichier);
    }
    Ok(())
}
/// Pourquoi ce fichier ne s'ouvre pas comme nouvelle capture, et lequel choisir : une image
/// d'origine montre ce que cachent les masques de son document.
fn original(chemin: &Path) -> Option<String> {
    let t = &tr().maquette;
    if chemin
        .components()
        .any(|c| c.as_os_str().eq_ignore_ascii_case(".originaux"))
    {
        return Some(t.originaux.into());
    }
    let document = chemin
        .extension()
        .filter(|s| s.eq_ignore_ascii_case("png"))
        .and_then(|_| crate::bibliotheque::document_d_origine(chemin))?;
    Some((t.a_un_document)(&document.file_name()?.to_string_lossy()))
}
impl Atelier {
    pub(super) fn demander(&mut self, action: Demarche, c: &Partage) {
        if self.dialogue.is_some() {
            return;
        }
        let t = &tr().maquette;
        let demande = match action {
            Demarche::Ouvrir => Demande::ouvrir(t.ouvrir, "json", &["json"]),
            Demarche::Sauver => Demande::enregistrer(t.enregistrer, "maquette.json", "json"),
            Demarche::Candidate => Demande::ouvrir(t.suivi, "png/json", &["png", "json"]),
            Demarche::Exporter => Demande::dossier(t.sortie),
        };
        self.dialogue = Some(Dialogue::nouveau(demande, (action, c.generation())));
    }
    fn exporter(&self, parent: &Path, c: &Partage, generation: u64) -> Resultat<()> {
        let a = self.apercu.as_ref().ok_or(Refus::Revision)?;
        let tampon = c.tampon(SortieDeLImage::Enregistrement);
        if self.prive
            || tampon.change_l_image()
            || tampon.alerte()
            || Operation::texte_sensible(&a.texte)
        {
            return Err(Refus::Confidentiel);
        }
        for (i, (image, _)) in a.images.iter().enumerate() {
            let scene = if i == 2 {
                self.nouvelle.as_deref().ok_or(Refus::Source)?
            } else {
                &self.scene
            };
            partage::verifier_sortie(c, Some(scene.document()), image)
                .map_err(|_| Refus::Confidentiel)?;
        }
        let titre = if a.dossier.controle.is_some() {
            "controle"
        } else {
            "ticket"
        };
        let destination = parent.join(format!("{titre}-{}", self.variante().id));
        if destination.exists() {
            return Err(Refus::Fichier);
        }
        let temp = parent.join(format!(
            ".{titre}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        fs::create_dir(&temp).map_err(|_| Refus::Fichier)?;
        let ecrire = || {
            for f in &a.dossier.fichiers {
                if f.nom.ends_with(".md") {
                    enregistrer(&temp.join(f.nom), a.texte.as_bytes())?;
                } else {
                    enregistrer(&temp.join(f.nom), &f.octets)?
                }
            }
            if generation != c.generation() || destination.exists() {
                return Err(Refus::Revision);
            }
            crate::disque::renommer(&temp, &destination).map_err(|_| Refus::Fichier)
        };
        let r = ecrire();
        if r.is_err() {
            let _ = fs::remove_dir_all(&temp);
        }
        r
    }
    pub(super) fn appliquer(
        &mut self,
        f: &Path,
        c: &Partage,
        demarche: Demarche,
        generation: u64,
    ) -> Resultat<()> {
        if generation != c.generation() {
            return Err(Refus::Revision);
        }
        match demarche {
            Demarche::Ouvrir => {
                let mut p = Projet::lire(&fs::read_to_string(f).map_err(|_| Refus::Fichier)?)?;
                let changee = p.rattacher(&self.scene)?;
                self.active = 0;
                self.reference = 0;
                self.selection = None;
                self.projet = p;
                self.retirees.clear();
                self.invalider();
                self.modifie = changee.is_some();
                self.message = changee.as_ref().map(|_| {
                    let t = &tr().maquette;
                    let touchees = self
                        .projet
                        .variantes
                        .iter()
                        .flat_map(|v| &v.etat().operations)
                        .filter(|o| o.active && !self.scene.permet(o))
                        .count();
                    if touchees == 0 {
                        t.rattachee.to_owned()
                    } else {
                        format!("{} {}", t.rattachee, (t.touchees)(touchees))
                    }
                });
                self.a_revoir = changee.unwrap_or_default();
            }
            Demarche::Candidate => {
                let chemin = fs::canonicalize(f).map_err(|_| Refus::Source)?;
                if let Some(raison) = original(&chemin) {
                    self.message = Some(raison);
                    return Ok(());
                }
                let ouvert = crate::fichiers::ouvrir(&chemin).map_err(|_| Refus::Fichier)?;
                self.nouvelle = Some(Arc::new(Scene::nouvelle(
                    &ouvert.document,
                    (*ouvert.origine).clone(),
                )?));
                self.vue = Vue::Nouvelle;
                self.invalider();
            }
            Demarche::Sauver => {
                if self.prive {
                    return Err(Refus::Confidentiel);
                }
                enregistrer(f, self.projet.ecrire()?.as_bytes())?;
                self.modifie = false;
                self.sortir = false;
                self.message = Some(tr().maquette.ecrit.into());
            }
            Demarche::Exporter => {
                self.exporter(f, c, generation)?;
                self.message = Some(tr().maquette.ecrit.into());
            }
        }
        Ok(())
    }
    pub(super) fn suivre_dialogue(&mut self, ui: &egui::Ui, c: &Partage) {
        if let Some(((d, g), Some(chemin))) =
            dialogues::suivre(&mut self.dialogue, ui.ctx(), Place::Fenetre)
        {
            let r = self.appliquer(&chemin, c, d, g);
            self.essayer(r)
        }
    }
    pub(super) fn preparer(&mut self, ui: &egui::Ui, mode: Sortie) -> Resultat<()> {
        let d = self.produire(self.variante().id, mode)?;
        let mut images = vec![];
        for fichier in d.fichiers.iter().filter(|f| f.nom.ends_with(".png")) {
            let image = decoder_png(&fichier.octets)
                .map_err(|_| Refus::Rendu)?
                .image;
            let tuiles = partage::charger(ui.ctx(), &image);
            images.push((image, tuiles))
        }
        let texte = d
            .fichiers
            .iter()
            .find(|f| f.nom.ends_with(".md"))
            .map(|f| String::from_utf8_lossy(&f.octets).into_owned())
            .unwrap_or_default();
        self.message = None;
        self.apercu = Some(Apercu {
            dossier: d,
            images,
            index: 0,
            largeur: (ui.available_width() - (ui.available_width() * 0.36).clamp(250., 430.) - 24.)
                .clamp(240., 1120.),
            texte,
        });
        Ok(())
    }
    pub(super) fn montrer_apercu(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().maquette;
        let a = self.apercu.as_mut().unwrap();
        let mut retour = false;
        let mut exporter = false;
        ui.horizontal_wrapped(|ui| {
            ui.heading(if a.dossier.controle.is_some() {
                t.controle_titre
            } else {
                t.ticket
            });
            for (i, nom) in [t.observer, t.proposer, t.nouvelle]
                .iter()
                .take(a.images.len())
                .enumerate()
            {
                ui.selectable_value(&mut a.index, i, *nom);
            }
            retour = ui.button(t.fermer).clicked();
            exporter = crate::composants::bouton_principal(
                ui,
                None,
                t.sortie,
                !self.prive && self.dialogue.is_none() && !Operation::texte_sensible(&a.texte),
                None,
                None,
            )
            .clicked();
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(t.format);
            ui.label(t.lecture);
            ui.add(
                egui::Slider::new(&mut a.largeur, 240.0..=2400.0)
                    .suffix(" px")
                    .decimales(),
            );
        });
        if let Some(m) = &self.message {
            ui.label(m);
        }
        ui.separator();
        let place = ui.available_size();
        let hauteur = place.y.max(160.);
        let texte = (place.x * 0.36).clamp(250., 430.);
        ui.horizontal_top(|ui| {
            egui::ScrollArea::both()
                .id_salt("images-ticket")
                .max_width((place.x - texte - 18.).max(96.))
                .max_height(hauteur)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let (image, tuiles) = &a.images[a.index];
                    let k = a.largeur / image.largeur() as f32;
                    let (r, _) = ui.allocate_exact_size(
                        Vec2::new(a.largeur, image.hauteur() as f32 * k),
                        Sense::hover(),
                    );
                    toile::peindre(ui, tuiles, r, k);
                });
            ui.allocate_ui_with_layout(
                Vec2::new(texte, hauteur),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("markdown-ticket")
                        .max_height(hauteur)
                        .show(ui, |ui| {
                            ui.set_width((ui.available_width() - 8.).max(60.));
                            if let Some(bilan) = &a.dossier.controle {
                                ui.label(t.controle_manuel);
                                for (v, nom) in [
                                    (Verdict::Conforme, t.conforme),
                                    (Verdict::Ecart, t.ecart),
                                    (Verdict::NonVerifie, t.absent),
                                ] {
                                    let n =
                                        bilan.criteres.iter().filter(|e| e.verdict == v).count();
                                    ui.strong(format!("{nom} · {n}"));
                                }
                                ui.strong(t.explication);
                                ui.add(
                                    egui::TextEdit::multiline(&mut a.texte)
                                        .id_salt("explication")
                                        .code_editor()
                                        .desired_rows(16)
                                        .desired_width(f32::INFINITY),
                                );
                                if Operation::texte_sensible(&a.texte) {
                                    ui.colored_label(apparence::jetons().erreur, t.confidentiel);
                                }
                            } else {
                                ui.add(
                                    egui::Label::new(egui::RichText::new(&a.texte).monospace())
                                        .wrap(),
                                );
                            }
                        });
                },
            );
        });
        if retour && self.dialogue.is_none() {
            self.apercu = None
        }
        if exporter {
            self.demander(Demarche::Exporter, c)
        }
    }
}
