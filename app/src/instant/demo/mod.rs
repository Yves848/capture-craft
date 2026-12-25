//! Atelier temporaire. Une modification de réglage, de protection ou de
//! repère annule la sortie préparée. Une sortie n'est jamais réencodée au clic.
mod codec;
mod interface;
mod rendu;
#[cfg(test)]
mod tests;

use super::*;
use ccraft_coeur::instant::demo::{Geste, Plan, Vue, ajuster, suivre, zoom};
use codec::{Animation, Codage, Format};
use std::time::{Duration, Instant};

#[derive(Clone, PartialEq, Eq)]
struct Options {
    exemples: bool,
    format: Format,
    largeur: u32,
    couleurs: u16,
    boucles: u16,
    qp: u8,
    pas: u64,
    guide: bool,
    maintien: u64,
    incident: usize,
    grossissement: u32,
    curseur: bool,
    halo: bool,
    trajet: bool,
    reperes: Vec<Geste>,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            exemples: false,
            format: Format::Gif,
            largeur: 960,
            couleurs: 256,
            boucles: 0,
            qp: 21,
            pas: 0,
            guide: false,
            maintien: 2000,
            incident: 0,
            grossissement: 100,
            curseur: true,
            halo: true,
            trajet: false,
            reperes: vec![],
        }
    }
}
#[derive(Default, Clone)]
struct Controle {
    masques: Vec<Vec<RectPx>>,
    a_revoir: Vec<usize>,
    confirmes: Vec<usize>,
    cible: Option<[u32; 2]>,
}
impl Controle {
    fn pret(&self) -> bool {
        self.a_revoir.iter().all(|i| self.confirmes.contains(i))
    }
    fn examiner(f: &Film, r: &Regle, incident: usize, stop: &AtomicBool) -> Resultat<Self> {
        let mut c = Self::default();
        let base = &f.vues()[0].image;
        for (i, v) in f.vues().iter().enumerate() {
            let mut protections = r.masques.clone();
            for z in &r.masques {
                if stop.load(Ordering::Acquire) {
                    return Err(tr().demo.annuler.into());
                }
                let (copie, suspect) = suivre(base, &v.image, *z).map_err(erreur)?;
                if suspect && c.a_revoir.last() != Some(&i) {
                    c.a_revoir.push(i)
                }
                for rect in copie {
                    if !protections.contains(&rect) {
                        protections.push(rect)
                    }
                }
            }
            c.masques.push(protections)
        }
        if incident > 0 && incident < f.vues().len() {
            let mut regle = r.clone();
            regle.masques = c.masques[incident].clone();
            for m in &c.masques[incident - 1] {
                if !regle.masques.contains(m) {
                    regle.masques.push(*m)
                }
            }
            // Une cible automatisée ne doit jamais dépendre des pixels privés.
            if let Ok(e) = regle.ecart(&f.vues()[incident - 1].image, &f.vues()[incident].image)
                && let Some(b) = e.boite
            {
                c.cible = Some([b.x + b.largeur / 2, b.y + b.hauteur / 2]);
            }
        }
        Ok(c)
    }
}
struct Travail<T> {
    rx: mpsc::Receiver<Resultat<T>>,
    annule: Arc<AtomicBool>,
}
impl<T> Drop for Travail<T> {
    fn drop(&mut self) {
        self.annule.store(true, Ordering::Release)
    }
}
impl<T: Send + 'static> Travail<T> {
    fn lancer(
        ctx: &egui::Context,
        operation: impl FnOnce(&AtomicBool) -> Resultat<T> + Send + 'static,
    ) -> Resultat<Self> {
        let (tx, rx) = mpsc::channel();
        let annule = Arc::new(AtomicBool::new(false));
        let stop = annule.clone();
        let hote = ctx.viewport_id();
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(move || {
                let _ = tx.send(operation(&stop));
                ctx.request_repaint_of(hote)
            })
            .map_err(|e| e.to_string())?;
        Ok(Self { rx, annule })
    }
    fn prendre(&self) -> Option<Resultat<T>> {
        match self.rx.try_recv() {
            Ok(r) => Some(r),
            Err(mpsc::TryRecvError::Disconnected) => Some(Err(tr().demo.erreur.into())),
            _ => None,
        }
    }
}

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Panneau {
    #[default]
    Options,
    Masques,
    Export,
}
#[derive(Default)]
pub(super) struct Demo {
    sequence: Option<[Option<usize>; 3]>,
    evenements: Vec<usize>,
    options: Options,
    panneau: Panneau,
    controle: Option<Controle>,
    examen: Option<Travail<Controle>>,
    calcul: Option<Travail<Livraison>>,
    livraison: Option<Livraison>,
    valide: bool,
    lecture: Option<Instant>,
    temps: u64,
    selection: Option<usize>,
    poser: bool,
    debut: Option<Pos2>,
    texture: Option<(usize, egui::TextureHandle)>,
    panne: bool,
}
impl Demo {
    pub(super) fn en_pause(&mut self) {
        self.lecture = None;
        self.debut = None
    }
    fn modifier(&mut self) {
        self.en_pause();
        self.valide = false;
        self.calcul = None;
        self.livraison = None;
        self.texture = None;
    }
    fn analyser(&mut self) {
        self.modifier();
        self.panne = false;
        self.controle = None;
        self.examen = None;
    }
    pub(super) fn extension(&self) -> &'static str {
        self.options.format.extension()
    }
    fn autorise(&self) -> bool {
        self.valide && self.controle.as_ref().is_some_and(Controle::pret) && self.examen.is_none()
    }
    fn plan(&self, a: &Atelier) -> Resultat<Plan> {
        let o = &self.options;
        let mut gestes = a.gestes.clone();
        gestes.extend_from_slice(&o.reperes);
        let mut essentiels = a.evenements.clone();
        essentiels.extend(a.sequence.into_iter().flatten());
        Plan::creer(
            &a.film,
            o.incident,
            &essentiels,
            &gestes,
            o.pas,
            if o.guide { o.maintien } else { 0 },
            a.fin_demo,
        )
        .map_err(|_| tr().demo.hors.to_owned())
    }
    fn preparer(
        &mut self,
        ctx: &egui::Context,
        c: &Partage,
        a: &Atelier,
        plan: Plan,
    ) -> Resultat<()> {
        if !self.autorise() {
            return Err(tr().demo.changer.into());
        }
        let options = self.options.clone();
        let controle = self.controle.clone().ok_or(tr().demo.changer)?;
        let film = a.film.clone();
        let generation = a.generation;
        let config = c.clone();
        let sequence = a.triplet().filter(|v| v[1] == options.incident);
        self.en_pause();
        self.calcul = Some(Travail::lancer(ctx, move |stop| {
            let etude = rendu::Projet {
                film,
                controle,
                options,
                plan,
                sequence,
            };
            etude.produire(&config, generation, stop)
        })?);
        Ok(())
    }
    fn suivre(&mut self, ctx: &egui::Context, a: &Atelier) -> Resultat<()> {
        if self.sequence != Some(a.sequence) || self.evenements != a.evenements {
            self.analyser();
            self.sequence = Some(a.sequence);
            self.evenements.clone_from(&a.evenements);
            self.options.incident = a.sequence[1].unwrap_or(a.courant);
            self.selection = Some(self.options.incident);
        }
        if let Some(resultat) = self.examen.as_ref().and_then(Travail::prendre) {
            self.examen = None;
            self.panne = resultat.is_err();
            self.controle = Some(resultat?);
            self.texture = None;
        }
        if let Some(resultat) = self.calcul.as_ref().and_then(Travail::prendre) {
            self.calcul = None;
            self.livraison = Some(resultat?);
            self.temps = 0;
            self.selection = None;
            self.texture = None;
        }
        if self.examen.is_none() && self.controle.is_none() && !self.panne {
            let film = a.film.clone();
            let regle = a.regle.clone();
            let incident = self.options.incident;
            self.examen = Some(Travail::lancer(ctx, move |stop| {
                Controle::examiner(&film, &regle, incident, stop)
            })?);
        }
        Ok(())
    }
    pub(super) fn ecrire(
        &self,
        c: &Partage,
        generation: u64,
        choix: Sortie,
        f: &Path,
    ) -> Resultat<()> {
        let verifier = || {
            if !self.autorise() || c.generation() != generation || c.profils().confidentiel() {
                Err(tr().partage.verification_requise.to_owned())
            } else {
                Ok(())
            }
        };
        verifier()?;
        let l = self.livraison.as_ref().ok_or(tr().demo.erreur)?;
        if choix == Sortie::Animation {
            if !f
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case(self.extension()))
            {
                return Err(tr().instant.format.into());
            }
            return crate::studio::disque::ecrire(f, &l.animation.octets)
                .map_err(|_| tr().instant.destination.into());
        }
        if choix != Sortie::DossierDemo || l.documents.is_empty() {
            return Err(tr().demo.trio.into());
        }
        crate::recette::dossier_neuf(&f.join("demo-courte"), tr().instant.destination, |p| {
            for (nom, b) in &l.documents {
                crate::disque::ecrire(&p.join(nom), b)?;
            }
            crate::disque::ecrire(
                &p.join(format!("demo.{}", self.extension())),
                &l.animation.octets,
            )?;
            verifier().map_err(std::io::Error::other)
        })
    }
}
struct Livraison {
    animation: Animation,
    documents: Vec<(String, Vec<u8>)>,
}

/// Même suivi des masques avant une nouvelle lecture que dans la démo.
pub(super) fn protections(
    f: &Film,
    r: &Regle,
    stop: &AtomicBool,
) -> Resultat<Vec<(Vec<RectPx>, bool)>> {
    let c = Controle::examiner(f, r, 0, stop)?;
    Ok(c.masques
        .into_iter()
        .enumerate()
        .map(|(i, m)| (m, c.a_revoir.contains(&i)))
        .collect())
}
