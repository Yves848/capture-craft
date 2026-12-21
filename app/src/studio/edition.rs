use super::*;
fn champ(ui: &mut egui::Ui, nom: &str, s: &mut String) {
    ui.horizontal_wrapped(|ui| {
        ui.label(nom);
        let mut v = s.clone();
        if ui
            .add(
                egui::TextEdit::singleline(&mut v)
                    .desired_width(152.)
                    .char_limit(56),
            )
            .changed()
            && identifiant(&v)
        {
            *s = v;
        }
    });
}
fn dimensions(ui: &mut egui::Ui, z: &mut RectPx) {
    ui.horizontal_wrapped(|ui| {
        for (x, prefixe, min) in [
            (&mut z.x, "x ", 0),
            (&mut z.y, "y ", 0),
            (&mut z.largeur, "↔ ", 1),
            (&mut z.hauteur, "↕ ", 1),
        ] {
            ui.add(egui::DragValue::new(x).prefix(prefixe).range(min..=100_000));
        }
    });
}
fn nombre(ui: &mut egui::Ui, n: &str, v: &mut u32, max: u32, min: u32) {
    ui.horizontal_wrapped(|ui| {
        ui.label(n);
        ui.add(egui::DragValue::new(v).range(min..=max).suffix(" px"));
    });
}
impl Atelier {
    pub(super) fn page_ui(&mut self, ui: &mut egui::Ui) {
        let t = &tr().studio;
        let s = &mut self.projet.actuel;
        champ(ui, t.nom, &mut s.nom);
        ui.strong(t.page);
        ui.horizontal_wrapped(|ui| {
            if bouton(ui, "+", s.pages.len() < 128) {
                let id = s.numero();
                s.pages.push(Page {
                    id,
                    blocs: vec![],
                    disposition: Disposition::Grille,
                });
                self.page = s.pages.len() - 1;
                self.selection.clear();
            }
            if bouton(ui, t.copier, s.pages.len() < 128) {
                s.dupliquer_page(self.page);
                self.page += 1;
            }
            if bouton(ui, "←", self.page > 0) {
                s.pages.swap(self.page, self.page - 1);
                self.page -= 1;
            }
            if bouton(ui, "→", self.page + 1 < s.pages.len()) {
                s.pages.swap(self.page, self.page + 1);
                self.page += 1;
            }
            if bouton(ui, t.retirer, s.pages.len() > 1) {
                let id = s.pages.remove(self.page).id;
                s.variantes.retain(|v| v.cle.page != id);
                self.page = self.page.min(s.pages.len() - 1);
            }
        });
        ui.separator();
        ui.strong(t.disposition);
        let f = &mut s.formats[self.format];
        let page = &mut s.pages[self.page];
        ui.horizontal_wrapped(|ui| {
            for (v, n) in [
                (Disposition::Grille, t.grille),
                (Disposition::AvantApres, t.avant),
                (Disposition::Superposition, t.superposition),
                (Disposition::Editoriale, t.editorial),
                (Disposition::Libre, t.libre),
            ] {
                let mut actif = f.disposition.unwrap_or(page.disposition);
                if ui.selectable_value(&mut actif, v, n).clicked() {
                    if self.local {
                        f.disposition = Some(v)
                    } else {
                        page.disposition = v;
                        f.disposition = None;
                    }
                }
            }
        });
        ui.checkbox(&mut self.local, t.local);
        if self.local {
            let mut marge = f.marge.unwrap_or(s.charte.marge);
            if ui
                .add(
                    egui::DragValue::new(&mut marge)
                        .prefix(format!("{} ", t.marges))
                        .range(0..=4096),
                )
                .changed()
            {
                f.marge = Some(marge)
            }
            if ui.button(t.reinitialiser).clicked() {
                f.disposition = None;
                f.marge = None;
            }
        }
        ui.separator();
        ui.strong(t.format);
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::DragValue::new(&mut f.largeur).range(64..=8192));
            ui.label("×");
            ui.add(egui::DragValue::new(&mut f.hauteur).range(64..=8192));
        });
        ui.horizontal_wrapped(|ui| {
            if bouton(ui, t.autres, s.formats.len() < 32) {
                let mut f = s.formats[self.format].clone();
                f.nom = (1..)
                    .map(|i| format!("f{i}"))
                    .find(|n| !s.formats.iter().any(|f| f.nom == *n))
                    .unwrap();
                self.format = s.formats.len();
                s.formats.push(f);
            }
            if bouton(ui, t.retirer, s.formats.len() > 1) {
                let n = s.formats.remove(self.format).nom;
                s.variantes.retain(|v| v.cle.format != n);
                self.format = 0;
            }
        });
        let f = &mut s.formats[self.format];
        let ancien = f.nom.clone();
        champ(ui, t.nom, &mut f.nom);
        if f.nom != ancien {
            for v in &mut s.variantes {
                if v.cle.format == ancien {
                    v.cle.format = f.nom.clone()
                }
            }
        }
        ui.separator();
        ui.strong(t.langue);
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.code)
                    .desired_width(76.)
                    .char_limit(20)
                    .hint_text("en"),
            );
            if bouton(
                ui,
                t.ajouter,
                identifiant(&self.code)
                    && !s.langues.iter().any(|l| l.eq_ignore_ascii_case(&self.code)),
            ) {
                self.langue = s.langues.len();
                s.langues.push(std::mem::take(&mut self.code));
            }
            if bouton(ui, t.retirer, s.langues.len() > 1) {
                let l = s.langues.remove(self.langue);
                s.variantes.retain(|v| v.cle.langue != l);
                self.langue = 0;
            }
        });
        ui.separator();
        self.ajouts(ui);
    }
    fn ajouts(&mut self, ui: &mut egui::Ui) {
        let t = &tr().studio;
        ui.strong(t.ajouter);
        ui.horizontal_wrapped(|ui| {
            if ui.button(t.capture).clicked() {
                self.demander(Fichier::Ajouter(Usage::Capture))
            }
            if ui.button(t.logo).clicked() {
                self.demander(Fichier::Ajouter(Usage::Logo))
            }
            for nature in [
                Nature::Titre,
                Nature::Legende,
                Nature::Description,
                Nature::Forme,
            ] {
                if ui.button(nom(nature)).clicked() {
                    let c = nature.texte().then(|| Contenu {
                        langue: self.cle().langue,
                        ..Default::default()
                    });
                    let id = self.projet.actuel.ajouter(self.page, nature, c);
                    self.selection = BTreeSet::from([id]);
                    self.panneau = Panneau::Element;
                }
            }
        });
    }
    pub(super) fn charte(&mut self, ui: &mut egui::Ui) {
        let t = &tr().studio;
        let s = &mut self.projet.actuel;
        champ(ui, tr().mesures.projet, &mut s.projet);
        champ(ui, t.modele, &mut s.modele);
        ui.separator();
        let c = &mut s.charte;
        let ancien = c.clone();
        champ(ui, t.charte, &mut c.nom);
        ui.strong(t.fond);
        ui.horizontal_wrapped(|ui| {
            for v in &mut c.couleurs {
                couleur(ui, v)
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (v, n) in [
                (Fond::Uni, t.uni),
                (Fond::Transparent, t.transparent),
                (Fond::Degrade, t.degrade),
                (Fond::Texture, t.texture),
            ] {
                ui.selectable_value(&mut c.fond, v, n);
            }
        });
        if ui.button(t.harmoniser).clicked()
            && let Some(i) = s
                .ressources
                .iter()
                .find(|r| r.usage == Usage::Capture)
                .and_then(|r| {
                    self.images
                        .get(&r.id)
                        .filter(|i| i.empreinte == r.empreinte)
                })
        {
            let p = i.harmoniser();
            c.couleurs[..2].copy_from_slice(&p);
            c.couleurs[2] = p[0].encre_lisible();
        }
        ui.separator();
        for (nom, v) in [
            (t.marges, &mut c.marge),
            (t.ecart, &mut c.ecart),
            (t.ombre, &mut c.ombre),
            (t.coins, &mut c.coins),
            (t.bord, &mut c.bord),
        ] {
            nombre(ui, nom, v, 512, 0);
        }
        for (nom, v) in [
            (t.texte, &mut c.titre),
            (t.legende, &mut c.legende),
            (t.titre_min, &mut c.minimum),
        ] {
            nombre(ui, nom, v, 512, 1);
        }
        let police = Charte::default().police;
        if c.police != police {
            ui.weak(t.police);
            if ui.button(&police).clicked() {
                c.police = police;
            }
        }
        if *c != ancien {
            c.revision = c.revision.saturating_add(1);
        }
        ui.separator();
        if ui.button(t.papier).clicked() {
            self.demander(Fichier::Ajouter(Usage::Papier))
        }
        if ui.button(t.importer).clicked() {
            self.demander(Fichier::Palette)
        }
        if bouton(ui, t.sauver_modele, !self.prive) {
            self.demander(Fichier::Modele)
        }
        if bouton(ui, t.telecharger, !self.prive) {
            self.demander(Fichier::Ressources)
        }
        ui.weak(t.references);
    }
    pub(super) fn element_ui(&mut self, ui: &mut egui::Ui) {
        let t = &tr().studio;
        let k = self.cle();
        self.ajouts(ui);
        ui.separator();
        let s = &self.projet.actuel;
        let mut choix = None;
        for b in s.pages[self.page].blocs.iter().chain(&s.communs).rev() {
            if ui
                .selectable_label(
                    self.selection.contains(&b.id),
                    format!(
                        "{}  ·  #{}  {}",
                        nom(b.nature),
                        b.id,
                        if b.verrou { "◇" } else { "" }
                    ),
                )
                .clicked()
            {
                choix = Some(b.id)
            }
        }
        if let Some(id) = choix {
            self.selectionner(id, ui.input(|s| s.modifiers.shift));
        }
        let Some(id) = self.selection.first().copied() else {
            return;
        };
        if self.selection.len() > 1 {
            self.ensemble(ui);
            return;
        }
        let s = &mut self.projet.actuel;
        let position = s
            .places(&k)
            .ok()
            .and_then(|v| v.into_iter().find(|(b, _)| b.id == id).map(|(_, z)| z));
        let commun = s.communs.iter().any(|b| b.id == id);
        let liste = if commun {
            &mut s.communs
        } else {
            &mut s.pages[self.page].blocs
        };
        let Some(i) = liste.iter().position(|b| b.id == id) else {
            return;
        };
        let mut b = liste[i].clone();
        let original = b.clone();
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(i + 1 < liste.len(), egui::Button::new("↑"))
                .on_hover_text(t.haut)
                .clicked()
            {
                liste.swap(i, i + 1);
            }
            if ui
                .add_enabled(i > 0, egui::Button::new("↓"))
                .on_hover_text(t.bas)
                .clicked()
            {
                liste.swap(i, i - 1);
            }
            ui.checkbox(&mut b.visible, t.masquer);
            ui.checkbox(&mut b.verrou, t.verrouiller);
        });
        if ui.small_button(t.retirer).clicked() {
            liste.retain(|b| b.id != id && b.nature != Nature::Detail(id));
            self.selection.clear();
            return;
        }
        let mut partage = commun;
        if !matches!(b.nature, Nature::Detail(_)) {
            ui.checkbox(&mut partage, t.commun);
        }
        if partage != commun {
            liste.retain(|q| q.id != id);
            if partage {
                for p in &mut s.pages {
                    p.blocs.retain(|x| x.id != id);
                }
                s.communs.push(b);
            } else {
                s.pages[self.page].blocs.push(b);
            }
            return;
        }
        ui.separator();
        ui.checkbox(&mut self.local, t.local);
        if let Some(mut z) = position {
            let avant = z;
            dimensions(ui, &mut z);
            if ui.button(t.centrer).clicked() {
                let f = &s.formats[self.format];
                z.x = f.largeur.saturating_sub(z.largeur) / 2;
                z.y = f.hauteur.saturating_sub(z.hauteur) / 2;
            }
            if z != avant && !b.verrou {
                if self.local {
                    s.corriger(&k, id).cadre = Some(z);
                } else {
                    b.cadre = super::toile::normaliser(z, &s.formats[self.format]);
                    s.pages[self.page].disposition = Disposition::Libre;
                }
            }
        }
        if self.local && ui.button(t.reinitialiser).clicked() {
            s.variante_mut(&k).corrections.retain(|r| r.id != id);
        }
        let mut contenu = b.contenu(&k.langue).cloned().unwrap_or_else(|| Contenu {
            langue: k.langue.clone(),
            ..Default::default()
        });
        let avant = contenu.clone();
        let mut universel = contenu.langue.is_empty();
        let mut fichier = None;
        let mut ajouter_detail = false;
        let mut proposer = false;
        if b.nature != Nature::Forme {
            if ui.checkbox(&mut universel, t.universel).changed() {
                contenu.langue = if universel {
                    String::new()
                } else {
                    k.langue.clone()
                };
                contenu.confirme = false;
                if universel {
                    b.contenus.retain(|c| c.langue != k.langue)
                }
            }
            if b.nature.texte() {
                ui.label(format!("{} · {}", nom(b.nature), k.langue));
                if ui
                    .add(egui::TextEdit::multiline(&mut contenu.texte).desired_rows(2))
                    .changed()
                {
                    contenu.confirme = false;
                }
                let mut corps = s
                    .variante(&k)
                    .and_then(|v| v.corrections.iter().find(|c| c.id == id))
                    .and_then(|r| r.corps)
                    .or(b.corps)
                    .unwrap_or(if b.nature == Nature::Titre {
                        s.charte.titre
                    } else {
                        s.charte.legende
                    });
                let ancien = corps;
                nombre(ui, tr().mesures.taille, &mut corps, 512, 1);
                if corps != ancien {
                    if self.local {
                        s.corriger(&k, id).corps = Some(corps)
                    } else {
                        b.corps = Some(corps);
                    }
                }
                if ui.button(t.ajuster).clicked() {
                    proposer = true;
                }
            } else if let Nature::Detail(parent) = b.nature {
                ui.label(format!("{} · #{parent}", t.origine));
                let mut cible = s
                    .variante(&k)
                    .and_then(|v| v.corrections.iter().find(|r| r.id == id))
                    .and_then(|c| c.cible)
                    .or(contenu.cible)
                    .unwrap_or(RectPx {
                        x: 0,
                        y: 0,
                        largeur: 100,
                        hauteur: 100,
                    });
                let ancien = cible;
                dimensions(ui, &mut cible);
                for (_, zone) in self.propositions.iter().filter(|(i, _)| *i == id) {
                    if ui
                        .small_button(format!("{} · {},{}", t.rechercher, zone.x, zone.y))
                        .clicked()
                    {
                        cible = *zone;
                    }
                }
                if cible != ancien {
                    if self.local {
                        s.corriger(&k, id).cible = Some(cible)
                    } else {
                        contenu.cible = Some(cible);
                        contenu.confirme = false;
                    }
                }
                ui.checkbox(&mut self.liens, t.lien);
            } else {
                if let Some(r) = contenu.ressource {
                    if let Some(f) = s.ressources.iter().find(|f| f.id == r) {
                        ui.label(format!(
                            "{} · #{r}  {}",
                            t.origine,
                            f.chemin.file_name().unwrap_or_default().to_string_lossy()
                        ));
                        ui.monospace(f.empreinte.chars().take(12).collect::<String>());
                    }
                    if ui.button(t.changer).clicked() {
                        fichier = Some(Fichier::Remplacer(r));
                    }
                }
                if ui.button(format!("{} · {}", t.capture, k.langue)).clicked() {
                    fichier = Some(Fichier::Localiser(id))
                }
                if b.nature == Nature::Capture {
                    if ui.button(t.detail).clicked() {
                        ajouter_detail = true;
                    }
                    ui.strong(t.habillage);
                    ui.horizontal_wrapped(|ui| {
                        for (v, n) in [
                            (Decor::Aucun, t.aucun),
                            (Decor::Macos, "macOS"),
                            (Decor::Windows, tr().mesures.windows),
                            (Decor::Linux, tr().mesures.linux),
                            (Decor::Navigateur, t.navigateur),
                            (Decor::Ordinateur, t.ordinateur),
                            (Decor::Tablette, t.tablette),
                            (Decor::Telephone, t.telephone),
                        ] {
                            ui.selectable_value(&mut b.decor, v, n);
                        }
                    });
                    if b.decor != Decor::Aucun {
                        ui.checkbox(&mut b.barre, t.barre);
                        ui.weak(t.mise_en_scene);
                    }
                    if b.decor == Decor::Navigateur {
                        ui.add(egui::TextEdit::singleline(&mut b.adresse).hint_text(t.adresse));
                    }
                    ui.checkbox(&mut b.remplir, t.rogner);
                }
            }
            if ui
                .add(egui::TextEdit::singleline(&mut contenu.alternatif).hint_text(t.alternative))
                .changed()
            {
                contenu.confirme = false;
            }
            ui.checkbox(&mut contenu.confirme, t.confirmer);
            if contenu != avant {
                b.associer(contenu);
            }
        }
        let mut teinte = b.teinte.unwrap_or(
            s.charte.couleurs[if b.nature.texte() {
                2
            } else if b.nature == Nature::Forme {
                4
            } else {
                3
            }],
        );
        let ancien = teinte;
        ui.horizontal_wrapped(|ui| {
            couleur(ui, &mut teinte);
            if ui.small_button(t.partage).clicked() {
                b.teinte = None;
                b.corps = None;
            }
        });
        if ancien != teinte {
            b.teinte = Some(teinte)
        }
        if b != original
            && let Some(q) = s.pages[self.page]
                .blocs
                .iter_mut()
                .chain(&mut s.communs)
                .find(|b| b.id == id)
        {
            *q = b;
        }
        if ajouter_detail {
            let z = s.pages[self.page]
                .blocs
                .iter()
                .chain(&s.communs)
                .find(|b| b.id == id)
                .and_then(|b| b.contenu(&k.langue))
                .and_then(|c| c.ressource)
                .and_then(|r| self.images.get(&r))
                .map(|source| {
                    let z = source.zone();
                    RectPx {
                        x: z.largeur / 3,
                        y: z.hauteur / 3,
                        largeur: (z.largeur / 3).max(1),
                        hauteur: (z.hauteur / 3).max(1),
                    }
                });
            let nouveau = s.ajouter(
                self.page,
                Nature::Detail(id),
                Some(Contenu {
                    langue: k.langue.clone(),
                    cible: z,
                    ..Default::default()
                }),
            );
            self.selection = BTreeSet::from([nouveau]);
        }
        if proposer {
            self.suggerer(ui, k, id)
        }
        if let Some(f) = fichier {
            self.demander(f);
        }
    }
    fn suggerer(&mut self, ui: &egui::Ui, k: Cle, id: Id) {
        let mut s = self.projet.actuel.clone();
        let mut bas = s.charte.minimum;
        let mut haut = s.charte.titre.max(s.charte.legende).max(96);
        let mut possible = None;
        while bas <= haut {
            let corps = (bas + haut) / 2;
            s.corriger(&k, id).corps = Some(corps);
            if let Ok(r) = s.rendre(&k, &self.images)
                && !r.alertes.iter().any(|&(i, e)| {
                    i == id
                        && matches!(
                            e,
                            Incident::Debordement | Incident::Illisible | Incident::Police
                        )
                })
            {
                possible = Some((corps, r.image));
                bas = corps + 1;
            } else {
                haut = corps - 1;
            }
        }
        if let Some((corps, image)) = possible {
            self.essai = Some(Proposition {
                cle: k,
                id,
                corps,
                tuiles: partage::charger(ui.ctx(), &image),
            });
        } else {
            self.erreur(Incident::Debordement)
        }
    }
}
