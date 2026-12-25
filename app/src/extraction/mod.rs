//! Atelier de lecture. Une seule image de bibliothèque et un seul travail OCR
//! en vol. Le reste du lot conserve les mots protégés et leurs coordonnées.
#[path = "../../../commun/extraction.rs"]
pub(crate) mod disque;
mod image;
mod regles;
mod vue;
use crate::{
    apparence,
    appli::partage,
    configuration::Partage,
    dialogues::{self, Demande, Dialogue, Place},
    langue::tr,
};
use ccraft_coeur::{Document, OrigineChargee, RectPx, extraction::*, studio::Source};
use disque::Sortie;
use eframe::egui::{self, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
};
type Tuiles = Vec<(Rect, egui::TextureHandle)>;
#[derive(Clone)]
enum Entree {
    Fichier(PathBuf),
    Editeur {
        source: Arc<Source>,
        fichier: Option<PathBuf>,
        signature: Option<String>,
    },
}
fn identite(p: &Path) -> Option<String> {
    disque::charger(p).ok().map(|s| s.empreinte)
}
impl Entree {
    fn charger(&self) -> Result<Arc<Source>, String> {
        match self {
            Self::Fichier(p) => disque::charger(p)
                .map(Arc::new)
                .map_err(|e| crate::studio::incident(e).to_owned()),
            Self::Editeur {
                source,
                fichier,
                signature,
            } => {
                if fichier.as_deref().and_then(identite) != *signature {
                    return Err(tr().extraction.changements.into());
                }
                Ok(source.clone())
            }
        }
    }
}
#[derive(Clone, Default)]
struct Etat {
    grille: Grille,
    ecartee: bool,
    confirme: bool,
}
struct Fiche {
    vues: Vec<(Mode, Etat)>,
    entree: Entree,
    cle: String,
    page: Option<Page>,
    etat: Etat,
    erreur: Option<String>,
    doublon: Option<usize>,
}
impl Fiche {
    fn nouvelle(entree: Entree) -> Self {
        Self {
            vues: vec![],
            entree,
            cle: String::new(),
            page: None,
            etat: Etat::default(),
            erreur: None,
            doublon: None,
        }
    }
    fn probleme(&self) -> bool {
        !self.etat.ecartee
            && (self.erreur.is_some()
                || self.page.is_none()
                || self.etat.grille.sans_resultat()
                || self.etat.grille.alertes().next().is_some()
                || self.doublon.is_some() && !self.etat.confirme)
    }
}
#[derive(Clone, Copy)]
enum Fichier {
    Ajouter,
    Dossier,
    Ouvrir,
    Sauver,
    Exporter,
}
struct Extrait {
    source: usize,
    zone: RectPx,
    texte: String,
}
type Reponse = Result<(Arc<Source>, Option<Page>), String>;
enum Destination {
    Copier,
    Apercu,
    Fichier(PathBuf),
}
type Encodage = Result<Vec<u8>, Option<usize>>;
struct Livraison {
    destination: Destination,
    recu: mpsc::Receiver<Encodage>,
}
struct Lecture {
    index: usize,
    recu: mpsc::Receiver<Reponse>,
}
struct Apercu {
    index: usize,
    zone: RectPx,
    tuiles: Tuiles,
}
pub struct Atelier {
    fiches: Vec<Fiche>,
    actif: usize,
    file: VecDeque<usize>,
    lecture: Option<Lecture>,
    pause: bool,
    generation: Option<u64>,
    apercu: Option<Apercu>,
    mode: Mode,
    format: Sortie,
    modele: Modele,
    applique: Modele,
    champ: usize,
    libelles: String,
    somme: String,
    case: (usize, usize),
    valeur: String,
    langage: String,
    rectangle: bool,
    debut: Option<Pos2>,
    zone: Option<RectPx>,
    passage: Option<(usize, usize)>,
    extraits: Vec<Extrait>,
    dialogue: Option<Dialogue<Fichier>>,
    avis: String,
    historique: VecDeque<(usize, Etat)>,
    simulation: Option<String>,
    edition: bool,
    livraison: Option<Livraison>,
    /// Des corrections que rien n'a encore copiées ni exportées.
    corrige: bool,
    /// Le modèle tel qu'il s'est ouvert, ou enregistré.
    garde: Modele,
    /// Quitter perdrait un travail : la question est posée.
    quitter: bool,
}
impl Atelier {
    fn nouveau(entrees: Vec<Entree>) -> Self {
        Self {
            file: (0..entrees.len()).collect(),
            fiches: entrees.into_iter().map(Fiche::nouvelle).collect(),
            actif: 0,
            lecture: None,
            pause: false,
            generation: None,
            apercu: None,
            mode: Mode::Texte,
            format: Sortie::Texte,
            modele: Modele::default(),
            applique: Modele::default(),
            champ: 0,
            libelles: String::new(),
            somme: String::new(),
            case: (0, 0),
            valeur: String::new(),
            langage: String::new(),
            rectangle: false,
            debut: None,
            zone: None,
            passage: None,
            extraits: vec![],
            dialogue: None,
            avis: String::new(),
            historique: VecDeque::new(),
            simulation: None,
            edition: false,
            livraison: None,
            corrige: false,
            garde: Modele::default(),
            quitter: false,
        }
    }
    /// Quitter perdrait des corrections, ou un modèle.
    pub fn a_perdre(&self) -> bool {
        self.corrige || self.modele != self.garde
    }
    /// La question de quitter est à l'écran.
    pub fn en_question(&self) -> bool {
        self.quitter
    }
    pub fn demander_a_quitter(&mut self) {
        self.quitter = true;
    }
    pub fn editeur(
        edition: &crate::modele::Edition,
        o: &OrigineChargee,
        f: Option<&Path>,
    ) -> Result<Self, String> {
        let d = edition.document();
        let erreur = || tr().extraction.changements.to_owned();
        let (fichier, signature) = match f {
            None => (None, None),
            Some(p) if p.try_exists().map_err(|_| erreur())? => {
                let document = std::fs::read_to_string(p)
                    .ok()
                    .and_then(|s| Document::lire(&s).ok())
                    .ok_or_else(erreur)?;
                if !edition.conforme_a_l_enregistrement(&document) {
                    return Err(erreur());
                }
                (
                    Some(p.to_owned()),
                    Some(ccraft_coeur::guide::identite(&document)),
                )
            }
            Some(p) => {
                // Pour une image ouverte seule, le futur JSON n’existe pas encore.
                let png = p.parent().ok_or_else(erreur)?.join(&d.origine.fichier);
                (Some(png), Some(d.origine.sha256.clone()))
            }
        };
        let source =
            Arc::new(Source::document(d, o).map_err(|e| crate::studio::incident(e).to_owned())?);
        Ok(Self::nouveau(vec![Entree::Editeur {
            source,
            fichier,
            signature,
        }]))
    }
    pub fn bibliotheque(choix: &[PathBuf]) -> Result<Self, ()> {
        if !(1..=1000).contains(&choix.len()) {
            return Err(());
        }
        Ok(Self::nouveau(
            choix.iter().cloned().map(Entree::Fichier).collect(),
        ))
    }
    fn afficher_source(&mut self, ctx: &egui::Context, s: &Source) {
        self.apercu = Some(Apercu {
            index: self.actif,
            zone: s.zone(),
            tuiles: partage::charger(ctx, &s.image),
        });
    }
    fn recharger(&mut self) {
        if self.lecture.is_some() {
            return;
        }
        self.file = (0..self.fiches.len()).collect();
        self.pause = false;
        self.avis.clear();
        self.simulation = None;
    }
    fn suivre(&mut self, ctx: &egui::Context, c: &Partage) {
        if let Some(l) = &self.lecture {
            let retour = match l.recu.try_recv() {
                Ok(r) => r,
                Err(mpsc::TryRecvError::Disconnected) => Err(tr().lecture.interrompue.into()),
                Err(mpsc::TryRecvError::Empty) => return,
            };
            let i = l.index;
            self.lecture = None;
            let f = &mut self.fiches[i];
            if !matches!(retour, Ok((_, None))) {
                self.historique.retain(|(n, _)| *n != i);
                self.extraits.retain(|x| x.source != i);
                f.etat = Etat::default();
                f.page = None;
                f.vues.clear();
                f.cle.clear();
                if self.actif == i {
                    self.apercu = None;
                    self.passage = None;
                    self.zone = None;
                }
            }
            match retour {
                Ok((s, page)) => {
                    if let Some(page) = page {
                        f.cle = s.empreinte.clone();
                        f.erreur = None;
                        f.etat.grille = page.extraire(self.mode, &self.applique);
                        f.page = Some(page);
                    }
                    if self.actif == i && self.apercu.is_none() {
                        self.afficher_source(ctx, &s);
                        self.premiere_case();
                    }
                }
                Err(e) => {
                    f.erreur = Some(e);
                    if self.actif == i {
                        self.valeur.clear()
                    }
                }
            }
            self.doublons();
        }
        if self.lecture.is_none()
            && !self.pause
            && let Some(i) = self.file.pop_front()
        {
            let entree = self.fiches[i].entree.clone();
            let ancienne = self.fiches[i].cle.clone();
            let (envoi, recu) = mpsc::channel();
            let c = c.clone();
            let ctx = ctx.clone();
            let lancement =
                std::thread::Builder::new()
                    .name("extraction".into())
                    .spawn(move || {
                        let r = (|| {
                            let s = entree.charger()?;
                            if s.empreinte == ancienne {
                                return Ok((s, None));
                            }
                            partage::verifier_sortie(&c, None, &s.image)?;
                            let lignes = crate::lecture::lire_les_mots(
                                &s.image,
                                c.langue_du_texte().as_deref(),
                            )?;
                            let p = Page::lire(&s, lignes);
                            Ok((s, Some(p)))
                        })();
                        let _ = envoi.send(r);
                        ctx.request_repaint();
                    });
            if lancement.is_ok() {
                self.lecture = Some(Lecture { index: i, recu })
            } else {
                self.fiches[i].erreur = Some(tr().extraction.erreur.into());
                self.pause = true
            }
        }
        if self.apercu.is_none() && self.fiches[self.actif].page.is_some() {
            let f = &self.fiches[self.actif];
            match f.entree.charger() {
                Ok(s) if s.empreinte == f.cle => self.afficher_source(ctx, &s),
                _ => self.invalider(self.actif),
            }
        }
    }
    fn invalider(&mut self, i: usize) {
        let f = &mut self.fiches[i];
        f.page = None;
        f.etat = Etat::default();
        f.vues.clear();
        f.cle.clear();
        f.erreur = Some(tr().extraction.changements.into());
        self.historique.retain(|(n, _)| *n != i);
        self.extraits.retain(|x| x.source != i);
        if i == self.actif {
            self.apercu = None;
            self.valeur.clear();
            self.zone = None;
            self.passage = None;
        }
        self.simulation = None;
        self.avis = tr().extraction.changements.into();
    }
    fn doublons(&mut self) {
        let mut vus = std::collections::BTreeMap::new();
        let mut lignes = std::collections::BTreeMap::new();
        for (i, f) in self.fiches.iter_mut().enumerate() {
            f.doublon = None;
            if f.cle.is_empty() || f.etat.ecartee {
                continue;
            }
            let premier = *vus.entry(&f.cle).or_insert(i);
            let autre = if self.mode == Mode::Modele && !f.etat.grille.lignes.is_empty() {
                *lignes.entry(f.etat.grille.texte()).or_insert(i)
            } else {
                i
            };
            if premier.min(autre) < i {
                f.doublon = Some(premier.min(autre))
            }
        }
    }
    fn changer(&mut self, m: Mode) {
        let avant = self.mode;
        self.mode = m;
        self.edition = m == Mode::Modele;
        self.format = if matches!(m, Mode::Texte | Mode::Code) {
            Sortie::Texte
        } else {
            Sortie::Tsv
        };
        self.historique.clear();
        self.simulation = None;
        self.avis.clear();
        for f in &mut self.fiches {
            if let Some(p) = &f.page {
                if avant != m {
                    f.vues.push((avant, std::mem::take(&mut f.etat)));
                    if let Some(i) = f.vues.iter().position(|(mode, _)| *mode == m) {
                        f.etat = f.vues.swap_remove(i).1;
                        continue;
                    }
                }
                f.etat = Etat {
                    grille: p.extraire(m, &self.applique),
                    ..Default::default()
                };
            }
        }
        self.doublons();
        self.premiere_case();
    }
    fn choisir(&mut self, i: usize) {
        if i != self.actif {
            self.actif = i;
            self.apercu = None;
            self.passage = None;
            self.zone = None;
            self.debut = None;
        }
        self.avis.clear();
        self.premiere_case();
    }
    fn premiere_case(&mut self) {
        let g = &self.fiches[self.actif].etat.grille;
        if self.mode == Mode::Code {
            self.langage = langage(&g.texte()).into()
        }
        let pos = g.alertes().next().map_or((0, 0), |(y, x, _)| (y, x));
        self.selectionner(pos);
    }
    fn selectionner(&mut self, pos: (usize, usize)) {
        self.case = pos;
        self.valeur = self
            .cellule()
            .map(|c| self.valeur_affichee(c, pos.1))
            .unwrap_or_default();
    }
    // Ne jamais présenter comme saisie initiale un montant qui serait
    // ensuite refusé ou lu comme un nombre de milliers dans cette langue.
    fn valeur_affichee(&self, c: &Cellule, colonne: usize) -> String {
        if self.mode == Mode::Modele
            && self.applique.langue == "fr"
            && matches!(c.alerte, None | Some(Alerte::Calcul | Alerte::Incertain))
            && self
                .applique
                .champs
                .get(colonne)
                .is_some_and(|champ| matches!(champ.nature, Type::Nombre | Type::Devise))
        {
            c.valeur.replace('.', ",")
        } else {
            c.valeur.clone()
        }
    }
    fn cellule(&self) -> Option<&Cellule> {
        self.fiches[self.actif]
            .etat
            .grille
            .lignes
            .get(self.case.0)?
            .get(self.case.1)
    }
    fn suivante(&mut self) {
        let n = self.fiches.len();
        for k in 0..=n {
            let i = (self.actif + k) % n;
            let f = &self.fiches[i];
            if !f.probleme() {
                continue;
            }
            let cible = f
                .etat
                .grille
                .alertes()
                .find(|&(y, x, _)| k > 0 || (y, x) > self.case);
            if let Some((y, x, _)) = cible {
                self.choisir(i);
                self.selectionner((y, x));
                return;
            }
            if k > 0 {
                self.choisir(i);
                return;
            }
        }
    }
    fn changer_etat(&mut self, action: impl FnOnce(&mut Etat)) {
        let etat = &mut self.fiches[self.actif].etat;
        if self.historique.len() >= 64 {
            self.historique.pop_front();
        }
        self.historique.push_back((self.actif, etat.clone()));
        action(etat);
        self.corrige = true;
        self.quitter = false;
        self.doublons();
        self.avis.clear();
        self.simulation = None;
    }
    fn annuler(&mut self) {
        if let Some((i, etat)) = self.historique.pop_back() {
            self.fiches[i].etat = etat;
            // Une autre lecture peut garder les siennes.
            self.corrige &=
                !self.historique.is_empty() || self.fiches.iter().any(|f| !f.vues.is_empty());
            self.quitter = false;
            self.doublons();
            self.choisir(i);
            self.simulation = None;
        }
    }
    fn occupe(&self) -> bool {
        self.lecture.is_some() || !self.file.is_empty()
    }
    fn consolider(&self) -> Result<Grille, &'static str> {
        let t = &tr().extraction;
        if self.occupe() || self.fiches.iter().any(Fiche::probleme) {
            return Err(t.bloque);
        }
        if self.mode == Mode::Modele && self.modele != self.applique {
            return Err(t.modifie);
        }
        let mut g = Grille::default();
        for f in self.fiches.iter().filter(|f| !f.etat.ecartee) {
            if !g.ajouter(&f.etat.grille) {
                return Err(t.taille);
            }
        }
        if g.lignes.is_empty() {
            return Err(t.vide);
        }
        Ok(g)
    }
    fn verifier(&mut self, c: &Partage, indices: &[usize]) -> Result<(), String> {
        if c.profils().confidentiel() || self.generation != Some(c.generation()) {
            return Err(tr().extraction.confidentiel.into());
        }
        for &i in indices {
            let f = &self.fiches[i];
            if !f.entree.charger().is_ok_and(|s| s.empreinte == f.cle) {
                self.invalider(i);
                return Err(tr().extraction.changements.into());
            }
        }
        Ok(())
    }
    // La relecture des fichiers et la compression du classeur ne bloquent
    // pas la fenêtre. Aucune sortie n'a lieu dans le fil de travail.
    fn preparer(&mut self, ctx: &egui::Context, format: Sortie, destination: Destination) {
        let g = match self.consolider() {
            Ok(g) => g,
            Err(e) => {
                self.avis = e.into();
                return;
            }
        };
        let sources: Vec<_> = self
            .fiches
            .iter()
            .enumerate()
            .filter(|(_, f)| !f.etat.ecartee)
            .map(|(i, f)| (i, f.entree.clone(), f.cle.clone()))
            .collect();
        let langue = self.langage.clone();
        let mode = self.mode;
        let (envoi, recu) = mpsc::channel();
        let reveil = ctx.clone();
        let fil = std::thread::Builder::new()
            .name("extraction-sortie".into())
            .spawn(move || {
                let resultat = (|| {
                    let octets = disque::encoder(&g, format, mode, &langue).map_err(|_| None)?;
                    for (i, e, cle) in sources {
                        if !e.charger().is_ok_and(|s| s.empreinte == cle) {
                            return Err(Some(i));
                        }
                    }
                    Ok(octets)
                })();
                let _ = envoi.send(resultat);
                reveil.request_repaint();
            });
        if fil.is_ok() {
            self.livraison = Some(Livraison { destination, recu });
            ctx.request_repaint()
        } else {
            self.avis = tr().extraction.echec.into()
        }
    }
    fn terminer(&mut self, ui: &mut egui::Ui) -> bool {
        let Some(l) = self.livraison.take() else {
            return false;
        };
        let t = &tr().extraction;
        match l.recu.try_recv() {
            Err(mpsc::TryRecvError::Empty) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.strong(t.lecture);
                    if !ui.button(tr().commun.annuler).clicked() {
                        self.livraison = Some(l);
                    }
                });
                return true;
            }
            Err(_) | Ok(Err(None)) => self.avis = t.echec.into(),
            Ok(Err(Some(i))) => self.invalider(i),
            Ok(Ok(s)) => match l.destination {
                Destination::Apercu => {
                    let s = String::from_utf8_lossy(&s);
                    let mut v: String = s.chars().take(24000).collect();
                    if v.len() != s.len() {
                        v.push('…')
                    }
                    self.simulation = Some(v);
                }
                Destination::Copier => {
                    let copie =
                        crate::plateforme::copier_texte(ui.ctx(), &String::from_utf8_lossy(&s));
                    self.corrige &= copie.is_err();
                    self.avis = copie.map_or_else(|e| e, |_| t.copie.into())
                }
                Destination::Fichier(p) => {
                    let ecrit = crate::studio::disque::ecrire(&p, &s).is_ok();
                    self.corrige &= !ecrit;
                    self.avis = if ecrit { t.ecrit } else { t.echec }.into()
                }
            },
        }
        false
    }
    fn demander(&mut self, choix: Fichier) {
        if self.dialogue.is_some() {
            return;
        }
        let t = &tr().extraction;
        let d = match choix {
            Fichier::Ajouter => Demande::ouvrir(t.ajouter, t.fichier, &["json", "png"]),
            Fichier::Dossier => Demande::dossier(t.dossier),
            Fichier::Ouvrir => Demande::ouvrir(t.importer, "JSON", &["json"]),
            Fichier::Sauver | Fichier::Exporter => {
                let modele = matches!(choix, Fichier::Sauver);
                let format = if modele { Sortie::Json } else { self.format };
                let mut d = Demande::enregistrer(
                    if modele { t.sauver } else { t.exporter },
                    &format!(
                        "{}.{}",
                        if modele { "modele" } else { "extraction" },
                        format.extension()
                    ),
                    format.nom(),
                );
                d.filtre = Some((
                    format.nom().into(),
                    match format {
                        Sortie::Csv => &["csv"],
                        Sortie::Json => &["json"],
                        Sortie::Tsv => &["tsv"],
                        Sortie::Texte => &["txt"],
                        Sortie::Markdown => &["md"],
                        Sortie::Xlsx => &["xlsx"],
                    },
                ));
                d
            }
        };
        self.dialogue = Some(Dialogue::nouveau(d, choix))
    }
    fn fichiers(&mut self, choix: Fichier, p: &Path, ctx: &egui::Context) -> Result<(), String> {
        let t = &tr().extraction;
        match choix {
            Fichier::Ajouter | Fichier::Dossier => {
                let liste = if matches!(choix, Fichier::Dossier) {
                    disque::dossier(p).map_err(|e| crate::studio::incident(e).to_owned())?
                } else {
                    vec![p.to_owned()]
                };
                let debut = self.fiches.len();
                if debut + liste.len() > 1000 {
                    return Err(t.limite.into());
                }
                self.fiches.extend(
                    liste
                        .into_iter()
                        .map(|p| Fiche::nouvelle(Entree::Fichier(p))),
                );
                self.file.extend(debut..self.fiches.len());
                self.choisir(debut);
                self.simulation = None;
            }
            Fichier::Ouvrir => {
                self.modele = std::fs::read_to_string(p)
                    .ok()
                    .and_then(|s| Modele::lire(&s))
                    .ok_or(t.invalide)?;
                self.garde = self.modele.clone();
                self.champ_actif(0);
                self.edition = true;
                self.simulation = None;
            }
            Fichier::Exporter => {
                self.preparer(ctx, self.format, Destination::Fichier(p.to_owned()))
            }
            Fichier::Sauver => {
                if !self.modele.valide() {
                    return Err(t.invalide.into());
                }
                let contenu = serde_json::to_vec_pretty(&self.modele).map_err(|_| t.invalide)?;
                crate::studio::disque::ecrire(p, &contenu).map_err(|_| t.echec.to_owned())?;
                self.garde = self.modele.clone();
                self.avis = t.ecrit.into();
            }
        }
        Ok(())
    }
}

#[cfg(test)]
impl Atelier {
    pub fn changer_pour_l_essai(&mut self) {
        self.changer_etat(|e| e.ecartee = true);
    }
}
#[cfg(test)]
mod tests;
