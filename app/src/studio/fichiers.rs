use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
fn lier(f: &Path) -> Resultat<PathBuf> {
    let f = f.canonicalize().map_err(|_| Incident::Source)?;
    if f.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
        if crate::bibliotheque::document_d_origine(&f).is_some() {
            return Err(Incident::Protection);
        }
        if let Some(d) = crate::bibliotheque::document_de_l_image(&f) {
            return Ok(d);
        }
    }
    Ok(f)
}
fn dates(c: &Composition, base: &Path) -> Vec<(PathBuf, Option<crate::bibliotheque::Signature>)> {
    let mut v = vec![];
    for r in &c.ressources {
        if r.chemin.as_os_str().is_empty() {
            continue;
        }
        let p = base.join(&r.chemin);
        if p.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("json"))
            && let Ok(t) = std::fs::read_to_string(&p)
            && let Ok(d) = Document::lire(&t)
            && let Some(parent) = p.parent()
        {
            let q = parent.join(d.origine.fichier);
            v.push((q.clone(), crate::bibliotheque::signature(&q)));
        }
        v.push((p.clone(), crate::bibliotheque::signature(&p)));
    }
    v
}
impl Atelier {
    pub(super) fn dates(&self) -> Vec<(PathBuf, Option<crate::bibliotheque::Signature>)> {
        dates(&self.projet.actuel, &self.racine)
    }
    pub(super) fn actualiser(&mut self) {
        let s = &self.projet.actuel;
        let mut images = disque::charger_tout(s, &self.racine);
        for r in s
            .ressources
            .iter()
            .filter(|r| r.chemin.as_os_str().is_empty())
        {
            if let Some(p) = self
                .images
                .get(&r.id)
                .filter(|p| p.empreinte == r.empreinte)
            {
                images.insert(r.id, p.clone());
            }
        }
        self.images = images;
        self.signatures = self.dates();
        self.invalider();
        self.lot = None;
        self.propositions.clear();
    }
    pub(super) fn demander(&mut self, choix: Fichier) {
        if self.dialogue.is_some() {
            return;
        }
        let t = &tr().studio;
        let d = match choix {
            Fichier::Sauver => Demande::enregistrer(t.sauver, "studio.json", "json"),
            Fichier::Modele => Demande::enregistrer(t.sauver_modele, "modele.json", "json"),
            Fichier::Palette => Demande::ouvrir(t.importer, "json", &["json"]),
            Fichier::Ouvrir => Demande::ouvrir(t.ouvrir, "json", &["json"]),
            Fichier::Sortie => Demande::dossier(t.exporter),
            Fichier::Ressources => Demande::dossier(t.telecharger),
            _ => Demande::ouvrir(t.ajouter, "png/json", &["png", "json"]),
        };
        self.dialogue = Some(Dialogue::nouveau(d, choix))
    }
    fn enregistrer(&self, f: &Path, modele: bool, collecter: bool) -> Resultat<()> {
        if self.prive {
            return Err(Incident::Protection);
        }
        let mut p = if modele {
            self.projet.actuel.modele()
        } else {
            self.projet.clone()
        };
        let dossier = if collecter {
            f.join(format!("{}-studio", p.actuel.nom))
        } else {
            f.parent().ok_or(Incident::Destination)?.to_path_buf()
        };
        if collecter {
            std::fs::create_dir(&dossier).map_err(|_| Incident::Destination)?;
        }
        let mut copiees = BTreeSet::new();
        for c in p
            .passe
            .iter_mut()
            .chain(&mut p.futur)
            .chain([&mut p.actuel])
        {
            for r in &mut c.ressources {
                if r.chemin.as_os_str().is_empty() {
                    return Err(Incident::Source);
                }
                let chemin = self.racine.join(&r.chemin);
                if collecter && r.usage != Usage::Capture {
                    let nom = format!("{}.png", r.empreinte);
                    if copiees.insert(nom.clone()) {
                        let source = disque::charger(&chemin)?;
                        if source.empreinte != r.empreinte {
                            return Err(Incident::Changement);
                        }
                        if chemin
                            .extension()
                            .is_none_or(|e| !e.eq_ignore_ascii_case("png"))
                        {
                            return Err(Incident::Ressource);
                        }
                        disque::ecrire(
                            &dossier.join(&nom),
                            &std::fs::read(&chemin).map_err(|_| Incident::Source)?,
                        )?;
                    }
                    r.chemin = nom.into();
                } else {
                    r.chemin = chemin
                        .strip_prefix(&dossier)
                        .unwrap_or(&chemin)
                        .to_path_buf();
                }
            }
        }
        let sortie = if collecter {
            dossier.join("studio.json")
        } else {
            f.to_path_buf()
        };
        let texte = serde_json::to_string_pretty(&p).map_err(|_| Incident::Format)?;
        if Projet::lire(&texte).is_none() {
            return Err(Incident::Format);
        }
        disque::ecrire(&sortie, texte.as_bytes())?;
        if !modele {
            for k in p.actuel.cles() {
                let Ok(places) = p.actuel.places(&k) else {
                    continue;
                };
                for (b, _) in places {
                    let Some(id) = b.contenu(&k.langue).and_then(|c| c.ressource) else {
                        continue;
                    };
                    let Some(source) = p
                        .actuel
                        .ressources
                        .iter()
                        .find(|r| r.id == id && r.usage == Usage::Capture)
                    else {
                        continue;
                    };
                    let chemin = crate::catalogue::resoudre(&dossier.join(&source.chemin));
                    if let Some((r, f)) = crate::bibliotheque::localiser(&chemin) {
                        let usage = ccraft_coeur::classement::Usage {
                            document: sortie.clone(),
                            lieu: format!("{} · {} · {} · {}", k.page, k.format, k.langue, b.id),
                            genre: ccraft_coeur::classement::Lien::Studio,
                            version: source.empreinte.clone(),
                            approuve: None,
                        };
                        crate::catalogue::rattacher(&r, &f, usage)
                            .map_err(|_| Incident::Destination)?;
                    }
                }
            }
        }
        Ok(())
    }
    fn charger(&mut self, choix: Fichier, f: &Path) -> Resultat<()> {
        let t = &tr().studio;
        match choix {
            Fichier::Ouvrir => {
                let (p, racine) = disque::ouvrir(f)?;
                self.projet = p;
                self.racine = racine;
                self.page = 0;
                self.format = 0;
                self.langue = 0;
                self.debut = None;
                self.selection.clear();
                self.actualiser();
                self.fermer = false;
                self.modifie = false;
                self.avis = None;
                return Ok(());
            }
            Fichier::Sauver | Fichier::Ressources | Fichier::Modele => {
                if !matches!(choix, Fichier::Modele)
                    && self
                        .projet
                        .actuel
                        .ressources
                        .iter()
                        .any(|r| r.chemin.as_os_str().is_empty())
                {
                    self.avis = Some(t.non_enregistre);
                    return Ok(());
                }
                self.enregistrer(
                    f,
                    matches!(choix, Fichier::Modele),
                    matches!(choix, Fichier::Ressources),
                )?;
                if !matches!(choix, Fichier::Modele) {
                    self.fermer = false;
                    self.modifie = false;
                }
                self.avis = Some(t.ecrit);
                return Ok(());
            }
            Fichier::Sortie => return Err(Incident::Destination),
            _ => {}
        }
        let avant = self.projet.actuel.clone();
        let k = self.cle();
        self.propositions.clear();
        match choix {
            Fichier::Palette => {
                let v: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(f).map_err(|_| Incident::Ressource)?)
                        .map_err(|_| Incident::Format)?;
                if v["format"] != "capture-craft/palette"
                    || v["version"] != 1
                    || v["espace"] != "sRGB"
                {
                    return Err(Incident::Format);
                }
                let couleurs = v["couleurs"]
                    .as_array()
                    .filter(|v| !v.is_empty())
                    .ok_or(Incident::Format)?;
                let mut palette = self.projet.actuel.charte.couleurs;
                for (i, c) in couleurs.iter().take(5).enumerate() {
                    palette[i] = c["hex"]
                        .as_str()
                        .ok_or(Incident::Format)?
                        .parse()
                        .map_err(|_| Incident::Format)?;
                }
                self.projet.actuel.charte.couleurs = palette;
                self.projet.actuel.charte.revision += 1;
            }
            Fichier::Ajouter(u) => {
                let chemin = lier(f)?;
                let s = disque::charger(&chemin)?;
                self.ajouter(chemin, s, u);
            }
            Fichier::Remplacer(id) => {
                let chemin = lier(f)?;
                let s = disque::charger(&chemin)?;
                let p = &mut self.projet.actuel;
                let r = p
                    .ressources
                    .iter()
                    .find(|r| r.id == id)
                    .ok_or(Incident::Source)?
                    .clone();
                if let Some(ancienne) = self.images.get(&id).filter(|s| s.empreinte == r.empreinte)
                {
                    let blocs = &p.pages[self.page].blocs;
                    for b in blocs {
                        if let Nature::Detail(parent) = b.nature
                            && blocs
                                .iter()
                                .find(|v| v.id == parent)
                                .and_then(|v| v.contenu(&k.langue))
                                .and_then(|c| c.ressource)
                                == Some(id)
                            && let Some(z) = b.contenu(&k.langue).and_then(|c| c.cible)
                        {
                            self.propositions
                                .extend(ancienne.retrouver(&s, z).into_iter().map(|z| (b.id, z)));
                        }
                    }
                }
                p.remplacer(
                    id,
                    Ressource {
                        chemin,
                        empreinte: s.empreinte.clone(),
                        ..r
                    },
                );
                self.images.insert(id, Arc::new(s));
            }
            Fichier::Localiser(id) => {
                let chemin = lier(f)?;
                let s = disque::charger(&chemin)?;
                let p = &mut self.projet.actuel;
                let num = p.numero();
                let b = p.pages[self.page]
                    .blocs
                    .iter_mut()
                    .chain(&mut p.communs)
                    .find(|b| b.id == id)
                    .ok_or(Incident::Source)?;
                let usage = if b.nature == Nature::Logo {
                    Usage::Logo
                } else {
                    Usage::Capture
                };
                b.associer(Contenu {
                    langue: k.langue.clone(),
                    ressource: Some(num),
                    ..Default::default()
                });
                p.ressources.push(Ressource {
                    id: num,
                    chemin,
                    usage,
                    langue: Some(k.langue),
                    empreinte: s.empreinte.clone(),
                });
                self.images.insert(num, Arc::new(s));
                let page = &mut p.pages[self.page];
                for b in page
                    .blocs
                    .iter_mut()
                    .chain(&mut p.communs)
                    .filter(|b| b.nature == Nature::Detail(id))
                {
                    if let Some(mut c) = b.contenu(&p.langues[self.langue]).cloned() {
                        c.langue = p.langues[self.langue].clone();
                        c.confirme = false;
                        b.associer(c);
                    }
                }
            }
            _ => return Err(Incident::Format),
        }
        let n = std::mem::replace(&mut self.projet.actuel, avant);
        if !n.valide() {
            return Err(Incident::Format);
        }
        self.projet.modifier(n);
        self.signatures = self.dates();
        self.modifie = true;
        self.invalider();
        Ok(())
    }
    pub(super) fn suivre(&mut self, ui: &egui::Ui, c: &Partage) {
        if let Some((choix, Some(f))) =
            dialogues::suivre(&mut self.dialogue, ui.ctx(), Place::Fenetre)
        {
            self.avis = None;
            if matches!(choix, Fichier::Sortie) {
                self.lancer(Some(f), c, ui)
            } else if let Err(e) = self.charger(choix, &f) {
                self.erreur(e)
            }
        }
        if self.dernier.elapsed() > Duration::from_millis(750) {
            if self.dates() != self.signatures {
                if let Some(e) = &self.export {
                    e.annuler.store(true, Ordering::Relaxed);
                }
                self.actualiser();
                self.erreur(Incident::Changement);
            }
            self.dernier = Instant::now();
        }
        ui.ctx().request_repaint_after(Duration::from_secs(1));
    }
    pub(super) fn lancer(&mut self, sortie: Option<PathBuf>, c: &Partage, ui: &egui::Ui) {
        if self.export.is_some() {
            return;
        }
        if sortie.is_some() && self.prive {
            self.erreur(Incident::Protection);
            return;
        }
        let s = self.projet.actuel.clone();
        let images = self.images.clone();
        let racine = self.racine.clone();
        let cles: Vec<_> = s
            .cles()
            .into_iter()
            .filter(|k| self.choix.contains(k))
            .collect();
        let partiel = self.partiel;
        let c = c.clone();
        let generation = c.generation();
        let signatures = self.signatures.clone();
        let ctx = ui.ctx().clone();
        let hote = ctx.viewport_id();
        let (tx, lecture) = mpsc::channel();
        let annuler = Arc::new(AtomicBool::new(false));
        let stop = annuler.clone();
        std::thread::spawn(move || {
            let autoriser = |image: &ImageRvba| {
                if stop.load(Ordering::Relaxed) {
                    return Err(Incident::Interrompu);
                }
                if c.generation() != generation || c.profils().confidentiel() {
                    return Err(Incident::Protection);
                }
                if dates(&s, &racine) != signatures {
                    return Err(Incident::Changement);
                }
                let tampon = c.tampon(ccraft_coeur::SortieDeLImage::Enregistrement);
                if tampon.change_l_image() || tampon.alerte() {
                    return Err(Incident::Protection);
                }
                partage::verifier_sortie(&c, None, image).map_err(|_| Incident::Protection)
            };
            let mut miniatures = Miniatures::new();
            let lot = if sortie.is_none() {
                let mut lot = vec![];
                for k in &cles {
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let (etat, rendu) = s.sortie(k, &images);
                    if miniatures.len() < 96
                        && let Some(image) =
                            rendu.or_else(|| s.rendre(k, &images).ok().map(|r| r.image))
                    {
                        let kx = (260. / image.largeur() as f32)
                            .min(178. / image.hauteur() as f32)
                            .min(1.);
                        let w = (image.largeur() as f32 * kx).round().max(1.) as usize;
                        let h = (image.hauteur() as f32 * kx).round().max(1.) as usize;
                        let mut pixels = Vec::with_capacity(w * h * 4);
                        for y in 0..h {
                            for x in 0..w {
                                pixels.extend(image.pixel(
                                    (x * image.largeur() as usize / w) as u32,
                                    (y * image.hauteur() as usize / h) as u32,
                                ));
                            }
                        }
                        miniatures.insert(
                            k.clone(),
                            ctx.load_texture(
                                "studio",
                                egui::ColorImage::from_rgba_unmultiplied([w, h], &pixels),
                                egui::TextureOptions::LINEAR,
                            ),
                        );
                    }
                    lot.push(etat);
                }
                lot
            } else {
                disque::executer(&s, &images, &cles, sortie.as_deref(), partiel, autoriser)
            };
            let _ = tx.send((lot, miniatures));
            ctx.request_repaint_of(hote);
        });
        self.export = Some(Export { lecture, annuler });
    }
    pub(super) fn montrer_lot(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().studio;
        if let Some(e) = &self.export {
            match e.lecture.try_recv() {
                Ok((lot, miniatures)) => {
                    if !miniatures.is_empty() {
                        self.miniatures = miniatures;
                    }
                    if !e.annuler.load(Ordering::Relaxed) {
                        self.lot = Some(lot);
                    } else {
                        self.lot = None;
                        self.avis = Some(t.arrete);
                    }
                    self.export = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.export = None;
                    self.erreur(Incident::Interrompu);
                    return;
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ui.spinner();
                    if ui.button(t.annuler).clicked() {
                        e.annuler.store(true, Ordering::Relaxed);
                    }
                    return;
                }
            }
        }
        ui.heading(t.lot);
        let mut ouvrir = None;
        ui.horizontal_wrapped(|ui| {
            if ui.button(t.apercu).clicked() {
                self.lot = None;
            }
            if ui.button(t.controle).clicked() {
                self.choix = self.projet.actuel.cles().into_iter().collect();
            }
            ui.checkbox(&mut self.partiel, t.partiel);
            if bouton(ui, t.exporter, !self.prive && !self.choix.is_empty()) {
                self.demander(Fichier::Sortie);
            }
            if self.prive {
                ui.weak(t.prive);
            }
        });
        if let Some(lot) = &self.lot {
            egui::ScrollArea::vertical().show(ui, |ui| {
                for s in lot {
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        if let Some(tex) = self.miniatures.get(&s.cle)
                            && ui
                                .add(
                                    egui::Image::new((tex.id(), tex.size_vec2() * 0.7))
                                        .sense(Sense::click()),
                                )
                                .clicked()
                        {
                            ouvrir = Some(s.cle.clone());
                        }
                        let mut v = self.choix.contains(&s.cle);
                        if ui
                            .checkbox(
                                &mut v,
                                format!(
                                    "{} {} · {} · {}",
                                    t.page, s.rang, s.cle.format, s.cle.langue
                                ),
                            )
                            .changed()
                        {
                            if v {
                                self.choix.insert(s.cle.clone());
                            } else {
                                self.choix.remove(&s.cle);
                            }
                        }
                        ui.label(format!("{} × {}", s.dimensions[0], s.dimensions[1]));
                        ui.strong(etat(s.etat));
                        if ui.button(t.choix).clicked() {
                            ouvrir = Some(s.cle.clone());
                        }
                        for &e in &s.motifs {
                            ui.label(incident(e));
                        }
                    });
                    if let Some(n) = &s.fichier {
                        ui.monospace(n);
                    }
                }
            });
        }
        if let Some(k) = ouvrir {
            self.choisir(&k);
            self.lot = None;
        }
        let _ = c;
    }
}
impl Drop for Atelier {
    fn drop(&mut self) {
        if let Some(e) = &self.export {
            e.annuler.store(true, Ordering::Relaxed);
        }
    }
}
