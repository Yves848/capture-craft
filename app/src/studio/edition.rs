use super::*;
/// Un nom de la composition, qui nomme aussi ses fichiers. Une frappe que la règle refuse ne
/// change rien, et la règle se lit sous le champ jusqu'à la frappe suivante.
fn champ(ui: &mut egui::Ui, nom: &str, s: &mut String) {
    let refuse = ui.horizontal_wrapped(|ui| {
        ui.label(nom);
        let mut v = s.clone();
        let champ = ui.add(
            egui::TextEdit::singleline(&mut v)
                .id_salt(("studio", nom))
                .desired_width(152.)
                .char_limit(56),
        );
        let cle = champ.id.with("refus");
        if champ.changed() {
            let permis = identifiant(&v);
            if permis {
                *s = v;
            }
            ui.data_mut(|d| d.insert_temp(cle, !permis));
        }
        champ.has_focus() && ui.data(|d| d.get_temp(cle)).unwrap_or(false)
    });
    if refuse.inner {
        ui.label(tr().studio.regle_du_nom);
    }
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
const DISPOSITIONS: [Disposition; 5] = [
    Disposition::Grille,
    Disposition::AvantApres,
    Disposition::Superposition,
    Disposition::Editoriale,
    Disposition::Libre,
];
pub(super) fn nom_de_la_disposition(d: Disposition) -> &'static str {
    let t = &tr().studio;
    match d {
        Disposition::Grille => t.grille,
        Disposition::AvantApres => t.avant,
        Disposition::Superposition => t.superposition,
        Disposition::Editoriale => t.editorial,
        Disposition::Libre => t.libre,
    }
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
        let cle = Cle {
            page: s.pages[self.page].id,
            format: s.formats[self.format].nom.clone(),
            langue: s.langues[self.langue].clone(),
        };
        let mut choisie = None;
        let f = &s.formats[self.format];
        let page = &s.pages[self.page];
        ui.horizontal_wrapped(|ui| {
            for v in DISPOSITIONS {
                let n = nom_de_la_disposition(v);
                let mut actif = f.disposition.unwrap_or(page.disposition);
                if ui.selectable_value(&mut actif, v, n).clicked() {
                    choisie = Some(v);
                }
            }
        });
        if let Some(v) = choisie {
            s.disposer(&cle, v, self.local);
        }
        ui.checkbox(&mut self.local, t.local);
        let f = &mut s.formats[self.format];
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
                let nouveau = f.nom.clone();
                s.formats.push(f);
                s.reprendre_les_verrous(|k| {
                    (k.format == cle.format).then(|| Cle {
                        format: nouveau.clone(),
                        ..k.clone()
                    })
                });
            }
            if bouton(ui, t.retirer, s.formats.len() > 1) {
                let n = s.formats.remove(self.format).nom;
                s.variantes.retain(|v| v.cle.format != n);
                self.format = 0;
            }
        });
        let f = &mut s.formats[self.format];
        let ancien = f.nom.clone();
        ui.push_id("format", |ui| champ(ui, t.nom, &mut f.nom));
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
                    .id_salt("code-de-la-langue")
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
                s.langues.push(self.code.clone());
                s.reprendre_les_verrous(|k| {
                    (k.langue == cle.langue).then(|| Cle {
                        langue: self.code.clone(),
                        ..k.clone()
                    })
                });
                self.code.clear();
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
    /// Les autres compositions du projet : leur charte se reprend, et celles qui en ont une
    /// autre se voient. Aucune n'est modifiée d'ici.
    fn parentes(&mut self, ui: &mut egui::Ui) {
        let t = &tr().studio;
        self.relire_les_parentes();
        let Some((_, parentes)) = self.parentes.as_ref().filter(|(_, p)| !p.is_empty()) else {
            return;
        };
        ui.strong(t.parentes);
        let mut choix = None;
        for (n, p) in parentes.iter().enumerate() {
            let c = &p.composition;
            let meme = self.projet.actuel.meme_charte(c);
            ui.horizontal_wrapped(|ui| {
                ui.label(format!("{} · {}", c.nom, c.charte.nom))
                    .on_hover_text(p.chemin.to_string_lossy());
                ui.weak(if meme { t.meme_charte } else { t.autre_charte });
                if !meme && ui.small_button(t.reprendre_charte).clicked() {
                    choix = Some(n);
                }
            });
        }
        if let Some(n) = choix {
            self.reprendre_la_charte(n);
        }
        ui.separator();
    }
    /// Les logos de la charte, à poser sur la page.
    fn logos(&mut self, ui: &mut egui::Ui) {
        let t = &tr().studio;
        let s = &mut self.projet.actuel;
        let mut logos: Vec<_> = (s.ressources.iter())
            .filter(|r| r.usage == Usage::Logo && s.charte.logos.contains(&r.id))
            .map(|r| (r.id, r.chemin.file_name().unwrap_or_default().to_owned()))
            .collect();
        logos.sort();
        if logos.is_empty() {
            return;
        }
        ui.strong(t.logos);
        ui.horizontal_wrapped(|ui| {
            for (id, nom) in logos {
                if ui.button(format!("+ {}", nom.to_string_lossy())).clicked() {
                    let contenu = Contenu {
                        ressource: Some(id),
                        confirme: true,
                        ..Default::default()
                    };
                    let bloc = s.ajouter(self.page, Nature::Logo, Some(contenu));
                    self.selection = BTreeSet::from([bloc]);
                }
            }
        });
        ui.separator();
    }
    pub(super) fn charte(&mut self, ui: &mut egui::Ui) {
        let t = &tr().studio;
        let s = &mut self.projet.actuel;
        champ(ui, tr().mesures.projet, &mut s.projet);
        champ(ui, t.modele, &mut s.modele);
        if s.modele != Projet::default().actuel.modele {
            ui.weak((t.revision)(s.revision_modele));
        }
        ui.separator();
        self.parentes(ui);
        self.modeles_ui(ui);
        self.logos(ui);
        let s = &mut self.projet.actuel;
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
                        if s.verrou(&k, b) { "◇" } else { "" }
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
        self.chercher_dans_une_autre_langue(ui.ctx(), id);
        let proposees = self.recherches_de(id);
        let visable = self.viseur(id).is_some();
        let s = &mut self.projet.actuel;
        let position = s
            .places(&k)
            .ok()
            .and_then(|v| v.into_iter().find(|(b, _)| b.id == id).map(|(_, z)| z));
        let commun = s.communs.iter().any(|b| b.id == id);
        let verrouille = s.verrou_de(&k, id);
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
        let mut verrou = verrouille;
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
            // Un verrou posé partout ne se lève pas pour une seule variante.
            ui.add_enabled(
                !(self.local && b.verrou),
                egui::Checkbox::new(&mut verrou, t.verrouiller),
            )
            .on_disabled_hover_text(t.verrou_partage);
        });
        if verrou != verrouille {
            s.verrouiller(&k, &self.selection, verrou, self.local);
            return;
        }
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
            s.partager(&k, id, partage);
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
            if z != avant && !verrou {
                s.placer(&k, &[(id, z)], self.local);
                return;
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
                    .add(
                        egui::TextEdit::multiline(&mut contenu.texte)
                            .id_salt("texte-du-bloc")
                            .desired_rows(2),
                    )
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
                let connue = s.cible(&k, &b);
                if connue.is_none() {
                    ui.label(t.cible_absente);
                }
                let mut cible = connue.unwrap_or(RectPx {
                    x: 0,
                    y: 0,
                    largeur: 100,
                    hauteur: 100,
                });
                let ancien = cible;
                dimensions(ui, &mut cible);
                // Le tracé se fait sur la capture : sans elle, le bouton n'aurait rien à armer.
                let tracer = egui::Button::selectable(self.viser, t.tracer);
                if ui.add_enabled(visable, tracer).clicked() {
                    self.viser = !self.viser;
                    self.guide |= self.viser;
                }
                if !visable {
                    ui.weak(t.cible_sans_capture);
                }
                if self.viser {
                    ui.weak(t.tracer_aide);
                }
                // Après une nouvelle image : ce que la cible montrait, et où cela se retrouve.
                let mut reprise = None;
                for n in proposees {
                    let r = &self.recherches[n];
                    let depart = match &r.ailleurs {
                        Some(langue) => (t.cible_de)(langue),
                        None => t.cible_avant.to_owned(),
                    };
                    let montrer = |ui: &mut egui::Ui, nom: &str, t: &egui::TextureHandle| {
                        ui.vertical(|ui| {
                            ui.weak(nom);
                            ui.image((t.id(), t.size_vec2() * 0.7));
                        });
                    };
                    if r.trouvees.is_empty() {
                        montrer(ui, &depart, &r.extrait);
                        ui.label(if r.ailleurs.is_some() {
                            t.cible_introuvable
                        } else {
                            t.cible_perdue
                        });
                    }
                    // Deux zones peuvent se ressembler trait pour trait : leur numéro se
                    // retrouve sur la capture.
                    for (rang, (zone, texture)) in r.trouvees.iter().enumerate() {
                        let mut arrivee = if r.ailleurs.is_some() {
                            t.cible_proposee.to_owned()
                        } else {
                            t.cible_apres.to_owned()
                        };
                        if r.trouvees.len() > 1 {
                            arrivee = format!("{arrivee} · {}", rang + 1);
                        }
                        ui.horizontal(|ui| {
                            montrer(ui, &depart, &r.extrait);
                            montrer(ui, &arrivee, texture);
                        });
                        if ui.small_button(t.cible_reprendre).clicked() {
                            reprise = Some((n, *zone));
                        }
                    }
                }
                if let Some((n, zone)) = reprise {
                    self.recherches.remove(n);
                    cible = zone;
                }
                if cible != ancien || reprise.is_some() {
                    s.cibler(&k, id, cible, self.local);
                    return;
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
                        ui.add(
                            egui::TextEdit::singleline(&mut b.adresse)
                                .id_salt("adresse-du-bloc")
                                .hint_text(t.adresse),
                        );
                    }
                    ui.checkbox(&mut b.remplir, t.rogner);
                }
            }
            if ui
                .add(
                    egui::TextEdit::singleline(&mut contenu.alternatif)
                        .id_salt("texte-alternatif")
                        .hint_text(t.alternative),
                )
                .changed()
            {
                contenu.confirme = false;
            }
            ui.checkbox(&mut contenu.confirme, t.confirmer);
            if matches!(b.nature, Nature::Detail(_)) && !contenu.confirme {
                ui.weak(t.detail_a_verifier);
            }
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
    /// Le plus grand texte qui tient, dans la disposition choisie ou, à défaut, dans une autre.
    /// Rien ne change avant l'accord, et l'accord ne touche que ce visuel.
    fn suggerer(&mut self, ui: &egui::Ui, k: Cle, id: Id) {
        let s = &self.projet.actuel;
        let places = |s: &Composition| -> Vec<_> {
            let v = s.places(&k).unwrap_or_default();
            v.into_iter().map(|(b, z)| (b.id, z)).collect()
        };
        let depart = places(s);
        let deja = s.rendre(&k, &self.images).map(|r| r.alertes);
        let deja = deja.unwrap_or_default();
        let mut proposition = self
            .plus_grand_corps(s, &k, id, &deja)
            .map(|(c, i)| (None, vec![], c, i));
        let mut deplacable = false;
        for v in DISPOSITIONS.into_iter().rev() {
            if proposition.is_some() || v == Disposition::Libre {
                continue;
            }
            let mut autre = s.clone();
            autre.formats[self.format].disposition = Some(v);
            let mut changees = places(&autre);
            changees.retain(|p| !depart.contains(p));
            if !changees.iter().any(|(i, _)| *i == id) {
                continue;
            }
            deplacable = true;
            let mut autre = s.clone();
            autre.placer(&k, &changees, true);
            proposition = self
                .plus_grand_corps(&autre, &k, id, &deja)
                .map(|(c, i)| (Some(v), changees, c, i));
        }
        if let Some((disposition, places, corps, image)) = proposition {
            self.avis = None;
            self.essai = Some(Proposition {
                cle: k,
                id,
                corps,
                disposition,
                places,
                tuiles: partage::charger(ui.ctx(), &image),
            });
        } else {
            let t = &tr().studio;
            self.avis = Some(if deplacable {
                t.aucune_disposition
            } else {
                t.place_fixe
            });
        }
    }
    /// Le plus grand corps où le texte `id` tient sans autre défaut que ceux de `deja`.
    fn plus_grand_corps(
        &self,
        s: &Composition,
        k: &Cle,
        id: Id,
        deja: &[(Id, Incident)],
    ) -> Option<(u32, ImageRvba)> {
        let mut s = s.clone();
        let mut essayer = |corps| {
            s.corriger(k, id).corps = Some(corps);
            let r = s.rendre(k, &self.images).ok()?;
            let tient = r.alertes.iter().all(|a| {
                let taille = matches!(
                    a.1,
                    Incident::Debordement | Incident::Illisible | Incident::Police
                );
                deja.contains(a) && !(a.0 == id && taille)
            });
            tient.then_some((corps, r.image))
        };
        let c = &self.projet.actuel.charte;
        let mut bas = c.minimum;
        let mut haut = c.titre.max(c.legende).max(96);
        let mut possible = essayer(bas);
        possible.as_ref()?;
        while bas < haut {
            let corps = (bas + haut).div_ceil(2);
            if let Some(v) = essayer(corps) {
                possible = Some(v);
                bas = corps;
            } else {
                haut = corps - 1;
            }
        }
        possible
    }
}
