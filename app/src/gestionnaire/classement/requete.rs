//! L'image de recherche prise sur le disque : son nom, ce qui la rapproche des captures, et de
//! quoi l'y comparer. Elle ne sert qu'à regarder : rien ici n'écrit dans la bibliothèque.
use super::{suivi::raison, *};

/// Au-delà, deux images n'ont plus que leur format en commun.
pub(super) const PROCHE: u32 = 120;
/// Les captures les plus proches qu'on vérifie, et celles que le panneau montre d'emblée.
pub(super) const VERIFIEES: usize = 80;
const MONTREES: usize = 12;

type Proches = Vec<(PathBuf, Proximite)>;
pub(super) struct Requete {
    chemin: PathBuf,
    signature: Option<Signature>,
    /// La lecture de la bibliothèque à laquelle elle a été confrontée.
    lecture: Option<u64>,
    analyse: Option<Receiver<Proches>>,
    proches: Proches,
}
/// Les octets et le rendu d'une image, protégés : une capture rangée passe par son document.
fn lire(p: &Path) -> Option<(Vec<u8>, ccraft_coeur::ImageRvba)> {
    if let Some((r, f)) = bibliotheque::localiser(p) {
        f.securiser(&r).ok()?;
        return f.rendu().ok();
    }
    let image = apercus::protegee(p).ok()?;
    Some((std::fs::read(p).ok()?, image))
}
impl Gestionnaire {
    /// Cherche les captures qui ressemblent à `f`, sans le copier ni le ranger.
    pub(super) fn chercher_par_fichier(&mut self, f: PathBuf) {
        let t = &tr().classement;
        if (f.components()).any(|c| c.as_os_str().eq_ignore_ascii_case(".originaux")) {
            self.signaler(t.protection);
            return;
        }
        let signature = apercus::signature_protegee(&f);
        let Ok(image) = apercus::protegee(&f) else {
            self.signaler(t.echec);
            return;
        };
        self.classement.image = Some((None, Aspect::nouveau(&image, &[])));
        self.classement.requete = Some(Requete {
            chemin: f,
            signature,
            lecture: None,
            analyse: None,
            proches: vec![],
        });
        self.classement.visuel = true;
        self.invalidation();
        self.relire();
    }
    pub(super) fn suivre_la_requete(&mut self) {
        let p = &mut self.classement;
        // Une autre recherche, ou « Réinitialiser », l'a remplacée.
        let Some((None, aspect)) = &p.image else {
            p.requete = None;
            return;
        };
        let Some(q) = &mut p.requete else { return };
        if apercus::signature_protegee(&q.chemin) != q.signature {
            (p.requete, p.image) = (None, None);
            self.signaler(tr().classement.requete_changee);
            self.invalidation();
            return;
        }
        if let Some(rx) = &q.analyse
            && let Ok(v) = rx.try_recv()
        {
            (q.proches, q.analyse) = (v, None);
        }
        let Some(inv) = &self.inventaire else { return };
        if self.lecture.is_some() || q.lecture == Some(self.lecture_montree) {
            return;
        }
        q.lecture = Some(self.lecture_montree);
        let mut candidates: Vec<_> = (inv.captures.iter())
            .filter_map(|f| {
                let b = f.releve.aspect.as_ref()?;
                let exact = aspect.pixels == b.pixels;
                let d = aspect.distance(b);
                (exact || d <= PROCHE).then(|| (d, f.visible.clone(), exact))
            })
            .collect();
        candidates.sort_by_key(|c| c.0);
        candidates.truncate(VERIFIEES);
        let (tx, rx) = mpsc::channel();
        q.analyse = Some(rx);
        let requete = q.chemin.clone();
        let (ctx, hote) = (self.ctx.clone(), self.hote);
        std::thread::spawn(move || {
            let mut proches = vec![];
            if let Some((pa, ia)) = lire(&requete) {
                for (_, v, exact) in candidates {
                    // Une égalité se vérifie sur les fichiers avant de s'affirmer.
                    let p = if exact {
                        let Some((pb, ib)) = lire(&v) else { continue };
                        comparer((&pa, &ia), (&pb, &ib))
                    } else {
                        Proximite::Similaire
                    };
                    proches.push((v, p));
                }
            }
            let _ = tx.send(proches);
            ctx.request_repaint_of(hote);
        });
    }
    /// Le nom de la requête, puis les captures proches et celle qu'on a choisie, chacune avec ce
    /// qui l'en rapproche.
    pub(super) fn requete(&mut self, ui: &mut egui::Ui) {
        let t = &tr().classement;
        let Some(q) = &self.classement.requete else {
            return;
        };
        ui.separator();
        ui.weak(t.requete);
        ui.strong(q.chemin.file_name().unwrap_or_default().to_string_lossy())
            .on_hover_text(q.chemin.to_string_lossy());
        ui.weak(t.requete_aide);
        if q.analyse.is_some() || self.lecture.is_some() {
            ui.spinner();
            return;
        }
        let montrees = |v: &PathBuf| self.classement.positions.contains_key(v);
        let mut lignes: Vec<_> = (q.proches.iter())
            .filter(|(v, _)| montrees(v))
            .map(|(v, p)| (v, raison(*p)))
            .collect();
        let choisie = self.fiche_choisie().map(|f| &f.visible);
        if let Some(v) = choisie {
            // Celle qu'on regarde d'abord : son rang dans la liste n'aide pas à la retrouver.
            let sienne = lignes.iter().position(|(a, _)| *a == v);
            let ligne = sienne.map_or((v, t.lointaine), |n| lignes.remove(n));
            lignes.insert(0, ligne);
        } else if lignes.is_empty() {
            ui.label(t.requete_aucune);
        }
        let mut avec = None;
        for (v, raison) in lignes.into_iter().take(MONTREES) {
            ui.separator();
            ui.strong(raison);
            ui.label(catalogue::cle(self.bibliotheque.racine(), v).unwrap_or_default());
            if ui.button(t.comparer).clicked() {
                avec = Some((q.chemin.clone(), v.clone()));
            }
        }
        ui.separator();
        if let Some((requete, v)) = avec {
            self.comparer_les_fichiers(&requete, &v);
        }
    }
}
