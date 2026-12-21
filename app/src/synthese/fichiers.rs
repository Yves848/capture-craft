use super::*;
use crate::studio::disque::ecrire;

fn image(p: &Prise, e: &Extrait, c: &Partage, sortie: SortieDeLImage) -> Resultat<ImageRvba> {
    let generation = c.generation();
    let i = p.exporter(e).map_err(erreur)?;
    let tampon = c.tampon(sortie);
    if c.profils().confidentiel() || tampon.alerte() {
        return Err(tr().partage.verification_requise.into());
    }
    let i = tampon.poser(&i)?;
    partage::verifier_sortie(c, None, &i)?;
    if c.generation() != generation {
        return Err(tr().partage.verification_requise.into());
    }
    Ok(i)
}
fn ajouter(projet: &mut Projet, plan: Plan) {
    let avant = projet.etat.clone();
    if !projet.peut_annuler()
        && avant.extraits.len() == 1
        && avant.extrait().plan == Plan::default()
    {
        let e = projet.etat.courant();
        e.plan = plan;
        e.revoir = true;
        e.issu_modele = true;
    } else {
        projet.etat.ajouter(nom_libre(&avant), plan, true);
    }
    projet.memoriser(avant);
}
impl Atelier {
    pub(super) fn demander(&mut self, choix: Fichier) {
        if self.dialogue.is_some() {
            return;
        }
        let t = &tr().synthese;
        let mut d = match choix {
            Fichier::Sauver => Demande::enregistrer(t.projet, "extraits.json", "json"),
            Fichier::Modele => Demande::enregistrer(t.modele, "modele-extrait.json", "json"),
            Fichier::Ouvrir => Demande::ouvrir(t.ouvrir, "json", &["json"]),
            Fichier::Appliquer => Demande::ouvrir(t.appliquer, "json", &["json"]),
            Fichier::Nouvelle => Demande::ouvrir(t.nouvelle, "png/json", &["png", "json"]),
            Fichier::Guide => Demande::dossier(t.guide),
            Fichier::Lot => Demande::dossier(t.lot),
            Fichier::Png | Fichier::Studio => Demande::enregistrer(t.png, "extrait.png", "png"),
        };
        // Le dialogue d’enregistrement des images filtre sur PNG par défaut.
        if matches!(choix, Fichier::Sauver | Fichier::Modele) {
            d.filtre = Some(("json".into(), &["json"]));
        }
        self.dialogue = Some(Dialogue::nouveau(d, choix))
    }
    pub(super) fn copier(&self, ctx: &egui::Context, c: &Partage) -> Resultat<()> {
        self.serie.verifier()?;
        let i = image(
            &self.serie.prise,
            self.serie.projet.etat.extrait(),
            c,
            SortieDeLImage::Copie,
        )?;
        self.serie.verifier()?;
        crate::plateforme::copier_image_en_memoire(ctx, &i)
    }
    pub(super) fn fichier(
        &mut self,
        choix: Fichier,
        f: &Path,
        c: &Partage,
    ) -> Resultat<Option<Operation>> {
        if c.profils().confidentiel() {
            return Err(tr().synthese.confidentiel.into());
        }
        let dest = |octets: &[u8]| ecrire(f, octets).map_err(|_| erreur(Refus::Destination));
        let format = || erreur(Refus::Format);
        match choix {
            Fichier::Nouvelle => {
                if self.serie.fiches.len() >= 256 {
                    return Err(erreur(Refus::Limite));
                }
                self.serie.fiches.push(Fiche::de(f));
                if let Err(e) = self.changer(self.serie.fiches.len() - 1) {
                    self.serie.fiches.pop();
                    return Err(e);
                }
            }
            Fichier::Ouvrir => {
                let p = self.serie.fiches[self.serie.actif]
                    .charger()
                    .map_err(erreur)?;
                self.serie.projet =
                    Projet::lire(&disque::lire(f).map_err(erreur)?, &p).map_err(erreur)?;
                self.serie.fiches[self.serie.actif].modifie = false;
                self.serie.fiches[self.serie.actif].ambigu = false;
                self.vue.apercu = false;
            }
            Fichier::Appliquer => {
                let m: Modele = serde_json::from_slice(&disque::lire(f).map_err(erreur)?)
                    .map_err(|_| format())?;
                return Ok(Some(Operation::Recaler(m)));
            }
            Fichier::Modele | Fichier::Sauver => {
                self.serie.verifier()?;
                let json = if choix == Fichier::Modele {
                    let m =
                        Modele::creer(&self.serie.prise, &self.serie.projet.etat.extrait().plan)
                            .map_err(erreur)?;
                    serde_json::to_vec_pretty(&m)
                } else {
                    serde_json::to_vec(&self.serie.projet)
                }
                .map_err(|_| format())?;
                if json.len() > 16 * 1024 * 1024 {
                    return Err(erreur(Refus::Limite));
                }
                dest(&json)?;
                if choix == Fichier::Sauver {
                    self.serie.fiches[self.serie.actif].modifie = false
                }
            }
            Fichier::Lot | Fichier::Guide => {
                return Ok(Some(Operation::Exporter {
                    guide: choix == Fichier::Guide,
                    dossier: f.to_owned(),
                }));
            }
            Fichier::Png | Fichier::Studio => {
                self.serie.verifier()?;
                let i = image(
                    &self.serie.prise,
                    self.serie.projet.etat.extrait(),
                    c,
                    SortieDeLImage::Enregistrement,
                )?;
                let png = encoder_png(&i).map_err(|_| erreur(Refus::Limite))?;
                self.serie.verifier()?;
                dest(&png)?;
                if choix == Fichier::Studio {
                    self.studio = Some(
                        crate::studio::Atelier::bibliotheque(&[f.to_owned()], c)
                            .map_err(|e| crate::studio::incident(e).to_owned())?,
                    )
                }
            }
        }
        Ok(None)
    }
}

