//! La lecture du texte, zone par zone. Une zone lue se reconnaît à ses pixels : fermer puis
//! rouvrir les pages garde tout, et une prise reprise ne relit que ce qui a changé.
use super::*;
use std::collections::HashMap;

/// Ce qui lit une image : le moteur du système, ou un faux dans les essais.
pub(super) type Moteur =
    Arc<dyn Fn(&ImageRvba, Option<&str>) -> Result<Vec<LigneLue>, String> + Send + Sync>;

/// Une zone déjà lue : l'empreinte de ses pixels, sa taille et la langue demandée.
type Cle = (String, [u32; 2], Option<String>);

enum Releve {
    Lu(usize, RectPx, Cle, Vec<LigneLue>),
    Erreur(String),
    Fin,
}

/// Le nombre de lignes montrées à la fois.
const LIGNES: usize = 80;

pub(in crate::defilement) struct Lecture {
    pub index: Index,
    pub lignes: Vec<LigneLue>,
    pub requete: String,
    recu: Option<mpsc::Receiver<Releve>>,
    pub(super) stop: Arc<AtomicBool>,
    pub fait: usize,
    pub total: usize,
    pub complete: bool,
    /// Les zones lues, dans leur propre repère.
    lues: HashMap<Cle, Vec<LigneLue>>,
    /// Celles de la lecture en cours : les autres s'oublient à sa fin.
    vues: Vec<Cle>,
    /// L'image que ces lignes décrivent : la version de l'assemblage, avec ses bandes ou sans.
    pub(super) de: Option<(u64, bool)>,
    pub moteur: Moteur,
}

impl Default for Lecture {
    fn default() -> Self {
        Self {
            index: Index::default(),
            lignes: vec![],
            requete: String::new(),
            recu: None,
            stop: Arc::new(AtomicBool::new(false)),
            fait: 0,
            total: 0,
            complete: false,
            lues: HashMap::new(),
            vues: vec![],
            de: None,
            moteur: Arc::new(crate::lecture::lire_les_mots),
        }
    }
}

impl Lecture {
    pub fn en_cours(&self) -> bool {
        self.recu.is_some()
    }

    /// La même lecture, prête pour une autre image : ses zones servent encore si leurs pixels
    /// y sont.
    pub(super) fn recommencer(&mut self, total: usize) {
        let avant = std::mem::take(self);
        *self = Self {
            requete: avant.requete,
            lues: avant.lues,
            de: avant.de,
            moteur: avant.moteur,
            total,
            ..Default::default()
        };
    }

    /// Ces lignes décrivent-elles une autre image que celle-ci ?
    pub(super) fn perimee(&self, version: (u64, bool)) -> bool {
        self.total > 0 && !self.en_cours() && self.de != Some(version)
    }

    /// Lit `source`. Une zone dont les pixels ont déjà été lus ne repasse pas par le moteur.
    pub(super) fn lancer(
        &mut self,
        ctx: &egui::Context,
        source: Arc<Source>,
        langue: Option<String>,
    ) -> Result<(), &'static str> {
        let [l, h] = source.dimensions();
        let zones = plages_ancrees(l, h, source.ancre());
        self.recommencer(zones.len());
        self.de = Some(source.version());
        if zones.is_empty() {
            return Err(tr().defilement.trop_de_zones);
        }
        let (tx, rx) = mpsc::sync_channel(2);
        self.recu = Some(rx);
        let (stop, moteur, lues) = (self.stop.clone(), self.moteur.clone(), self.lues.clone());
        let ctx = ctx.clone();
        let id = ctx.viewport_id();
        let _ = std::thread::Builder::new()
            .name("lecture-zones".into())
            .spawn(move || {
                let lire = |z: RectPx| -> Result<(Cle, Vec<LigneLue>), String> {
                    let image = source.region(z).map_err(|e| erreur(e).to_owned())?;
                    let empreinte = ccraft_coeur::empreinte_sha256(image.octets());
                    let cle = (empreinte, [z.largeur, z.hauteur], langue.clone());
                    let lignes = match lues.get(&cle) {
                        Some(lignes) => lignes.clone(),
                        None => moteur(&image, langue.as_deref())?,
                    };
                    Ok((cle, lignes))
                };
                for (i, z) in zones.into_iter().enumerate() {
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let releve = match lire(z) {
                        Ok((cle, lignes)) => Releve::Lu(i, z, cle, lignes),
                        Err(e) => {
                            let _ = tx.send(Releve::Erreur(e));
                            break;
                        }
                    };
                    if tx.send(releve).is_err() {
                        return;
                    }
                    ctx.request_repaint_of(id);
                }
                drop(source);
                let _ = tx.send(Releve::Fin);
                ctx.request_repaint_of(id);
            });
        Ok(())
    }

    /// Prend ce que le fil a lu. Rend l'erreur qui l'a arrêté.
    pub(super) fn relever(&mut self) -> Option<String> {
        let mut erreur = None;
        while let Some(rx) = &self.recu {
            match rx.try_recv() {
                Ok(Releve::Lu(i, z, cle, lignes)) => {
                    self.lues.insert(cle.clone(), lignes.clone());
                    self.vues.push(cle);
                    self.index.remplacer(z, lignes);
                    self.fait = i + 1;
                }
                Ok(Releve::Erreur(e)) => erreur = Some(e),
                Ok(Releve::Fin) | Err(mpsc::TryRecvError::Disconnected) => {
                    self.complete = self.fait == self.total;
                    self.recu = None;
                    self.lignes = self.index.lignes();
                    // Une lecture arrêtée garde aussi ce que la précédente savait.
                    if self.complete {
                        let vues = std::mem::take(&mut self.vues);
                        self.lues.retain(|cle, _| vues.contains(cle));
                    }
                }
                Err(mpsc::TryRecvError::Empty) => break,
            }
        }
        erreur
    }

    /// Affiche la lecture. Rend la ligne choisie, et si l'on demande de lire.
    pub(super) fn afficher(&mut self, ui: &mut egui::Ui) -> (Option<[f32; 4]>, bool) {
        let t = &tr().defilement;
        let mut choisie = None;
        if self.recu.is_some() {
            ui.label(format!("{} · {}/{}", t.partiel, self.fait, self.total));
            if ui.button(t.arreter).clicked() {
                self.stop.store(true, Ordering::Relaxed)
            }
            ui.ctx().request_repaint_after(Duration::from_millis(100));
            return (None, false);
        }
        if self.total > 0 {
            ui.label(if !self.complete {
                t.partiel
            } else if self.lignes.is_empty() {
                t.vide
            } else {
                t.complet
            });
        }
        if !self.lignes.is_empty() {
            ui.strong(t.suivi);
            ui.add(
                egui::TextEdit::singleline(&mut self.requete)
                    .id_salt("texte-cherche")
                    .hint_text(t.recherche)
                    .desired_width(f32::INFINITY),
            );
            let q = self.requete.trim().to_lowercase();
            let trouvees: Vec<_> = self
                .lignes
                .iter()
                .filter(|l| l.texte.to_lowercase().contains(&q))
                .collect();
            if trouvees.is_empty() {
                ui.label((t.introuvable)(self.requete.trim()));
            }
            for ligne in trouvees.iter().take(LIGNES) {
                if ui.button(&ligne.texte).clicked() {
                    choisie = Some(ligne.cadre);
                }
            }
            if trouvees.len() > LIGNES {
                ui.weak((t.autres_lignes)(trouvees.len() - LIGNES));
            }
        }
        (choisie, ui.button(t.lire).clicked())
    }
}
