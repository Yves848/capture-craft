use super::*;
use ccraft_coeur::{Couleur, Graisse, LigneLue};

enum Source {
    Guide(String, Vec<Etape>),
    Sequence(Film, Regle, Option<u64>),
}
impl Atelier {
    pub(crate) fn donnees(c: &Partage, titre: String, etapes: Vec<Etape>) -> Self {
        let mut a = Atelier::nouveau(c);
        a.donnees = Some(Box::new(Travail::lancer(c, Source::Guide(titre, etapes))));
        a
    }
    pub(in crate::instant) fn serie_enregistree(&mut self, c: &Partage) {
        self.demo.en_pause();
        self.donnees = Some(Box::new(Travail::lancer(
            c,
            Source::Sequence(self.film.clone(), self.regle.clone(), self.fin_demo),
        )));
    }
}
impl Travail {
    fn lancer(c: &Partage, source: Source) -> Self {
        let (tx, rx) = mpsc::channel();
        let mut t = Self::default();
        t.total = match &source {
            Source::Guide(_, g) => g.len(),
            Source::Sequence(f, ..) => f.vues().len(),
        };
        t.reception = Some(rx);
        t.synthese = t.total == 0;
        let annule = t.annule.clone();
        let progression = t.progression.clone();
        let c = c.clone();
        let generation = c.generation();
        std::thread::spawn(move || {
            let resultat = charger(
                source,
                &c,
                || {
                    if annule.load(Ordering::Acquire)
                        || c.generation() != generation
                        || c.profils().confidentiel()
                    {
                        return Err(tr().instant.confidentiel.to_owned());
                    }
                    progression.fetch_add(1, Ordering::Relaxed);
                    Ok(())
                },
                &annule,
            );
            let _ = tx.send(resultat);
        });
        t
    }
}
fn charger(
    source: Source,
    c: &Partage,
    verifier: impl Fn() -> Resultat<()>,
    annule: &AtomicBool,
) -> Resultat<Serie> {
    let mut vues = vec![];
    let langue = c.langue_du_texte();
    let mut poids = 0;
    let mut lectures = vec![];
    let mut ajouter = |image: ImageRvba,
                       temps: Vec<u64>,
                       legende: String,
                       nom: String,
                       incertain: bool|
     -> Resultat<()> {
        poids += image.octets().len();
        if poids > BUDGET {
            return Err(tr().instant.limite.into());
        }
        let lignes = crate::lecture::lire_les_mots(&image, langue.as_deref()).unwrap_or_default();
        let zones = reperer(&image, &lignes)
            .into_iter()
            .map(Into::into)
            .collect();
        let incomplete = incertain || lignes.is_empty();
        lectures.push(lignes);
        vues.push(Vue {
            lecture_incomplete: incomplete,
            temps,
            base: Arc::new(image),
            zones,
            legende: Champ::de(legende),
            nom,
            verifiee: false,
        });
        Ok(())
    };
    let (titre, fin) = match source {
        Source::Guide(titre, etapes) => {
            if etapes.is_empty() {
                return essai();
            }
            if etapes.len() > 256 {
                return Err(tr().instant.limite.into());
            }
            for e in etapes {
                verifier()?;
                let p = e.prise()?;
                if p.document
                    .illustration
                    .as_ref()
                    .is_some_and(|i| !i.validee(&p.document))
                {
                    return Err(tr().illustration.revoir.into());
                }
                let image = p
                    .origine()?
                    .aplatir(&p.document)
                    .map_err(|e| e.to_string())?;
                let nom = e
                    .fiche
                    .visible
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned();
                ajouter(image, vec![], e.legende, nom, false)?;
            }
            (titre, None)
        }
        Source::Sequence(f, r, fin) => {
            let protections = demo::protections(&f, &r, annule)?;
            for (v, (masques, doute)) in f.vues().iter().zip(protections) {
                verifier()?;
                let image = proteger(&v.image, &masques, None).map_err(erreur)?;
                ajouter(
                    image,
                    v.instants().collect(),
                    (tr().instant.seconde)(v.debut()),
                    String::new(),
                    doute,
                )?;
            }
            (tr().demo.titre.into(), fin)
        }
    };
    let mentions = relever(&titre);
    let noms = Connus::de(
        vues.iter()
            .flat_map(|v| {
                v.zones
                    .iter()
                    .map(|z| &z.donnee)
                    .chain(v.legende.mentions.iter().map(|m| &m.donnee))
            })
            .chain(mentions.iter().map(|m| &m.donnee)),
    );
    for (v, lignes) in vues.iter_mut().zip(lectures) {
        if annule.load(Ordering::Acquire) {
            return Err(tr().demo.annuler.into());
        }
        v.zones = noms
            .zones(&v.base, &lignes)
            .into_iter()
            .map(Into::into)
            .collect();
    }
    Serie::nouvelle(titre, vues, fin)
}

/// Des cadres de lecture connus permettent l'essai complet, même sans OCR installé.
pub(super) fn essai() -> Resultat<Serie> {
    let t = &tr().exemple;
    let bleu = Couleur::opaque(28, 53, 92);
    let mut vues = vec![];
    for (i, (ms, fin, pourcent, etat)) in [
        (0, 900, 24, t.envoi),
        (1100, 2600, 68, t.echec),
        (2800, 4000, 82, t.relance),
    ]
    .into_iter()
    .enumerate()
    {
        let mut pixels = [248, 250, 255, 255].repeat(800 * 314);
        for y in 88..96 {
            for x in 34..766 {
                let b = (y * 800 + x) * 4;
                pixels[b..b + 4].copy_from_slice(if x < 34 + 732 * pourcent / 100 {
                    if i == 1 {
                        &[191, 58, 50, 255]
                    } else {
                        &[28, 112, 212, 255]
                    }
                } else {
                    &[218, 226, 240, 255]
                });
            }
        }
        let base = ImageRvba::new(800, 314, pixels).map_err(|e| e.to_string())?;
        let mut annotations = vec![
            texte(34., 22., t.document, 29., bleu, Graisse::Grasse),
            texte(
                655.,
                22.,
                &format!("{pourcent} %"),
                29.,
                bleu,
                Graisse::Grasse,
            ),
            texte(34., 240., etat, 25., bleu, Graisse::Grasse),
        ];
        let mut lignes = vec![];
        let mut ligne = |x, y, l, s: &str| {
            annotations.push(texte(x, y, s, 22., bleu, Graisse::Normale));
            lignes.push(LigneLue {
                texte: s.into(),
                cadre: [x, y, l, 29.],
                mots: vec![],
            });
        };
        let (a, b) = if i == 1 { (174., 120.) } else { (120., 174.) };
        ligne(34., a, 185., t.lea);
        ligne(250., a, 365., "lea.martin@example.org");
        ligne(34., b, 185., t.louis);
        ligne(250., b, 365., "louis.martin@example.org");
        if i == 2 {
            ligne(560., 242., 160., t.initiale)
        }
        let base = annoter_direct(&base, &annotations).map_err(|e| e.to_string())?;
        let zones = reperer(&base, &lignes)
            .into_iter()
            .map(Into::into)
            .collect();
        vues.push(Vue {
            base: Arc::new(base),
            temps: vec![ms, fin],
            zones,
            legende: Champ::de(if i == 1 { t.legende_essai } else { etat }.into()),
            nom: format!("{}.png", i + 1),
            lecture_incomplete: false,
            verifiee: false,
        });
    }
    Serie::nouvelle(t.envoi.into(), vues, Some(4200))
}