impl Serie {
    pub(super) fn appliquer(&mut self, m: &Modele) -> Resultat<()> {
        let mut echecs = 0;
        for (i, f) in self.fiches.iter_mut().enumerate() {
            let p = match f.charger() {
                Ok(p) => p,
                Err(_) => {
                    f.ambigu = true;
                    echecs += 1;
                    continue;
                }
            };
            if f.editeur.is_none() {
                f.signature = Some(p.source.empreinte.clone())
            }
            let projet = if i == self.actif {
                &mut self.projet
            } else {
                f.projet.get_or_insert_with(|| {
                    Projet::nouveau(&p, format!("{} 1", tr().synthese.extrait))
                })
            };
            match m.appliquer(&p) {
                Ok(plan) if projet.etat.extraits.len() < 64 => {
                    ajouter(projet, plan);
                    f.ambigu = false;
                    f.modifie = true
                }
                _ => {
                    f.ambigu = true;
                    echecs += 1
                }
            }
        }

        if echecs > 0 {
            return Err(format!("{} · {echecs}", tr().synthese.reperes));
        }
        Ok(())
    }
    fn verifier(&self) -> Resultat<()> {
        let f = &self.fiches[self.actif];
        if f.ambigu {
            return Err(erreur(Refus::Reperes));
        }
        let p = f.charger().map_err(erreur)?;
        self.projet.verifier(&p).map_err(erreur)
    }
    pub(super) fn livrer(&self, guide: bool, f: &Path, c: &Partage) -> Resultat<()> {
        self.verifier()?;
        let generation = c.generation();
        let mut png = vec![];
        let mut taille = 0;
        let mut rendre = |p: &Prise, e: &Extrait| -> Resultat<()> {
            let i = image(p, e, c, SortieDeLImage::Enregistrement)?;
            let octets = encoder_png(&i).map_err(|_| erreur(Refus::Limite))?;
            taille += octets.len();
            if taille > 512 * 1024 * 1024 {
                return Err(erreur(Refus::Limite));
            }
            png.push(octets);
            Ok(())
        };
        if guide {
            for e in &self.projet.etat.extraits {
                rendre(&self.prise, e)?
            }
        } else {
            for (i, fiche) in self.fiches.iter().enumerate() {
                if fiche.ambigu {
                    return Err(erreur(Refus::Reperes));
                }
                let p = fiche.charger().map_err(erreur)?;
                let projet = if i == self.actif {
                    &self.projet
                } else {
                    fiche.projet.as_ref().ok_or_else(|| erreur(Refus::Revoir))?
                };
                projet.verifier(&p).map_err(erreur)?;
                rendre(&p, projet.etat.extrait())?;
            }
            for fiche in &self.fiches {
                fiche.charger().map_err(erreur)?;
            }
        }
        self.verifier()?;
        if c.generation() != generation {
            return Err(tr().partage.verification_requise.into());
        }
        if !guide {
            return disque::lot(f, &png).map_err(erreur);
        }
        let g = ccraft_coeur::mode_operatoire("", tr().synthese.etape, &vec![""; png.len()]);
        let dossier = f.join("guide-extraits");
        let incident = || erreur(Refus::Destination);
        std::fs::create_dir(&dossier).map_err(|_| incident())?;
        let mut crees = vec![];
        for (nom, octets) in g
            .images
            .iter()
            .map(String::as_str)
            .zip(png.iter().map(Vec::as_slice))
            .chain([(ccraft_coeur::TEXTE_DU_MODE_OPERATOIRE, g.texte.as_bytes())])
        {
            let dest = dossier.join(nom);
            if ecrire(&dest, octets).is_err() {
                for p in crees {
                    let _ = std::fs::remove_file(p);
                }
                let _ = std::fs::remove_dir(&dossier);
                return Err(incident());
            }
            crees.push(dest);
        }
        Ok(())
    }
}

