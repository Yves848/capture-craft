//! Les extraits ne modifient jamais la pile de l’éditeur. Pour un lot, seule
//! la prise affichée conserve ses pixels en mémoire entre deux opérations.
#[path = "../../../commun/synthese.rs"]
mod disque;
mod fichiers;
mod toile;
mod vue;
use crate::{
    apparence,
    appli::partage,
    configuration::Partage,
    dialogues::{self, Demande, Dialogue, Place},
    extraction::disque::resoudre_source,
    langue::tr,
};
use ccraft_coeur::{
    Document, ImageRvba, OrigineChargee, SortieDeLImage, encoder_png, extraction::Page, synthese::*,
};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use std::{
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
};
type Tuiles = Vec<(Rect, egui::TextureHandle)>;
type Resultat<T> = Result<T, String>;
fn erreur(e: Refus) -> String {
    let t = &tr().synthese;
    match e {
        Refus::Source => t.change,
        Refus::Format => t.invalide,
        Refus::Limite => t.limite,
        Refus::Vide => t.impossible,
        Refus::Loupe => t.loupes,
        Refus::Reperes => t.reperes,
        Refus::Revoir => t.revoir,
        Refus::Destination => t.destination,
    }
    .into()
}
fn nom_libre(e: &Etat) -> String {
    (1..)
        .map(|i| format!("{} {i}", tr().synthese.extrait))
        .find(|n| {
            !e.extraits
                .iter()
                .any(|x| x.nom.trim().to_lowercase() == n.to_lowercase())
        })
        .unwrap()
}
#[derive(Clone)]
struct Fiche {
    fichier: Option<PathBuf>,
    signature: Option<String>,
    editeur: Option<Arc<Prise>>,
    projet: Option<Projet>,
    modifie: bool,
    ambigu: bool,
}
impl Fiche {
    fn de(f: &Path) -> Self {
        Self {
            fichier: Some(f.to_owned()),
            signature: None,
            editeur: None,
            projet: None,
            modifie: false,
            ambigu: false,
        }
    }
    fn charger(&self) -> Result<Arc<Prise>, Refus> {
        let prise = self.fichier.as_deref().map(disque::charger).transpose()?;
        if let Some(s) = &self.signature
            && prise.as_ref().is_none_or(|p| p.source.empreinte != *s)
        {
            return Err(Refus::Source);
        }
        self.editeur
            .clone()
            .or_else(|| prise.map(Arc::new))
            .ok_or(Refus::Source)
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Fichier {
    Sauver,
    Ouvrir,
    Modele,
    Appliquer,
    Png,
    Studio,
    Guide,
    Lot,
    Nouvelle,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Onglet {
    Decoupe,
    Style,
    Suggestions,
}
#[derive(Clone, Copy)]
enum Geste {
    Tracer(u32),
    Bord(usize, bool),
}
struct Glissement {
    geste: Geste,
    avant: Etat,
}
struct Vue {
    tuiles: Option<(bool, Tuiles)>,
    rendu: Option<(Plan, Tuiles)>,
    glissement: Option<Glissement>,
    zoom: f32,
    apercu: bool,
    axe: Axe,
    accroche: bool,
    onglet: Onglet,
    analyse: Analyse,
    page: Option<Page>,
    lecture: Option<mpsc::Receiver<Resultat<Page>>>,
    nom: Option<(usize, String)>,
    contexte: usize,
    choix: Vec<bool>,
    nature: usize,
}
impl Vue {
    fn nouvelle(p: &Prise) -> Self {
        Self {
            tuiles: None,
            rendu: None,
            glissement: None,
            zoom: 0.,
            apercu: false,
            axe: Axe::Lignes,
            accroche: true,
            onglet: Onglet::Decoupe,
            analyse: Analyse::lire(&p.source, None),
            page: None,
            lecture: None,
            nom: None,
            contexte: 2,
            choix: vec![],
            nature: 0,
        }
    }
}
#[derive(Clone)]
struct Serie {
    fiches: Vec<Fiche>,
    actif: usize,
    prise: Arc<Prise>,
    projet: Projet,
}
struct Travail {
    reception: mpsc::Receiver<(Serie, Resultat<()>)>,
    modele: bool,
    generation: u64,
}
pub struct Atelier {
    serie: Serie,
    travail: Option<Travail>,
    vue: Vue,
    avis: String,
    dialogue: Option<Dialogue<Fichier>>,
    fermer: bool,
    studio: Option<crate::studio::Atelier>,
}
impl Atelier {
    pub fn editeur(
        edition: &crate::modele::Edition,
        o: &OrigineChargee,
        f: Option<&Path>,
    ) -> Resultat<Self> {
        let d = edition.document();
        let change = || erreur(Refus::Source);
        let mut fiche = Fiche {
            fichier: None,
            signature: None,
            editeur: None,
            projet: None,
            modifie: false,
            ambigu: false,
        };
        if let Some(f) = f {
            let (f, cle) = if f.try_exists().map_err(|_| change())? {
                let doc = Document::lire(&std::fs::read_to_string(f).map_err(|_| change())?)
                    .map_err(|_| change())?;
                if !edition.conforme_a_l_enregistrement(&doc) {
                    return Err(change());
                }
                (f.to_owned(), ccraft_coeur::guide::identite(&doc))
            } else {
                (
                    f.parent().ok_or_else(change)?.join(&d.origine.fichier),
                    d.origine.sha256.clone(),
                )
            };
            fiche.fichier = Some(f);
            fiche.signature = Some(cle);
        }
        let mut p = Prise::document(d, o).map_err(erreur)?;
        if d.annotations.is_empty()
            && d.rognage.is_none()
            && d.illustration.is_none()
            && fiche.signature.as_ref() == Some(&d.origine.sha256)
        {
            p.source.empreinte = d.origine.sha256.clone();
        }
        fiche.editeur = Some(Arc::new(p));
        Self::nouveau(vec![fiche])
    }
    pub fn bibliotheque(choix: &[PathBuf]) -> Resultat<Self> {
        if !(1..=256).contains(&choix.len()) {
            return Err(erreur(Refus::Limite));
        }
        Self::nouveau(choix.iter().map(|p| Fiche::de(p)).collect())
    }
    fn nouveau(mut fiches: Vec<Fiche>) -> Resultat<Self> {
        let prise = fiches[0].charger().map_err(erreur)?;
        if fiches[0].editeur.is_none() {
            fiches[0].signature = Some(prise.source.empreinte.clone())
        }
        let projet = Projet::nouveau(&prise, format!("{} 1", tr().synthese.extrait));
        let vue = Vue::nouvelle(&prise);
        Ok(Self {
            serie: Serie {
                fiches,
                actif: 0,
                prise,
                projet,
            },
            travail: None,
            vue,
            avis: String::new(),
            dialogue: None,
            fermer: false,
            studio: None,
        })
    }
    fn toucher(&mut self) {
        self.serie.fiches[self.serie.actif].modifie = true;
        // La question portait sur ce qu'il y avait avant : elle se repose.
        self.fermer = false;
    }
    fn modifiee(&self) -> bool {
        self.serie.fiches.iter().any(|f| f.modifie)
    }
    /// Quitter perdrait des extraits, ou la composition du Studio ouvert d'ici.
    pub fn a_perdre(&self) -> bool {
        self.modifiee() || self.studio.as_ref().is_some_and(|s| s.modifie())
    }
    /// La question de quitter est à l'écran.
    pub fn en_question(&self) -> bool {
        self.studio.as_ref().map_or(self.fermer, |s| s.retenu())
    }
    /// Le Studio couvre les extraits : il répond d'abord, les extraits ensuite.
    pub fn demander_a_quitter(&mut self) {
        self.fermer = self.modifiee();
        match &mut self.studio {
            Some(s) if s.modifie() => {
                s.retenir();
            }
            _ => self.studio = None,
        }
    }
    fn changer(&mut self, indice: usize) -> Resultat<()> {
        let p = self.serie.fiches[indice].charger().map_err(erreur)?;
        if self.serie.fiches[indice].editeur.is_none() {
            self.serie.fiches[indice].signature = Some(p.source.empreinte.clone())
        }
        let suivant = self.serie.fiches[indice]
            .projet
            .take()
            .unwrap_or_else(|| Projet::nouveau(&p, format!("{} 1", tr().synthese.extrait)));
        self.serie.fiches[self.serie.actif].projet =
            Some(std::mem::replace(&mut self.serie.projet, suivant));
        self.serie.actif = indice;
        self.vue = Vue::nouvelle(&p);
        self.serie.prise = p;
        self.avis.clear();
        Ok(())
    }
    fn modifier(&mut self, avant: Etat) {
        if avant == self.serie.projet.etat {
            return;
        }
        if let Err(e) = self
            .serie
            .projet
            .etat
            .extrait()
            .plan
            .coupes(self.serie.prise.source.zone())
        {
            self.serie.projet.etat = avant;
            self.avis = erreur(e);
            return;
        }
        self.serie.projet.memoriser(avant);
        self.toucher();
        self.avis.clear();
    }
    fn lecture(&mut self, ctx: &egui::Context, c: &Partage) {
        let s = self.serie.prise.clone();
        let lang = c.langue_du_texte();
        let (tx, rx) = mpsc::channel();
        self.vue.lecture = Some(rx);
        // Le fil de lecture ne connaît pas la fenêtre qui porte l’atelier.
        let hote = ctx.viewport_id();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let r = crate::lecture::lire_les_mots(&s.source.image, lang.as_deref())
                .map(|m| Page::lire(&s.source, m));
            let _ = tx.send(r);
            ctx.request_repaint_of(hote);
        });
    }
}
#[cfg(test)]
impl Atelier {
    pub fn changer_pour_l_essai(&mut self) {
        self.toucher();
    }
    pub fn composer_pour_l_essai(&mut self, s: crate::studio::Atelier) {
        self.studio = Some(s);
    }
}
#[cfg(test)]
mod tests;
