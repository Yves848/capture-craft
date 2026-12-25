use super::*;
use chrono::{DateTime, Local};
use std::io;
pub(super) fn raison(p: Proximite) -> &'static str {
    let t = &tr().classement;
    match p {
        Proximite::Octets => t.octets,
        Proximite::Pixels => t.pixels,
        Proximite::Similaire => t.similaire,
        Proximite::Rafale => t.rafale,
    }
}
/// Pourquoi une capture reste, et où lever ce qui la retient.
pub(in crate::gestionnaire) fn motif(m: Motif) -> &'static str {
    let t = &tr().classement;
    match m {
        Motif::Ouverte => t.motif_ouverte,
        Motif::Utilisee => t.motif_utilisee,
        Motif::LienRompu => t.motif_lien,
        Motif::VersionGardee => t.motif_version,
        Motif::Favorite => t.motif_favorite,
        Motif::EnPile => t.motif_pile,
        Motif::Voisin => t.motif_voisin,
        Motif::Douteuse => t.motif_douteuse,
        Motif::Illisible => t.motif_illisible,
        Motif::Bibliotheque => t.motif_bibliotheque,
    }
}
/// Les types d'annotation, sous le nom que leur donne le document.
pub(super) const TYPES: [&str; 12] = [
    "fleche",
    "ligne",
    "rectangle",
    "ellipse",
    "crayon",
    "surligneur",
    "texte",
    "masque",
    "etape",
    "projecteur",
    "loupe",
    "tampon",
];
/// Le nom de l'outil qui pose ce type. Un type que cette version ne connaît pas garde le sien.
pub(super) fn nom_du_type(nom: &str) -> &str {
    let t = &tr().outils;
    match nom {
        "fleche" => t.fleche,
        "ligne" => t.ligne,
        "rectangle" => t.rectangle,
        "ellipse" => t.ellipse,
        "crayon" => t.crayon,
        "surligneur" => t.surligneur,
        "texte" => t.texte,
        "masque" => t.masque,
        "etape" => t.numero,
        "projecteur" => t.projecteur,
        "loupe" => t.loupe,
        "tampon" => t.tampon,
        autre => autre,
    }
}
fn instant(f: &Fiche) -> Option<i64> {
    let d = bibliotheque::instant_du_nom(&f.nom)?;
    chrono::NaiveDate::from_ymd_opt(d[0].into(), d[1].into(), d[2].into())?
        .and_hms_opt(d[3].into(), d[4].into(), d[5].into())
        .map(|v| v.and_utc().timestamp())
}
impl Gestionnaire {
    fn rapprochements(&mut self, base: &Fiche) {
        let Some(inv) = &self.inventaire else { return };
        let Some(a) = &base.releve.aspect else {
            self.relire();
            return;
        };
        let mut proches = Vec::new();
        for &n in &self.filtre.2 {
            let f = &inv.captures[n];
            if f.id == base.id || inv.registre.exclusions.contains(&paire(&f.id, &base.id)) {
                continue;
            }
            let Some(b) = &f.releve.aspect else { continue };
            let distance = a.distance(b);
            let rafale = instant(f)
                .zip(instant(base))
                .is_some_and(|(x, y)| x.abs_diff(y) <= 8)
                && f.application() == base.application();
            if distance <= requete::PROCHE || rafale {
                proches.push((
                    distance,
                    f.visible.clone(),
                    a.png == b.png || a.pixels == b.pixels,
                    rafale,
                ))
            }
        }
        proches.sort_by_key(|x| x.0);
        proches.truncate(requete::VERIFIEES);
        let mut controle = vec![(
            base.visible.clone(),
            apercus::signature_protegee(&base.visible),
        )];
        controle.extend(
            proches
                .iter()
                .map(|(_, v, _, _)| (v.clone(), apercus::signature_protegee(v))),
        );
        self.classement.signatures = controle;
        let (tx, rx) = mpsc::channel();
        self.classement.analyse = Some(rx);
        let r = self.bibliotheque.racine().to_path_buf();
        let v = base.visible.clone();
        let ctx = self.ctx.clone();
        let hote = self.hote;
        std::thread::spawn(move || {
            let lire = |p: &Path| Fichiers::de(&r, p).and_then(|f| f.rendu()).ok();
            let reference = lire(&v);
            let mut resultat = vec![];
            if let Some((pa, ia)) = reference {
                for (d, v, exact, rafale) in proches {
                    let p = if exact {
                        let Some((pb, ib)) = lire(&v) else { continue };
                        comparer((&pa, &ia), (&pb, &ib))
                    } else if rafale && d > requete::PROCHE {
                        Proximite::Rafale
                    } else {
                        Proximite::Similaire
                    };
                    resultat.push((v, p));
                }
            }
            let _ = tx.send(resultat);
            ctx.request_repaint_of(hote);
        });
    }
    pub(super) fn piles(&mut self, ui: &mut egui::Ui) {
        let t = &tr().classement;
        ui.weak(t.differente);
        if ui.button(t.externe).clicked() {
            self.classement.dialogue = Some(Dialogue::nouveau(
                Demande::ouvrir(t.externe, tr().commun.image_png, &["png"]),
                None,
            ))
        }
        self.requete(ui);
        let Some(inv) = &self.inventaire else { return };
        let ids: Vec<_> = self
            .choisies
            .iter()
            .filter_map(|v| {
                self.classement
                    .positions
                    .get(v)
                    .map(|&n| inv.captures[self.filtre.2[n]].id.clone())
            })
            .collect();
        if ids.len() > 1 {
            ui.label(format!("{} · {}", t.cibles, ids.len()));
            if ui.button(t.empiler).clicked() {
                self.modifier_registre(|r| r.empiler(&ids));
                return;
            }
            if ids.len() == 2 {
                if ui.button(t.exclure).clicked() {
                    self.modifier_registre(|r| {
                        r.exclusions.insert(paire(&ids[0], &ids[1]));
                    });
                    return;
                }
                if ui.button(t.comparer).clicked() {
                    self.faire(Geste::Comparer)
                }
            }
            return;
        }
        let Some(f) = self.fiche_choisie().cloned() else {
            return;
        };
        if let Some(pile) = inv.registre.piles.iter().find(|p| p.contains(&f.id)) {
            ui.label(format!("{} · {}", t.pile, pile.len()));
            if ui.button(t.separer).clicked() {
                self.modifier_registre(|r| r.separer(&f.id));
                return;
            }
            if ui.button(t.couverture).clicked() {
                self.modifier_registre(|r| {
                    if let Some(p) = r.piles.iter_mut().find(|p| p.contains(&f.id)) {
                        p.retain(|v| v != &f.id);
                        p.insert(0, f.id.clone());
                    }
                });
                return;
            }
        }
        if let Some(a) = &f.releve.aspect {
            ui.label(format!("{} · #{}", t.couleur, a.couleur));
            if ui.button(t.par_image).clicked() {
                self.classement.image = Some((Some(f.id.clone()), a.clone()));
                self.invalidation();
            }
            if ui.button(t.analyser).clicked() {
                self.rapprochements(&f);
            }
        } else if self.lecture.is_some() {
            ui.spinner();
        } else {
            ui.weak(t.indisponible);
        }
        if self.classement.analyse.is_some() {
            ui.spinner();
        }
        let mut comparer_avec = None;
        for (v, p) in &self.classement.proposees {
            ui.separator();
            ui.strong(raison(*p));
            ui.label(catalogue::cle(self.bibliotheque.racine(), v).unwrap_or_default());
            if ui.button(t.comparer).clicked() {
                comparer_avec = Some(v.clone())
            }
        }
        if let Some(v) = comparer_avec
            && self.classement.positions.contains_key(&v)
        {
            self.choisies = vec![f.visible.clone(), v];
            self.faire(Geste::Comparer);
            self.choisies = vec![f.visible];
        }
    }
    pub(super) fn suivi_capture(&mut self, ui: &mut egui::Ui) {
        let t = &tr().classement;
        let Some(f) = self.fiche_choisie().cloned() else {
            ui.weak(t.selection);
            return;
        };
        let s = self
            .inventaire
            .as_ref()
            .and_then(|i| i.registre.fiches.get(&f.cle))
            .cloned()
            .unwrap_or_default();
        ui.strong(&f.cle);
        if ui.button(t.instantane).clicked() {
            let r = self.bibliotheque.racine();
            if Fichiers::de(r, &f.visible)
                .and_then(|v| catalogue::observer(r, &v, true))
                .is_err()
            {
                self.signaler(t.echec)
            }
            self.relire();
        }
        for (n, v) in s.versions.iter().enumerate().rev() {
            let date = DateTime::from_timestamp(v.date as i64, 0)
                .map(|d| {
                    let date = d.with_timezone(&Local);
                    format!("{} {}", date.format("%F"), date.format("%T"))
                })
                .unwrap_or_default();
            let genre = if n > 0 && s.versions[n - 1].origine == v.origine {
                t.retouche
            } else {
                t.prise
            };
            ui.label(format!("{genre} · {date}"));
            ui.weak(format!(
                "{} · {}",
                v.id.get(..10).unwrap_or_default(),
                (v.types.iter().map(|n| nom_du_type(n)))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            if v.masques == f.releve.masques {
                if ui.small_button(t.apercu).clicked() {
                    self.demarrer_rapide(Some(v.clone()))
                }
            } else {
                ui.weak(t.protection);
            }
            if let Ok(Some(image)) = catalogue::version_gardee(self.bibliotheque.racine(), &s, v)
                && ui.small_button(t.liberer).clicked()
            {
                if let Err(e) = self.corbeille.jeter(&image) {
                    self.signaler((tr().bibliotheque.corbeille_incomplete)(&e))
                }
                self.relire();
            }
        }
        ui.separator();
        if s.usages.is_empty() {
            ui.label(t.aucune);
        }
        for (n, u) in s.usages.iter().enumerate() {
            let genre = match u.genre {
                Lien::Guide => t.guide,
                Lien::Studio => t.studio,
                Lien::Export => t.export,
                Lien::Ticket => t.ticket,
            };
            ui.strong(format!("{genre} · {}", u.lieu));
            ui.label(u.document.display().to_string());
            ui.weak(u.version.get(..10).unwrap_or_default());
            if !u.document.is_file() {
                ui.strong(t.rompu);
                // Seulement si rien n'est à cette place : un document qu'on ne peut pas lire
                // utilise encore la capture.
                if matches!(u.document.try_exists(), Ok(false)) {
                    self.detacher(ui, &f.cle, u);
                }
                continue;
            }
            if self.classement.a_detacher.as_ref() == Some(u) {
                self.classement.a_detacher = None;
            }
            if ui.button(t.ouvrir).clicked()
                && let Err(e) = plateforme::montrer_dans_le_dossier(&u.document)
            {
                self.signaler(e)
            }
            if u.revoir(&f.releve.version) {
                ui.strong(t.revoir);
                if ui
                    .add_enabled(!f.releve.erreur, egui::Button::new(t.approuver))
                    .clicked()
                {
                    let r = self.bibliotheque.racine();
                    let actuel = Fichiers::de(r, &f.visible)
                        .ok()
                        .map(|v| catalogue::Index::default().mettre_a_jour(&v, false));
                    if actuel.is_some_and(|r| !r.erreur && r.version == f.releve.version) {
                        self.modifier_registre(|r| {
                            r.suivi(&f.cle).usages[n].approuve = Some(f.releve.version.clone())
                        });
                    } else {
                        self.signaler(t.conflit);
                        self.relire()
                    }
                }
            }
        }
        ui.menu_button(t.usage, |ui| {
            for (g, l) in [(Lien::Ticket, t.ticket), (Lien::Export, t.export)] {
                if ui.button(l).clicked() {
                    self.classement.portee = Some(self.choisies.clone());
                    self.classement.dialogue = Some(Dialogue::nouveau(
                        Demande::ouvrir(t.usage, l, &["md", "png", "pdf", "json"]),
                        Some(g),
                    ));
                    ui.close();
                }
            }
        });
    }
    /// Retirer un lien rompu, en deux temps : le document peut n'être que déplacé.
    fn detacher(&mut self, ui: &mut egui::Ui, cle: &str, usage: &Usage) {
        let t = &tr().classement;
        if self.classement.a_detacher.as_ref() != Some(usage) {
            if ui.button(t.detacher).clicked() {
                self.classement.a_detacher = Some(usage.clone())
            }
            return;
        }
        ui.label(t.detacher_aide);
        ui.horizontal_wrapped(|ui| {
            if ui.button(t.detacher_confirmer).clicked() {
                self.classement.a_detacher = None;
                self.modifier_registre(|r| r.suivi(cle).usages.retain(|u| u != usage));
            }
            if ui.button(t.annuler).clicked() {
                self.classement.a_detacher = None;
            }
        });
    }
    pub(super) fn mesurer_espace(&mut self) {
        let Some(inv) = &self.inventaire else { return };
        let r = self.bibliotheque.racine().to_path_buf();
        let taches: Vec<_> = inv
            .captures
            .iter()
            .chain(&inv.orphelines)
            .map(|f| {
                (
                    f.cle.clone(),
                    f.projet.clone().unwrap_or_default(),
                    inv.registre.fiches.get(&f.cle).cloned(),
                )
            })
            .collect();
        let (tx, rx) = mpsc::channel();
        self.classement.volumes = Some(rx);
        let ctx = self.ctx.clone();
        let hote = self.hote;
        std::thread::spawn(move || {
            let mut comptage = catalogue::Comptage::default();
            let mut montants = BTreeMap::<String, catalogue::Volume>::new();
            for (cle, projet, s) in taches {
                let m = montants.entry(projet).or_default();
                if let Ok(chemins) =
                    Fichiers::nouveau(&r, &cle).and_then(|f| catalogue::chemins(&r, &f, s.as_ref()))
                {
                    let v = comptage.compter(&chemins);
                    m.octets += v.octets;
                    m.fichiers += v.fichiers;
                    m.partages += v.partages;
                    m.incomplet |= v.incomplet;
                } else {
                    m.incomplet = true
                }
            }
            let _ = tx.send(montants);
            ctx.request_repaint_of(hote);
        });
    }
    pub(in crate::gestionnaire) fn preparer_nettoyage(&mut self) {
        self.classement.bilans.clear();
        self.classement.messages.clear();
        let Some(inv) = &self.inventaire else { return };
        let r = self.bibliotheque.racine();
        for v in &self.choisies {
            let bilan = Fichiers::de(r, v)
                .and_then(|f| catalogue::bilan(r, &inv.registre, &f))
                .ok()
                .map(|mut b| {
                    if inv.registre_illisible || !inv.echecs.is_empty() {
                        b.motifs.push(Motif::Bibliotheque);
                    }
                    if Some(v) == self.ouverte.as_ref() && !b.motifs.contains(&Motif::Ouverte) {
                        b.motifs.insert(0, Motif::Ouverte);
                    }
                    b
                });
            self.classement.bilans.push((v.clone(), bilan));
        }
    }
    pub(in crate::gestionnaire) fn confirmer_nettoyage(&mut self) {
        let r = self.bibliotheque.racine();
        if self.forme != Forme::Fenetre
            || self.configuration.profils().confidentiel()
            || self.lecture.is_some()
            || !self
                .classement
                .bilans
                .iter()
                .map(|(v, _)| v)
                .eq(self.choisies.iter())
        {
            self.signaler(tr().classement.conflit);
            return;
        }
        let mut arret = None;
        for (v, bilan) in std::mem::take(&mut self.classement.bilans) {
            let cle = catalogue::cle(r, &v).unwrap_or_default();
            let Some(b) = bilan.filter(|b| !b.bloque() && self.ouverte.as_ref() != Some(&v)) else {
                self.classement.messages.push((cle, false));
                continue;
            };
            let resultat = Fichiers::de(r, &v).and_then(|f| {
                catalogue::modifier(r, |reg| {
                    let maintenant = catalogue::bilan(r, reg, &f)?;
                    if maintenant != b || maintenant.bloque() {
                        return Err(io::ErrorKind::AlreadyExists.into());
                    }
                    let _garde = catalogue::garder(r, &f)?;
                    // Les chemins sont toujours dans l'ordre de l'ADR 0014.
                    for p in &b.chemins {
                        if p.try_exists()? {
                            self.corbeille.jeter(p).map_err(io::Error::other)?
                        }
                    }
                    reg.fiches.remove(&cle);
                    Ok(())
                })
            });
            self.classement.messages.push((cle, resultat.is_ok()));
            if let Err(e) = resultat {
                arret = Some(e);
                break;
            }
        }
        self.preparee = None;
        match arret {
            // Refusée par la corbeille du système : le dire, avec sa raison.
            Some(e) if e.kind() == io::ErrorKind::Other => {
                self.signaler((tr().bibliotheque.corbeille_interrompue)(&e.to_string()))
            }
            Some(_) => self.signaler(tr().classement.conflit),
            None => {}
        }
        self.relire();
        self.mesurer_espace();
    }
    pub(super) fn nettoyage(&mut self, ui: &mut egui::Ui) {
        let t = &tr().classement;
        ui.label(t.attention);
        ui.strong(t.espace);
        let p = &mut self.classement;
        if let Some(rx) = &p.volumes {
            if let Ok(m) = rx.try_recv() {
                p.montants = m;
                p.volumes = None;
            } else {
                ui.spinner();
            }
        }
        for (nom, v) in &p.montants {
            ui.label(format!(
                "{} · {} · {} {} · {} {}",
                if nom.is_empty() { t.sans } else { nom },
                v.octets,
                v.fichiers,
                t.fichiers,
                v.partages,
                t.partages
            ));
            if v.incomplet {
                ui.weak(t.partiels);
            }
        }
        ui.separator();
        ui.label(format!("{} · {}", t.cibles, self.choisies.len()));
        if ui
            .add_enabled(!self.choisies.is_empty(), egui::Button::new(t.simuler))
            .clicked()
        {
            self.preparer_nettoyage()
        }
        let mut autorise = 0;
        for (v, b) in &self.classement.bilans {
            ui.strong(catalogue::cle(self.bibliotheque.racine(), v).unwrap_or_default());
            if let Some(b) = b {
                ui.label(format!(
                    "{} · {} {}",
                    b.volume.octets, b.volume.fichiers, t.fichiers
                ));
                for p in b.chemins.iter().filter(|p| p.is_file()) {
                    ui.weak(
                        p.strip_prefix(self.bibliotheque.racine())
                            .unwrap_or(p)
                            .display()
                            .to_string(),
                    );
                }
                for m in &b.motifs {
                    ui.label(motif(*m));
                }
                if !b.bloque() && crate::epingle::atelier::epinglee(&self.ctx, v) {
                    ui.label(t.epinglee);
                }
                if !b.bloque() {
                    autorise += 1;
                    if b.reprise {
                        ui.label(t.reprise);
                    }
                }
            } else {
                ui.label(t.refus);
            }
        }
        if !self.classement.bilans.is_empty() {
            if ui
                .add_enabled(
                    autorise > 0 && self.lecture.is_none(),
                    egui::Button::new(format!("{} ({autorise})", t.corbeille)),
                )
                .clicked()
            {
                self.confirmer_nettoyage();
            }
            if ui.button(t.annuler).clicked() {
                self.classement.bilans.clear()
            }
        }
        self.messages(ui)
    }
}