pub(super) enum Operation {
    Recaler(Modele),
    Exporter { guide: bool, dossier: PathBuf },
}
impl Atelier {
    // La série en cours de calcul est isolée de l'éditeur. La fermeture du
    // canal ou un changement de profil invalide le retour.
    pub(super) fn lancer(&mut self, ctx: &egui::Context, c: &Partage, op: Operation) {
        let mut serie = self.serie.clone();
        let modele = matches!(op, Operation::Recaler(_));
        let generation = c.generation();
        let (tx, reception) = mpsc::channel();
        self.travail = Some(Travail {
            reception,
            modele,
            generation,
        });
        let c = c.clone();
        let hote = ctx.viewport_id();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let bilan = if c.generation() != generation || c.profils().confidentiel() {
                Err(tr().partage.verification_requise.into())
            } else {
                match op {
                    Operation::Recaler(m) => serie.appliquer(&m),
                    Operation::Exporter { guide, dossier } => serie.livrer(guide, &dossier, &c),
                }
            };
            let _ = tx.send((serie, bilan));
            ctx.request_repaint_of(hote);
        });
    }
    pub(super) fn suivre_travail(&mut self, ui: &mut egui::Ui, c: &Partage) -> bool {
        let Some(t) = &self.travail else { return false };
        let lib = &tr().synthese;
        match t.reception.try_recv() {
            Ok((serie, r)) if c.generation() == t.generation => {
                if t.modele {
                    self.serie = serie;
                    self.vue.apercu = !self.serie.fiches[self.serie.actif].ambigu;
                }
                self.avis = r.err().unwrap_or_else(|| {
                    if t.modele {
                        lib.revoir.into()
                    } else {
                        lib.fait.into()
                    }
                });
            }
            Err(mpsc::TryRecvError::Empty) => {
                ui.vertical_centered(|ui| {
                    ui.add_space(ui.available_height() * 0.4);
                    ui.spinner();
                    ui.strong(if t.modele { lib.appliquer } else { lib.livrer });
                });
                return true;
            }
            _ => self.avis = tr().partage.verification_requise.into(),
        }
        self.travail = None;
        false
    }
}
