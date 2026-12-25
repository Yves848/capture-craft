use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
fn lier(f: &Path) -> Resultat<PathBuf> {
    let f = f.canonicalize().map_err(|_| Incident::Source)?;
    if f.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
        // Son document porte ce que l'éditeur y a mis, masques compris : c'est lui qu'on lie,
        // jamais l'image d'origine.
        if let Some(d) = crate::bibliotheque::document_d_origine(&f) {
            return d.canonicalize().map_err(|_| Incident::Source);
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
        // Annoter un PNG écrit son document à côté, sans toucher au PNG : sans ce regard, un
        // visuel partirait sans le masque qu'on vient d'y poser.
        if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
            let d = p.with_extension("json");
            v.push((d.clone(), crate::bibliotheque::signature(&d)));
        }
        v.push((p.clone(), crate::bibliotheque::signature(&p)));
    }
    v
}
/// Une cible cherchée dans une image nouvelle : ce qu'elle montrait, et les zones qui lui
/// ressemblent. Les deux viennent de rendus protégés.
pub(super) struct Recherche {
    pub page: Id,
    pub langue: String,
    pub id: Id,
    pub cible: RectPx,
    /// La langue d'où vient `cible`, quand celle-ci n'en a pas encore.
    pub ailleurs: Option<String>,
    pub extrait: egui::TextureHandle,
    pub trouvees: Vec<(RectPx, egui::TextureHandle)>,
}
/// Une zone d'une image, réduite pour tenir dans `max` points.
fn vignette(image: &ImageRvba, z: RectPx, max: [f32; 2]) -> egui::ColorImage {
    let k = (max[0] / z.largeur as f32)
        .min(max[1] / z.hauteur as f32)
        .min(1.);
    let w = (z.largeur as f32 * k).round().max(1.) as usize;
    let h = (z.hauteur as f32 * k).round().max(1.) as usize;
    let mut pixels = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        for x in 0..w {
            pixels.extend(image.pixel(
                z.x + (x * z.largeur as usize / w) as u32,
                z.y + (y * z.hauteur as usize / h) as u32,
            ));
        }
    }
    egui::ColorImage::from_rgba_unmultiplied([w, h], &pixels)
}
fn texture_de(ctx: &egui::Context, s: &Source, z: RectPx) -> egui::TextureHandle {
    let image = vignette(&s.image, z, [150., 110.]);
    ctx.load_texture("studio-cible", image, egui::TextureOptions::LINEAR)
}
fn dans(z: RectPx, image: RectPx) -> bool {
    z.x + z.largeur <= image.largeur && z.y + z.hauteur <= image.hauteur
}
/// Cherche dans `nouvelle` les cibles des agrandissements dont la capture répond à `qui`,
/// dans toutes les pages et toutes les langues.
fn chercher(
    ctx: &egui::Context,
    s: &Composition,
    [ancienne, nouvelle]: [&Source; 2],
    qui: impl Fn(&Page, &str, &Bloc) -> bool,
) -> Vec<Recherche> {
    let texture = |s: &Source, z| texture_de(ctx, s, z);
    // Plusieurs langues partagent souvent la même cible : une recherche par zone suffit.
    let mut connues: Vec<(RectPx, egui::TextureHandle, Vec<_>)> = vec![];
    let mut recherches = vec![];
    for page in &s.pages {
        let blocs = || page.blocs.iter().chain(&s.communs);
        for (langue, b) in s.langues.iter().flat_map(|l| blocs().map(move |b| (l, b))) {
            let Nature::Detail(parent) = b.nature else {
                continue;
            };
            if !blocs().any(|p| p.id == parent && qui(page, langue, p)) {
                continue;
            }
            let mut cibles = vec![];
            for f in &s.formats {
                let k = Cle {
                    page: page.id,
                    format: f.nom.clone(),
                    langue: langue.clone(),
                };
                cibles.extend(s.cible(&k, b).filter(|z| !cibles.contains(z)));
            }
            for cible in cibles {
                if !dans(cible, ancienne.zone()) {
                    continue;
                }
                let n = connues
                    .iter()
                    .position(|c| c.0 == cible)
                    .unwrap_or_else(|| {
                        let trouvees = ancienne.retrouver(nouvelle, cible).into_iter();
                        let trouvees = trouvees.map(|z| (z, texture(nouvelle, z))).collect();
                        connues.push((cible, texture(ancienne, cible), trouvees));
                        connues.len() - 1
                    });
                recherches.push(Recherche {
                    page: page.id,
                    langue: langue.clone(),
                    id: b.id,
                    cible,
                    ailleurs: None,
                    extrait: connues[n].1.clone(),
                    trouvees: connues[n].2.clone(),
                });
            }
        }
    }
    recherches
}
impl Atelier {
    /// Relit les compositions du projet que la bibliothèque connaît. Une composition sans
    /// capture rangée, ou enregistrée ailleurs, peut lui échapper.
    pub(super) fn relire_les_parentes(&mut self) {
        let projet = &self.projet.actuel.projet;
        if self.parentes.as_ref().is_some_and(|(p, _)| p == projet) {
            return;
        }
        let registre = self.bibliotheque.as_ref();
        let registre = registre.and_then(|r| crate::catalogue::lire(r).ok());
        let chemins: BTreeSet<_> = registre
            .iter()
            .flat_map(|r| r.fiches.values())
            .flat_map(|s| &s.usages)
            .filter(|u| u.genre == ccraft_coeur::classement::Lien::Studio)
            .filter_map(|u| u.document.canonicalize().ok())
            .filter(|f| self.fichier.as_ref() != Some(f))
            .collect();
        let parentes = chemins.into_iter().filter_map(|chemin| {
            let (p, racine) = disque::ouvrir(&chemin).ok()?;
            (p.actuel.projet == *projet).then_some(Parente {
                chemin,
                racine,
                composition: p.actuel,
            })
        });
        self.parentes = Some((projet.clone(), parentes.collect()));
    }
    /// Prend la charte d'une composition du projet, et charge ses logos et son fond.
    pub(super) fn reprendre_la_charte(&mut self, rang: usize) {
        let Some((_, parentes)) = &self.parentes else {
            return;
        };
        let p = &parentes[rang];
        let s = &mut self.projet.actuel;
        for id in s.reprendre_la_charte(&p.composition, &p.racine) {
            let r = s.ressources.iter().find(|r| r.id == id);
            if let Some(Ok(source)) = r.map(|r| disque::charger(&r.chemin)) {
                self.images.insert(id, Arc::new(source));
            }
        }
        self.signatures = self.dates();
    }
    /// L'image d'une source, si elle est encore celle que la composition a vérifiée.
    fn verifiee(&self, id: Id) -> Option<Arc<Source>> {
        self.projet.actuel.assurer(id, &self.images).ok()
    }
    /// Les recherches à montrer pour l'agrandissement `id` : celles de sa cible, ou celle d'une
    /// autre langue quand il n'en a pas dans celle-ci.
    pub(super) fn recherches_de(&self, id: Id) -> Vec<usize> {
        let (s, k) = (&self.projet.actuel, self.cle());
        let mut blocs = s.pages[self.page].blocs.iter().chain(&s.communs);
        let cible = blocs.find(|b| b.id == id).and_then(|b| s.cible(&k, b));
        let montrer = |r: &Recherche| {
            (r.page, &r.langue, r.id) == (k.page, &k.langue, id)
                && match cible {
                    Some(z) => r.ailleurs.is_none() && r.cible == z,
                    None => r.ailleurs.is_some(),
                }
        };
        let rangs = self.recherches.iter().enumerate();
        rangs.filter(|(_, r)| montrer(r)).map(|(n, _)| n).collect()
    }
    /// Une langue sans cible : cherche dans sa capture celle d'une autre langue, une cible déjà
    /// vérifiée d'abord. La proposition n'est faite qu'une fois, et ne change rien sans un choix.
    pub(super) fn chercher_dans_une_autre_langue(&mut self, ctx: &egui::Context, id: Id) {
        let (s, k) = (&self.projet.actuel, self.cle());
        let blocs = || s.pages[self.page].blocs.iter().chain(&s.communs);
        let Some(b) = blocs().find(|b| b.id == id) else {
            return;
        };
        let Nature::Detail(parent) = b.nature else {
            return;
        };
        if s.cible(&k, b).is_some() {
            return;
        }
        let capture = |langue: &str| {
            let c = blocs().find(|p| p.id == parent)?.contenu(langue)?;
            self.verifiee(c.ressource?)
        };
        let Some(nouvelle) = capture(&k.langue) else {
            return;
        };
        let mut langues: Vec<_> = s.langues.iter().filter(|l| **l != k.langue).collect();
        langues.sort_by_key(|l| !b.contenu(l).is_some_and(|c| c.confirme));
        let depart = langues.into_iter().find_map(|l| {
            let la_bas = Cle {
                langue: l.clone(),
                ..k.clone()
            };
            let (z, source) = (s.cible(&la_bas, b)?, capture(l)?);
            dans(z, source.zone()).then_some((l.clone(), z, source))
        });
        let Some((langue, cible, ancienne)) = depart else {
            return;
        };
        let ici = |r: &Recherche| {
            r.ailleurs.is_some() && (r.page, &r.langue, r.id) == (k.page, &k.langue, id)
        };
        let faite = |r: &Recherche| r.ailleurs.as_ref() == Some(&langue) && r.cible == cible;
        if self.recherches.iter().any(|r| ici(r) && faite(r)) {
            return;
        }
        // La même image dans les deux langues : la zone est déjà connue.
        let trouvees = if ancienne.empreinte == nouvelle.empreinte {
            vec![cible]
        } else {
            ancienne.retrouver(&nouvelle, cible)
        };
        let trouvees = trouvees.into_iter();
        let recherche = Recherche {
            page: k.page,
            langue: k.langue.clone(),
            id,
            cible,
            ailleurs: Some(langue),
            extrait: texture_de(ctx, &ancienne, cible),
            trouvees: trouvees
                .map(|z| (z, texture_de(ctx, &nouvelle, z)))
                .collect(),
        };
        self.recherches.retain(|r| !ici(r));
        self.recherches.push(recherche);
    }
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
        self.recherches.clear();
    }
    pub(super) fn demander(&mut self, choix: Fichier) {
        if self.dialogue.is_some() || self.attendue {
            return;
        }
        let t = &tr().studio;
        // Choisir un fichier pour s'y voir refuser ne servirait à rien.
        if matches!(choix, Fichier::Sauver | Fichier::Ressources) && self.en_memoire() {
            self.avis = Some(t.non_enregistre);
            return;
        }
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
    /// Rend le nombre de liens que la bibliothèque a refusés, la composition étant écrite.
    fn enregistrer(&self, f: &Path, modele: bool, collecter: bool) -> Resultat<usize> {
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
        let mut refuses = 0;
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
                        if crate::catalogue::rattacher(&r, &f, usage).is_err() {
                            refuses += 1;
                        }
                    }
                }
            }
        }
        Ok(refuses)
    }
    pub(super) fn charger(
        &mut self,
        ctx: &egui::Context,
        choix: Fichier,
        f: &Path,
    ) -> Resultat<()> {
        let t = &tr().studio;
        match choix {
            Fichier::Ouvrir => {
                let (p, racine) = disque::ouvrir(f)?;
                self.installer(p, racine, f.canonicalize().ok());
                return Ok(());
            }
            Fichier::Sauver | Fichier::Ressources | Fichier::Modele => {
                if !matches!(choix, Fichier::Modele) && self.en_memoire() {
                    self.avis = Some(t.non_enregistre);
                    return Ok(());
                }
                let refuses = self.enregistrer(
                    f,
                    matches!(choix, Fichier::Modele),
                    matches!(choix, Fichier::Ressources),
                )?;
                if matches!(choix, Fichier::Sauver) {
                    self.fichier = f.canonicalize().ok();
                }
                if !matches!(choix, Fichier::Modele) {
                    self.fermer = false;
                    self.retenue = false;
                    self.modifie = false;
                }
                self.parentes = None;
                self.avis = Some(if refuses > 0 {
                    t.liens_refuses
                } else {
                    t.ecrit
                });
                return Ok(());
            }
            Fichier::Sortie => return Err(Incident::Destination),
            _ => {}
        }
        let avant = self.projet.actuel.clone();
        let k = self.cle();
        let mut recherches = vec![];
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
                if couleurs.len() > palette.len() {
                    self.avis = Some(t.palette_coupee);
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
                let ancienne = self.verifiee(id);
                let p = &mut self.projet.actuel;
                let r = p
                    .ressources
                    .iter()
                    .find(|r| r.id == id)
                    .ok_or(Incident::Source)?
                    .clone();
                if let Some(ancienne) = &ancienne {
                    recherches = chercher(ctx, p, [ancienne, &s], |_, langue, b| {
                        b.contenu(langue).and_then(|c| c.ressource) == Some(id)
                    });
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
                let p = &self.projet.actuel;
                let page = &p.pages[self.page];
                let commun = p.communs.iter().any(|b| b.id == id);
                let mut blocs = page.blocs.iter().chain(&p.communs);
                let ancienne = blocs
                    .find(|b| b.id == id)
                    .and_then(|b| b.contenu(&k.langue)?.ressource)
                    .and_then(|r| self.verifiee(r));
                if let Some(ancienne) = &ancienne {
                    recherches = chercher(ctx, p, [ancienne, &s], |p, langue, b| {
                        b.id == id && langue == k.langue && (commun || p.id == k.page)
                    });
                }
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
        self.recherches = recherches;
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
            } else if let Err(e) = self.charger(ui.ctx(), choix, &f) {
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
                        let tout = RectPx {
                            x: 0,
                            y: 0,
                            largeur: image.largeur(),
                            hauteur: image.hauteur(),
                        };
                        miniatures.insert(
                            k.clone(),
                            ctx.load_texture(
                                "studio",
                                vignette(&image, tout, [260., 178.]),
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
            // Les pages d'un même format et d'une même langue à la suite, comme on les lira.
            // L'export garde son ordre et ses noms.
            let p = &self.projet.actuel;
            let mut lus: Vec<_> = lot.iter().collect();
            lus.sort_by_key(|s| {
                (
                    p.formats.iter().position(|f| f.nom == s.cle.format),
                    p.langues.iter().position(|l| *l == s.cle.langue),
                    s.rang,
                )
            });
            egui::ScrollArea::vertical().show(ui, |ui| {
                for s in lus {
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
