use super::*;
impl Gestionnaire {
    pub(super) fn suivre_classement(&mut self) {
        if self.classement.identites != self.choisies {
            let p = &mut self.classement;
            let gardee = p.changer_de_captures(&self.choisies);
            p.plans.clear();
            p.bilans.clear();
            p.a_detacher = None;
            p.simulation = None;
            p.suggestion = None;
            p.proposees.clear();
            p.analyse = None;
            if gardee {
                p.fermeture_dite = false;
                self.dire(tr().classement.saisie_gardee);
            }
        }
        if self.classement.generation != self.lecture_montree {
            let p = &mut self.classement;
            p.generation = self.lecture_montree;
            p.proposees.clear();
            p.analyse = None;
            if let Some(i) = &self.inventaire {
                p.suivre_les_deplacements(self.bibliotheque.racine(), &i.registre);
            }
            if let Some((Some(id), _)) = &p.image {
                p.image = self
                    .inventaire
                    .as_ref()
                    .and_then(|i| i.captures.iter().find(|f| &f.id == id))
                    .and_then(|f| Some((Some(id.clone()), f.releve.aspect.clone()?)));
                self.invalidation();
            }
        }
        if let Some((genre, Some(f))) =
            dialogues::suivre(&mut self.classement.dialogue, &self.ctx, Place::Fenetre)
        {
            if self.configuration.profils().confidentiel() {
                return;
            }
            if let Some(genre) = genre {
                if self.classement.portee.as_ref() != Some(&self.choisies) {
                    self.signaler(tr().classement.conflit);
                    return;
                }
                if let Some(fiche) = self.fiche_choisie() {
                    let r = self.bibliotheque.racine();
                    let resultat = Fichiers::de(r, &fiche.visible).and_then(|fic| {
                        catalogue::rattacher(
                            r,
                            &fic,
                            Usage {
                                document: f,
                                lieu: String::new(),
                                genre,
                                version: fiche.releve.version.clone(),
                                approuve: None,
                            },
                        )
                    });
                    if resultat.is_err() {
                        self.signaler(tr().classement.echec)
                    }
                    self.relire();
                }
            } else {
                self.chercher_par_fichier(f);
            }
        }
        self.suivre_la_requete();
        if let Some(rx) = &self.classement.analyse
            && let Ok(v) = rx.try_recv()
        {
            self.classement.analyse = None;
            self.classement.proposees = v;
        }
        if self
            .classement
            .signatures
            .iter()
            .any(|(p, s)| apercus::signature_protegee(p) != *s)
        {
            self.classement.proposees.clear();
            self.classement.analyse = None;
            self.classement.signatures.clear();
            self.classement.image = None;
            self.invalidation();
            self.relire();
        }
    }
    pub(super) fn simuler(&mut self, regles: bool) {
        let Some(inv) = &self.inventaire else { return };
        let r = self.bibliotheque.racine();
        let p = &mut self.classement;
        p.messages.clear();
        p.plans.clear();
        let vide = Infos::default();
        for v in &self.choisies {
            let mut conflit = vec![];
            let plan = (|| {
                let f = &inv.captures[*self.filtre.2.get(*p.positions.get(v)?)?];
                let info = inv.registre.fiches.get(&f.cle).map_or(&vide, |s| &s.infos);
                let m = if regles {
                    let decision = simulation(
                        &inv.registre.regles,
                        &f.nom,
                        f.projet.as_deref().unwrap_or(""),
                        &f.mois,
                        &f.releve,
                        info,
                    );
                    match decision {
                        Ok(m) => m?,
                        Err(rangs) => {
                            conflit = rangs;
                            return None;
                        }
                    }
                } else {
                    &p.modif
                };
                if m.projet.is_some() && self.ouverte.as_ref() == Some(v) {
                    return None;
                }
                let fichiers = Fichiers::de(r, v).ok()?;
                catalogue::plan(r, &inv.registre, &fichiers, m, !regles).ok()
            })();
            p.plans.push((v.clone(), plan.ok_or(conflit)));
        }
    }
    fn appliquer_plans(&mut self) {
        let racine = self.bibliotheque.racine();
        let p = &mut self.classement;
        if self.forme != Forme::Fenetre || !p.plans.iter().map(|(v, _)| v).eq(self.choisies.iter())
        {
            p.plans.clear();
            self.signaler(tr().classement.conflit);
            return;
        }
        let mut selection = Vec::new();
        // Les règles ont leurs propres actions : les appliquer n'applique pas la saisie.
        let plans = std::mem::take(&mut p.plans);
        let sienne = (plans.iter()).all(|(_, r)| r.as_ref().is_ok_and(|q| q.action == p.modif));
        let rang = p.messages.len();
        for (v, plan) in plans {
            let resultat = plan
                .ok()
                .filter(|plan| {
                    !plan.bloque
                        && (plan.destination.is_none() || self.ouverte.as_ref() != Some(&v))
                })
                .and_then(|plan| catalogue::appliquer(racine, &plan).ok());
            p.messages.push((
                catalogue::cle(racine, &v).unwrap_or_default(),
                resultat.is_some(),
            ));
            selection.push(resultat.unwrap_or(v));
        }
        if sienne && p.messages[rang..].iter().all(|(_, ok)| *ok) {
            p.appliquee = Some(p.modif.clone());
        }
        self.choisies = selection;
        self.preparee = None;
        self.relire();
    }
    pub(super) fn messages(&self, ui: &mut egui::Ui) {
        let t = &tr().classement;
        for (s, ok) in &self.classement.messages {
            ui.label(format!("{} · {s}", if *ok { t.succes } else { t.refus }));
        }
    }
    pub(super) fn actions(&mut self, ui: &mut egui::Ui) {
        let t = &tr().classement;
        let Some(inv) = &self.inventaire else { return };
        let n = self.choisies.len();
        ui.strong(format!("{} · {n}", t.cibles));
        ui.weak(t.selection);
        let mut tags = BTreeMap::<String, usize>::new();
        let mut favoris = 0;
        for v in &self.choisies {
            if let Some(&j) = self.classement.positions.get(v)
                && let Some(s) = inv.registre.fiches.get(&inv.captures[self.filtre.2[j]].cle)
            {
                favoris += usize::from(s.infos.favori);
                for e in &s.infos.etiquettes {
                    *tags.entry(e.clone()).or_default() += 1;
                }
            }
        }
        let seule = self.fiche_choisie().cloned();
        let info = seule
            .as_ref()
            .and_then(|f| inv.registre.fiches.get(&f.cle))
            .map(|s| s.infos.clone())
            .unwrap_or_default();
        let p = &mut self.classement;
        let avant = p.modif.clone();
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("{} {favoris}/{n}", t.favori));
            if favoris != 0 && favoris != n {
                ui.weak(t.mixte);
            }
            for (v, label) in [(Some(true), "+ ★"), (Some(false), "− ★"), (None, "—")] {
                if bouton(ui, p.modif.favori == v, label) {
                    p.modif.favori = v;
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            for (e, k) in &tags {
                if ui
                    .button(format!("{e} {k}/{n}"))
                    .on_hover_text(t.retirer)
                    .clicked()
                {
                    p.retirer = e.clone()
                }
            }
        });
        champ(ui, t.ajouter, &mut p.ajouter);
        champ(ui, t.retirer, &mut p.retirer);
        ui.menu_button(t.etiquettes, |ui| {
            let tous: BTreeSet<_> = inv
                .registre
                .fiches
                .values()
                .flat_map(|s| s.infos.etiquettes.iter())
                .collect();
            for e in tous {
                if ui.button(e).clicked() {
                    if !p.ajouter.is_empty() {
                        p.ajouter.push_str(", ")
                    }
                    p.ajouter.push_str(e);
                    ui.close()
                }
            }
        });
        let mut renommer = false;
        ui.collapsing(t.renommer, |ui| {
            champ(ui, t.etiquettes, &mut p.ancienne);
            champ(ui, t.nom, &mut p.nouvelle);
            let nombre = inv
                .registre
                .fiches
                .values()
                .filter(|s| s.infos.porte(&p.ancienne))
                .count();
            ui.label(format!("{} · {nombre}", t.cibles));
            renommer = ui
                .add_enabled(
                    nombre > 0 && !p.nouvelle.trim().is_empty(),
                    egui::Button::new(t.renommer),
                )
                .clicked();
        });
        egui::ComboBox::from_id_salt("choix-deplacement")
            .selected_text(
                p.modif
                    .projet
                    .as_deref()
                    .map_or(t.arrivee, |s| if s.is_empty() { t.sans } else { s }),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut p.modif.projet, None, "—");
                ui.selectable_value(&mut p.modif.projet, Some(String::new()), t.sans);
                for projet in &inv.projets {
                    ui.selectable_value(&mut p.modif.projet, Some(projet.clone()), projet);
                }
            });
        let mut annuler = None;
        if let Some(f) = &seule {
            let mut titre = p.modif.titre.clone().unwrap_or_else(|| info.titre.clone());
            let mut note = p.modif.note.clone().unwrap_or_else(|| info.note.clone());
            if champ(ui, t.titre, &mut titre) {
                p.modif.titre = Some(titre);
            }
            ui.label(t.note);
            if ui
                .add(
                    egui::TextEdit::multiline(&mut note)
                        .id_salt("note-de-la-capture")
                        .desired_rows(2)
                        .desired_width(ui.available_width()),
                )
                .changed()
            {
                p.modif.note = Some(note);
            }
            if !info.ignorer
                && !info.manuel
                && let Some(i) = indice(&f.releve)
            {
                let (s, m) = match i {
                    Indice::Terminal => (t.terminal, t.application),
                    Indice::Formulaire => (t.formulaire, t.forme),
                    Indice::Annotee => (t.annote, t.textes),
                    Indice::Paysage => (t.paysage, t.forme),
                    Indice::Portrait => (t.portrait, t.forme),
                };
                ui.group(|ui| {
                    ui.strong(t.suggestion);
                    ui.label(s);
                    ui.weak(format!("{} · {m}", t.indice));
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(t.corriger).clicked() {
                            p.modif.titre = Some(s.into());
                            p.ajouter = s.into();
                        }
                        if ui.button(t.ignorer).clicked() {
                            p.modif.ignorer = Some(true);
                        }
                    });
                });
            }
            if inv
                .registre
                .fiches
                .get(&f.cle)
                .is_some_and(|s| s.avant.is_some())
                && ui.button(t.precedent).clicked()
            {
                annuler = Some(f.cle.clone());
            }
        }
        p.modif.ajouter = etiquettes(&p.ajouter);
        p.modif.retirer = etiquettes(&p.retirer);
        if p.modif != avant {
            p.plans.clear();
            p.simulation = None;
        }
        if renommer {
            let (de, a) = (p.ancienne.clone(), p.nouvelle.clone());
            self.modifier_registre(|reg| {
                for s in reg.fiches.values_mut() {
                    if s.infos.porte(&de) {
                        s.avant = Some(s.infos.clone());
                        s.infos.retirer(&de);
                        s.infos.ajouter(&a);
                        s.infos.manuel = true;
                    }
                }
                for c in reg
                    .collections
                    .values_mut()
                    .chain(reg.regles.iter_mut().map(|g| &mut g.test))
                {
                    for e in &mut c.etiquettes {
                        if normaliser(e) == normaliser(&de) {
                            *e = a.clone();
                        }
                    }
                }
            });
            return;
        }
        if let Some(k) = annuler {
            self.modifier_registre(|r| {
                let s = r.suivi(&k);
                if let Some(i) = s.avant.take() {
                    s.infos = i;
                }
            });
            return;
        }
        if ui
            .add_enabled(
                n > 0 && p.modif != Modification::default(),
                egui::Button::new(t.simuler),
            )
            .clicked()
        {
            self.simuler(false)
        }
        ui.collapsing(t.regles, |ui| self.regles(ui));
        if !self.classement.plans.is_empty() {
            ui.separator();
            ui.strong(t.simuler);
            for (v, plan) in &self.classement.plans {
                ui.label(catalogue::cle(self.bibliotheque.racine(), v).unwrap_or_default());
                match (plan, &self.inventaire) {
                    (Ok(p), _) if !p.bloque => {
                        ui.weak(description(&p.action));
                    }
                    (Err(rangs), Some(inv)) if !rangs.is_empty() => {
                        let regles = &inv.registre.regles;
                        ui.strong(bibliotheque::dire_le_conflit(regles, rangs));
                    }
                    _ => {
                        ui.strong(t.refus);
                    }
                }
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button(t.sauver).clicked() {
                    self.appliquer_plans()
                }
                if ui.button(t.annuler).clicked() {
                    self.classement.plans.clear()
                }
            });
        }
        self.messages(ui)
    }
    fn regles(&mut self, ui: &mut egui::Ui) {
        let t = &tr().classement;
        ui.weak(t.regle_aide);
        champ(ui, t.nom, &mut self.classement.nom);
        let Some(inv) = &self.inventaire else { return };
        let mut liste = inv.registre.regles.clone();
        let mut modifier = None;
        for (n, g) in liste.iter().enumerate() {
            ui.label(format!("{}. {}", n + 1, g.nom));
            ui.weak(description(&g.faire));
            ui.horizontal_wrapped(|ui| {
                if ui
                    .button(if g.active { t.desactiver } else { t.activer })
                    .clicked()
                {
                    modifier = Some((n, 0))
                }
                if n > 0 && ui.button("↑").clicked() {
                    modifier = Some((n, 1))
                }
                if ui.button("×").on_hover_text(t.effacer).clicked() {
                    modifier = Some((n, 2))
                }
            });
        }
        let mut candidate = None;
        let mut action = self.classement.modif.clone();
        action.note = None;
        action.titre = None;
        action.ignorer = None;
        if ui
            .add_enabled(
                !self.classement.nom.trim().is_empty() && action != Modification::default(),
                egui::Button::new(t.nouvelle),
            )
            .clicked()
        {
            candidate = Some(Regle {
                nom: self.classement.nom.trim().into(),
                test: self.critere_actuel(),
                faire: action,
                active: true,
            });
        }
        if let Some((n, op)) = modifier {
            match op {
                1 => liste.swap(n, n - 1),
                2 => {
                    liste.remove(n);
                }
                _ if liste[n].active => liste[n].active = false,
                _ => {
                    candidate = Some(liste[n].clone());
                }
            }
            if candidate.is_none() {
                self.modifier_registre(|r| r.regles = liste);
                self.classement.simulation = None;
                return;
            }
        }
        if let Some(mut g) = candidate {
            g.active = true;
            poser(&mut liste, g.clone());
            let mut nb = 0;
            let mut conflits = 0;
            let mut contraires = BTreeSet::new();
            let test = g.test.preparer();
            for f in &inv.captures {
                let info = inv
                    .registre
                    .fiches
                    .get(&f.cle)
                    .map(|s| s.infos.clone())
                    .unwrap_or_default();
                if !info.manuel
                    && test
                        .examiner(
                            &f.nom,
                            f.projet.as_deref().unwrap_or(""),
                            &f.mois,
                            &f.releve,
                            &info,
                            false,
                        )
                        .retenu
                {
                    match simulation(
                        &liste,
                        &f.nom,
                        f.projet.as_deref().unwrap_or(""),
                        &f.mois,
                        &f.releve,
                        &info,
                    ) {
                        Err(rangs) => {
                            conflits += 1;
                            contraires.extend(rangs);
                        }
                        Ok(_) => nb += 1,
                    }
                }
            }
            self.classement.simulation = Some((g, nb, conflits, contraires));
        }
        if let Some((g, n, c, contraires)) = self.classement.simulation.clone() {
            ui.label(format!("{} · {n}   {} · {c}", t.cibles, t.refus));
            if !contraires.is_empty()
                && let Some(inv) = &self.inventaire
            {
                // Les rangs sont ceux de la liste où la règle est déjà posée.
                let mut liste = inv.registre.regles.clone();
                poser(&mut liste, g.clone());
                let rangs: Vec<_> = contraires.into_iter().collect();
                ui.strong(bibliotheque::dire_le_conflit(&liste, &rangs));
            }
            if ui.button(t.activer).clicked() {
                self.modifier_registre(|r| poser(&mut r.regles, g));
                self.classement.simulation = None;
            }
        }
        if ui.button(t.appliquer).clicked() {
            self.simuler(true)
        }
    }
}
/// Pose `g` à la place de la règle du même nom, ou en dernier : réactiver une règle, ou la
/// reprendre, ne change pas l'ordre que la personne lui a donné.
fn poser(regles: &mut Vec<Regle>, g: Regle) {
    match regles.iter_mut().find(|v| v.nom == g.nom) {
        Some(place) => *place = g,
        None => regles.push(g),
    }
}
pub(super) fn description(m: &Modification) -> String {
    let t = &tr().classement;
    let mut lignes = vec![];
    if let Some(v) = m.favori {
        lignes.push(if v { "+ ★".into() } else { "− ★".into() })
    }
    if let Some(p) = &m.projet {
        lignes.push(format!("→ {}", if p.is_empty() { t.sans } else { p }))
    }
    for e in &m.ajouter {
        lignes.push(format!("+ {e}"))
    }
    for e in &m.retirer {
        lignes.push(format!("− {e}"))
    }
    if m.note.is_some() {
        lignes.push(t.note.into())
    }
    if m.titre.is_some() {
        lignes.push(t.titre.into())
    }
    if m.ignorer.is_some() {
        lignes.push(t.ignorer.into())
    }
    lignes.join(" · ")
}
