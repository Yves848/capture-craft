//! Les documents de départ restent inchangés. L'accord porte sur un plan figé.
//! Une autre destination, un autre profil ou une nouvelle analyse invalide l'aperçu.
use crate::{
    composants::bouton_principal,
    configuration::Partage,
    dialogues::{self, Demande, Dialogue, Place},
    extraction::disque::charger,
    langue::{Langue, courante, tr},
    plateforme,
    selection::texture,
};
use ccraft_coeur::{
    Document, ImageRvba, LigneLue, OrigineChargee, SortieDeLImage, decoder_png, diffusion::*,
    empreinte_sha256,
};
use eframe::egui;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
};
#[path = "../../../commun/diffusion.rs"]
mod disque;
use disque::{Destination, Etat, Image, Inventaire, Journal, Plan};
mod interface;

#[derive(Clone, Copy, PartialEq, Default)]
enum Onglet {
    #[default]
    Depot,
    Actualiser,
    Journal,
}
#[derive(Clone, Copy)]
enum Ouvrir {
    Source,
    Correction,
    Dossier,
    Document,
}
struct Analyse {
    inv: Inventaire,
    mots: [Vec<LigneLue>; 2],
}
type Favoris = Vec<(PathBuf, Destination)>;
#[derive(Default)]
pub struct Atelier {
    generation: u64,
    prive: PathBuf,
    onglet: Onglet,
    source: Option<Image>,
    correction: Option<Image>,
    exemple: bool,
    dossier: Option<PathBuf>,
    document: Option<PathBuf>,
    dialogue: Option<Dialogue<Ouvrir>>,
    destination: Destination,
    description: String,
    complement: bool,
    analyse: Option<Analyse>,
    attente: Option<mpsc::Receiver<Bilan<Analyse>>>,
    rang: usize,
    plan: Option<Plan>,
    accord: bool,
    message: String,
    copie: String,
    favoris: Favoris,
    historique: Vec<(String, Journal)>,
    retrait: Option<(String, String)>,
    textures: [Option<egui::TextureHandle>; 2],
    rendu: Option<(Style, ImageRvba)>,
    biblio: Option<PathBuf>,
    connus: Vec<PathBuf>,
}
fn erreur(e: Refus) -> String {
    let t = &tr().diffusion;
    match e {
        Refus::Source => t.source,
        Refus::Limite => t.limite,
        Refus::Nom => t.nom_invalide,
        Refus::Texte => t.texte,
        Refus::Destination => t.destination,
        Refus::Conflit => t.conflit,
        Refus::Choix => t.selection,
        Refus::Accord => t.accord,
        Refus::Journal => t.illisible,
        Refus::Protege => t.protection,
    }
    .into()
}
fn principal(ui: &mut egui::Ui, s: &str, ok: bool) -> bool {
    bouton_principal(ui, None, s, ok, None, None).clicked()
}
impl Atelier {
    fn creer(c: &Partage) -> Self {
        let mut a = Self {
            generation: c.generation(),
            ..Self::default()
        };
        if let Ok(p) = c.fichier() {
            a.prive = p.with_file_name("diffusion");
            let f = a.prive.join("favoris.json");
            if f.exists() {
                match std::fs::read(&f)
                    .ok()
                    .and_then(|b| serde_json::from_slice::<Favoris>(&b).ok())
                {
                    Some(v) => a.favoris = v,
                    None => a.message = tr().diffusion.erreur_favoris.into(),
                }
            }
        }
        a
    }
    fn proteger(mut im: Image, c: &Partage) -> Bilan<Image> {
        let t = c.tampon(SortieDeLImage::Enregistrement);
        if t.alerte() || c.profils().confidentiel() {
            return Err(Refus::Protege);
        }
        im.pixels = disque::opaque(t.poser(&im.pixels).map_err(|_| Refus::Protege)?)?;
        Ok(im)
    }
    pub fn editeur(c: &Partage, d: Document, o: Arc<OrigineChargee>) -> Box<Self> {
        let mut a = Self::creer(c);
        match ccraft_coeur::studio::Source::document(&d, &o)
            .map_err(|_| Refus::Protege)
            .and_then(|s| {
                Self::proteger(
                    Image {
                        pixels: s.image,
                        origine: s.empreinte,
                        fichier: None,
                    },
                    c,
                )
            }) {
            Ok(i) => a.source = Some(i),
            Err(e) => a.message = erreur(e),
        }
        Box::new(a)
    }
    pub fn bibliotheque(c: &Partage, base: &Path, fichiers: &[PathBuf]) -> Box<Self> {
        let mut a = Self::creer(c);
        a.biblio = Some(base.to_owned());
        let res = (|| {
            if fichiers.is_empty() {
                let exemple = |b: &[u8]| {
                    Self::proteger(
                        Image {
                            pixels: decoder_png(b).map_err(|_| Refus::Source)?.image,
                            origine: empreinte_sha256(b),
                            fichier: None,
                        },
                        c,
                    )
                };
                a.source = Some(exemple(include_bytes!(
                    "../../../essai/diffusion/billet.png"
                ))?);
                a.correction = Some(exemple(include_bytes!(
                    "../../../essai/diffusion/correction.png"
                ))?);
                a.exemple = true;
            } else {
                a.source = Some(Self::proteger(Image::ouvrir(&fichiers[0])?, c)?);
                if let Some(p) = fichiers.get(1) {
                    a.correction = Some(Self::proteger(Image::ouvrir(p)?, c)?)
                }
                a.connaitre();
            }
            if a.correction.is_some() {
                a.onglet = Onglet::Actualiser
            }
            Ok::<_, Refus>(())
        })();
        if let Err(e) = res {
            a.message = erreur(e)
        }
        Box::new(a)
    }
    fn connaitre(&mut self) {
        self.connus.clear();
        if let Some(r) = &self.biblio
            && let Some(p) = self.source.as_ref().and_then(|i| i.fichier.as_deref())
            && let Ok(f) = crate::catalogue::Fichiers::de(r, p)
            && let Ok(reg) = crate::catalogue::lire(r)
            && let Some(s) = reg.fiches.get(&f.cle)
        {
            self.connus = s.usages.iter().map(|u| u.document.clone()).collect()
        }
    }
    fn enregistrer_usage(&self, plan: &Plan) -> bool {
        use ccraft_coeur::classement::{Lien, Usage};
        let Some(r) = &self.biblio else { return true };
        let source = if self.onglet == Onglet::Actualiser {
            &self.correction
        } else {
            &self.source
        };
        let Some(p) = source.as_ref().and_then(|i| i.fichier.as_deref()) else {
            return true;
        };
        let Ok(f) = crate::catalogue::Fichiers::de(r, p) else {
            return true;
        };
        let Ok(s) = f.stamp().and_then(|empreinte| f.lecture(&empreinte)) else {
            return false;
        };
        let genre = if self.onglet == Onglet::Depot && self.destination.cible != Cible::Markdown {
            Lien::Ticket
        } else {
            Lien::Export
        };
        plan.fichiers.keys().all(|rel| {
            crate::catalogue::rattacher(
                r,
                &f,
                Usage {
                    document: plan.base.join(rel),
                    lieu: tr().diffusion.titre.into(),
                    genre,
                    version: s.version.clone(),
                    approuve: None,
                },
            )
            .is_ok()
        })
    }
    /// Un lot retiré emporte les liens qu'il avait posés : la bibliothèque les dirait rompus,
    /// et ils protégeraient la capture du nettoyage pour toujours.
    fn oublier_usages(&self, base: &Path, id: &str) -> bool {
        let (Some(r), Some((_, j))) = (&self.biblio, self.historique.iter().find(|(i, _)| i == id))
        else {
            return true;
        };
        let retires: Vec<_> = j.crees.keys().map(|f| base.join(f)).collect();
        let vise = |u: &ccraft_coeur::classement::Usage| {
            retires.contains(&u.document) && !u.document.exists()
        };
        match crate::catalogue::lire(r) {
            // Rien à écrire : ne pas créer de registre pour autant.
            Ok(reg) if !reg.fiches.values().any(|s| s.usages.iter().any(vise)) => true,
            Ok(_) => crate::catalogue::modifier(r, |reg| {
                for s in reg.fiches.values_mut() {
                    s.usages.retain(|u| !vise(u));
                }
                Ok(())
            })
            .is_ok(),
            Err(_) => false,
        }
    }
    fn retirer(&mut self, c: &Partage, id: &str, visa: &str) -> Bilan<()> {
        self.verifier(c)?;
        let base = disque::racine(self.dossier.as_deref().ok_or(Refus::Source)?)?;
        disque::annuler(&base, &self.prive, id, Some(visa))?;
        let ok = self.oublier_usages(&base, id);
        self.invalider();
        self.actualiser_journal()?;
        self.connaitre();
        self.message = if ok {
            tr().diffusion.retire
        } else {
            tr().diffusion.liens_gardes
        }
        .into();
        Ok(())
    }
    fn ouvrir(&mut self, a: Ouvrir) {
        let t = &tr().diffusion;
        let d = match a {
            Ouvrir::Dossier => Demande::dossier(t.choisir),
            Ouvrir::Document => {
                Demande::ouvrir(t.article, Cible::Markdown.nom(), &["md", "markdown"])
            }
            _ => Demande::ouvrir(
                if matches!(a, Ouvrir::Source) {
                    t.ouvrir
                } else {
                    t.corriger
                },
                "PNG",
                &["png", "json"],
            ),
        };
        self.dialogue = Some(Dialogue::nouveau(d.depuis(self.dossier.as_deref()), a))
    }
    fn invalider(&mut self) {
        self.plan = None;
        self.accord = false;
        self.analyse = None;
        self.rang = 0;
        self.attente = None;
        self.retrait = None;
        self.copie.clear();
        self.rendu = None;
        self.textures = [None, None];
        self.message.clear();
    }
    fn choisir(&mut self, choix: Ouvrir, p: PathBuf, c: &Partage) -> Bilan<()> {
        self.invalider();
        match choix {
            Ouvrir::Dossier | Ouvrir::Document => {
                let doc = matches!(choix, Ouvrir::Document);
                let base = disque::racine(if doc {
                    p.parent().ok_or(Refus::Source)?
                } else {
                    &p
                })?;
                self.document = doc.then_some(p);
                self.dossier = Some(base);
                self.actualiser_journal()?;
            }
            Ouvrir::Source | Ouvrir::Correction => {
                let im = Self::proteger(Image::ouvrir(&p)?, c)?;
                if matches!(choix, Ouvrir::Source) {
                    self.source = Some(im);
                    self.connaitre()
                } else {
                    self.correction = Some(im)
                }
                self.exemple = false;
            }
        }
        Ok(())
    }
    fn actualiser_journal(&mut self) -> Bilan<()> {
        self.historique.clear();
        if let Some(p) = &self.dossier {
            self.historique = disque::historique(p, &self.prive)?
        }
        Ok(())
    }
    fn favori(&mut self, retirer: Option<usize>) -> Bilan<()> {
        let mut fav = self.favoris.clone();
        if let Some(n) = retirer {
            fav.remove(n);
        } else {
            nom(&self.destination.nom)?;
            let p = self.dossier.clone().ok_or(Refus::Source)?;
            fav.retain(|(f, d)| f != &p || d.cible != self.destination.cible);
            fav.insert(0, (p, self.destination.clone()));
        }
        std::fs::create_dir_all(&self.prive).map_err(|_| Refus::Journal)?;
        let b = serde_json::to_vec(&fav).map_err(|_| Refus::Journal)?;
        crate::disque::ecrire(&self.prive.join("favoris.json"), &b).map_err(|_| Refus::Journal)?;
        self.favoris = fav;
        Ok(())
    }
    fn rechercher(&mut self, c: &Partage) -> Bilan<()> {
        self.invalider();
        let base = self.dossier.clone().ok_or(Refus::Source)?;
        let a = self.source.clone().ok_or(Refus::Source)?;
        let b = self.correction.clone().ok_or(Refus::Source)?;
        let (tx, rx) = mpsc::channel();
        self.attente = Some(rx);
        let langue = c.langue_du_texte();
        let prive = self.prive.clone();
        std::thread::spawn(move || {
            let r = (|| {
                a.verifier()?;
                b.verifier()?;
                let inv = disque::chercher(&base, &a.pixels, &b.pixels, &prive)?;
                let mots = [&a, &b].map(|s| {
                    crate::lecture::lire_les_mots(&s.pixels, langue.as_deref()).unwrap_or_default()
                });
                Ok(Analyse { inv, mots })
            })();
            let _ = tx.send(r);
        });
        Ok(())
    }
    fn rendu(&mut self) -> Bilan<()> {
        let v = self.destination.style;
        if self.rendu.as_ref().is_none_or(|(s, _)| *s != v) {
            let i = if self.onglet == Onglet::Actualiser {
                &self.correction
            } else {
                &self.source
            };
            self.rendu = Some((v, presenter(&i.as_ref().ok_or(Refus::Source)?.pixels, v)?));
            self.textures[1] = None;
        }
        Ok(())
    }
    fn preparer(&mut self) -> Bilan<()> {
        self.rendu()?;
        let source = self.source.as_ref().ok_or(Refus::Source)?;
        source.verifier()?;
        let image = &self.rendu.as_ref().ok_or(Refus::Source)?.1;
        let mut plan = if self.onglet == Onglet::Actualiser {
            let correction = self.correction.as_ref().ok_or(Refus::Source)?;
            correction.verifier()?;
            let inv = &self.analyse.as_ref().ok_or(Refus::Choix)?.inv;
            // Montrer l'usage à compléter : le lot peut en compter beaucoup.
            if let Some(n) = inv
                .usages
                .iter()
                .position(|u| u.choisi && u.alt.trim().is_empty())
            {
                self.rang = n;
                return Err(Refus::Texte);
            }
            disque::preparer(inv, image, &correction.pixels, &self.destination.nom)?
        } else {
            disque::depot(
                self.dossier.as_deref().ok_or(Refus::Source)?,
                self.document.as_deref(),
                image,
                &source.pixels,
                &self.destination,
                disque::Description {
                    alt: &self.description,
                    complement: self.complement,
                    en: courante() == Langue::Anglais,
                },
            )?
        };
        plan.lier(source, self.correction.as_ref());
        self.accord = false;
        self.message.clear();
        self.plan = Some(plan);
        Ok(())
    }
    fn verifier(&self, c: &Partage) -> Bilan<()> {
        if self.prive.as_os_str().is_empty()
            || c.profils().confidentiel()
            || self.generation != c.generation()
        {
            return Err(Refus::Protege);
        }
        Ok(())
    }
    fn appliquer(&mut self, c: &Partage) -> Bilan<()> {
        self.verifier(c)?;
        if !self.accord {
            return Err(Refus::Accord);
        }
        let plan = self.plan.as_ref().ok_or(Refus::Accord)?;
        self.source.as_ref().ok_or(Refus::Source)?.verifier()?;
        if self.onglet == Onglet::Actualiser {
            self.correction.as_ref().ok_or(Refus::Source)?.verifier()?
        }
        let image = &self.rendu.as_ref().ok_or(Refus::Source)?.1;
        crate::appli::partage::verifier_sortie(c, None, image).map_err(|_| Refus::Protege)?;
        self.verifier(c)?;
        disque::appliquer(plan, &self.prive, &plan.visa()?)?;
        let ok = self.enregistrer_usage(plan);
        let lien = plan.apercu.clone();
        self.invalider();
        self.copie = lien;
        self.message = if ok {
            tr().diffusion.succes
        } else {
            tr().diffusion.aucun_lien
        }
        .into();
        self.connaitre();
        self.actualiser_journal()
    }
}

#[cfg(test)]
mod tests;
