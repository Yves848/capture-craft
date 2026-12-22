use super::*;
fn marque(c: &Partage) -> Option<String> {
    let f = c.configuration().filigrane;
    f.a_l_enregistrement
        .then(|| empreinte_sha256(&serde_json::to_vec(&f.dessin).expect("filigrane")))
}
fn proteger(c: &Partage, image: &ImageRvba) -> Resultat<ImageRvba> {
    let tampon = c.tampon(SortieDeLImage::Enregistrement);
    if tampon.alerte() || c.profils().confidentiel() {
        return Err(tr().partage.verification_requise.into());
    }
    tampon.poser(image)
}
fn ajouter(
    c: &Partage,
    d: &mut Dossier,
    image: &ImageRvba,
    nom: String,
    legende: String,
) -> Resultat<()> {
    let nom = if nom.trim().is_empty() {
        format!("{} {}", tr().relecture.vue, d.vues.len() + 1)
    } else {
        nom
    };
    d.ajouter(&proteger(c, image)?, nom, legende)
        .map_err(erreur)
}
fn origine(doc: &Document, o: &OrigineChargee) -> Resultat<ImageRvba> {
    ccraft_coeur::studio::Source::document(doc, o)
        .map(|s| s.image)
        .map_err(|_| tr().relecture.format.to_owned())
}
fn creer(c: &Partage, titre: String) -> Dossier {
    let mut d = disque::nouveau(if titre.trim().is_empty() {
        tr().relecture.titre.into()
    } else {
        titre
    });
    d.marque = marque(c);
    d
}
impl Atelier {
    pub fn editeur(c: &Partage, doc: Document, o: Arc<OrigineChargee>) -> Box<Self> {
        Self::lancer(c, move |c| {
            let mut d = creer(c, String::new());
            ajouter(c, &mut d, &origine(&doc, &o)?, String::new(), String::new())?;
            Ok(d)
        })
    }
    pub fn variantes(c: &Partage, vues: Vec<(String, Vec<u8>)>) -> Box<Self> {
        Self::lancer(c, move |c| {
            let mut d = creer(c, String::new());
            for (nom, b) in vues {
                ajouter(
                    c,
                    &mut d,
                    &decoder_png(&b).map_err(|_| tr().relecture.format)?.image,
                    nom,
                    String::new(),
                )?
            }
            if d.vues.is_empty() {
                return Err(tr().relecture.format.into());
            }
            Ok(d)
        })
    }
    pub fn etapes(c: &Partage, titre: String, etapes: Vec<Etape>) -> Box<Self> {
        Self::lancer(c, move |c| {
            let mut d = creer(c, titre);
            if etapes.is_empty() {
                let t = &tr().relecture;
                d.titre = t.essai.into();
                let image = decoder_png(include_bytes!("../../../essai/recette/livraison.png"))
                    .map_err(|_| t.format)?
                    .image;
                ajouter(c, &mut d, &image, t.exemple.into(), String::new())?;
                let retour = Retour {
                    format: "capture-craft/retour".into(),
                    version: 1,
                    revision: d.revision(),
                    messages: vec![Message {
                        id: disque::identifiant(),
                        parent: None,
                        vue: 0,
                        zone: Some([220, 262, 151, 53]),
                        nature: Nature::Probleme,
                        auteur: "L.".into(),
                        texte: t.expliquer.into(),
                    }],
                };
                d.importer(&serde_json::to_vec(&retour).map_err(|_| t.format)?)
                    .map_err(erreur)?;
            }
            for e in etapes {
                let p = e.prise()?;
                ajouter(
                    c,
                    &mut d,
                    &origine(&p.document, &p.origine()?)?,
                    String::new(),
                    e.legende,
                )?;
            }
            Ok(d)
        })
    }
}
impl Interface {
    pub(super) fn dialogue(&mut self, a: Action) {
        let t = &tr().relecture;
        let sauver = |titre: &str, nom: &str, ext: &'static [&'static str]| {
            let mut demande = Demande::enregistrer(titre, nom, ext[0]);
            demande.filtre = Some((ext[0].into(), ext));
            demande
        };
        let demande = match a {
            Action::Ouvrir => Demande::ouvrir(t.ouvrir, "json", &["json"]),
            Action::Sauver => sauver(t.sauver, "relecture-privee.json", &["json"]),
            Action::Importer => Demande::ouvrir(t.importer, "json", &["json"]),
            Action::Ajouter | Action::Corriger => Demande::ouvrir(
                if a == Action::Ajouter {
                    t.ajouter
                } else {
                    t.corriger
                },
                t.vue,
                &["png", "json"],
            ),
            Action::Lecteur => sauver(t.lecteur, "relecture.html", &["html"]),
            Action::Rapport => Demande::dossier(t.rapport),
        };
        self.dialogue = Some(Dialogue::nouveau(demande, a))
    }
    pub(super) fn fichier(
        &mut self,
        d: &mut Dossier,
        a: Action,
        p: &Path,
        c: &Partage,
        generation: u64,
    ) -> Resultat<String> {
        let t = &tr().relecture;
        let verifier = || -> Resultat<()> {
            if c.profils().confidentiel() || c.generation() != generation {
                Err(t.generation.into())
            } else {
                Ok(())
            }
        };
        verifier()?;
        match a {
            Action::Ouvrir => {
                if self.modifie {
                    return Err(t.ecraser.into());
                }
                let nouveau = disque::ouvrir(p).map_err(erreur)?;
                if nouveau.marque != marque(c) {
                    return Err(t.filigrane.into());
                }
                *d = nouveau;
                *self = Self {
                    verifiees: vec![false; d.vues.len()],
                    ..Default::default()
                };
                return Ok(t.prive.into());
            }
            Action::Sauver => {
                let b = d.octets().map_err(erreur)?;
                verifier()?;
                disque::ecrire(p, &b).map_err(erreur)?;
                self.modifie = false;
            }
            Action::Ajouter | Action::Corriger => {
                let image = crate::extraction::disque::charger(p)
                    .map_err(|_| t.format)?
                    .image;
                if a == Action::Ajouter {
                    ajouter(c, d, &image, String::new(), String::new())?;
                    self.vue = d.vues.len() - 1
                } else {
                    d.remplacer(self.vue, &proteger(c, &image)?)
                        .map_err(erreur)?
                }
                self.modifier(d);
                self.textures = [None, None];
                self.tableau.recherche = Recherche::default();
                return Ok(format!(
                    "{} · V{}",
                    d.vues[self.vue].nom,
                    d.vues[self.vue].images.len()
                ));
            }
            Action::Importer => {
                let n = disque::importer(d, p).map_err(erreur)?;
                if n > 0 {
                    self.modifier(d);
                    self.tableau = Tableau::default();
                }
                self.onglet = Onglet::Retours;
                return Ok(format!("{} · {n}", t.ajouts));
            }
            Action::Lecteur | Action::Rapport => {
                if self.verifiees.len() != d.vues.len() || !self.verifiees.iter().all(|v| *v) {
                    return Err(t.confirme.into());
                }
                if d.marque != marque(c) || c.tampon(SortieDeLImage::Enregistrement).alerte() {
                    return Err(t.filigrane.into());
                }
                for v in &d.vues {
                    crate::appli::partage::verifier_sortie(
                        c,
                        None,
                        &v.actuelle().pixels().map_err(erreur)?,
                    )?
                }
                let visa = d.visa().map_err(erreur)?;
                let en = courante() == Langue::Anglais;
                if a == Action::Lecteur {
                    let html = d.lecteur(&visa, self.discussions, en).map_err(erreur)?;
                    verifier()?;
                    disque::ecrire(p, html.as_bytes()).map_err(erreur)?;
                } else {
                    verifier()?;
                    disque::rapport(&p.join("relecture"), d, &visa, en).map_err(erreur)?;
                }
            }
        }
        Ok(t.sauve.into())
    }
}
