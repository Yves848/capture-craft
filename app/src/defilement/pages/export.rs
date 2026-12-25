//! L'écriture des pages dans un dossier neuf : provisoire tant qu'il n'est pas complet, puis
//! renommé d'un coup. Un arrêt ou une panne n'en laisse rien, et dit lequel des deux.
use super::*;
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::AtomicUsize,
};

const DOSSIER: &str = "capture-pages";

pub(in crate::defilement) struct Ecriture {
    pub(super) stop: Arc<AtomicBool>,
    recu: mpsc::Receiver<Result<(), String>>,
    faites: Arc<AtomicUsize>,
    total: usize,
}

impl Ecriture {
    pub(super) fn lancer(
        ctx: &egui::Context,
        parent: PathBuf,
        source: Arc<Source>,
        d: Decoupe,
        format: Format,
        (c, generation): (Partage, u64),
    ) -> Self {
        let (tx, recu) = mpsc::channel();
        let ecriture = Self {
            stop: Arc::new(AtomicBool::new(false)),
            recu,
            faites: Arc::new(AtomicUsize::new(0)),
            total: d.nombre(),
        };
        let (stop, faites) = (ecriture.stop.clone(), ecriture.faites.clone());
        let ctx = ctx.clone();
        let id = ctx.viewport_id();
        let _ = std::thread::Builder::new()
            .name("export-pages".into())
            .spawn(move || {
                let r = ecrire(&parent, &source, &d, format, &c, generation, &stop, &faites);
                drop(source);
                let _ = tx.send(r);
                ctx.request_repaint_of(id);
            });
        ecriture
    }

    /// Le résultat, une fois l'écriture finie.
    pub(super) fn finie(&self) -> Option<Result<(), String>> {
        match self.recu.try_recv() {
            Ok(r) => Some(r),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                Some(Err((tr().defilement.ecriture)("export-pages")))
            }
        }
    }

    /// L'avancement, et de quoi arrêter.
    pub(super) fn afficher(&self, ui: &mut egui::Ui) {
        let t = &tr().defilement;
        let faites = self.faites.load(Ordering::Relaxed);
        if ui.button(t.interrompre).clicked() {
            self.stop.store(true, Ordering::Relaxed)
        }
        ui.add(
            egui::ProgressBar::new(faites as f32 / self.total.max(1) as f32)
                .desired_width(ui.available_width().clamp(120., 260.))
                .text((t.avancement)(faites, self.total)),
        );
        ui.ctx().request_repaint_after(Duration::from_millis(100));
    }
}

/// Ce que dit une panne d'écriture : chacune a son remède.
fn panne(e: &io::Error) -> String {
    let t = &tr().defilement;
    match e.kind() {
        io::ErrorKind::AlreadyExists | io::ErrorKind::DirectoryNotEmpty => t.existe.into(),
        io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => t.protege.into(),
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => t.disque_plein.into(),
        _ => (t.ecriture)(&e.to_string()),
    }
}

#[allow(clippy::too_many_arguments)]
fn ecrire(
    parent: &Path,
    source: &Source,
    d: &Decoupe,
    format: Format,
    c: &Partage,
    generation: u64,
    stop: &AtomicBool,
    faites: &AtomicUsize,
) -> Result<(), String> {
    let t = &tr().defilement;
    let permis = || {
        if stop.load(Ordering::Relaxed) {
            return Err(t.interrompu.to_owned());
        }
        source.refus(c, generation, false).map_or(Ok(()), Err)
    };
    permis()?;
    let cible = parent.join(DOSSIER);
    if cible.exists() {
        return Err(t.existe.into());
    }
    let temp = parent.join(format!(
        ".{DOSSIER}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    fs::create_dir(&temp).map_err(|e| panne(&e))?;
    let publier = || -> Result<(), String> {
        let page = |i| {
            permis()?;
            let image = source
                .page(d, i)
                .map_err(|e| erreur_de_page(e).to_owned())?;
            let doc = match source {
                Source::Rendu { doc, .. } => Some(&**doc),
                _ => None,
            };
            partage::verifier_sortie(c, doc, &image).map_err(|e| {
                if e == tr().partage.verification_requise {
                    source.renvoyer(t.verifier)
                } else {
                    e
                }
            })?;
            Ok::<_, String>(image)
        };
        if format == Format::Pdf {
            let mut erreur_sortie = None;
            let flux = pdf(d.nombre(), |i| {
                let page = page(i).map_err(|e| {
                    erreur_sortie = Some(e);
                    Incident::Trou
                });
                faites.store(i + 1, Ordering::Relaxed);
                page
            })
            .map_err(|e| erreur_sortie.unwrap_or_else(|| erreur_de_page(e).into()))?;
            crate::disque::ecrire(&temp.join("capture.pdf"), &flux).map_err(|e| panne(&e))?;
        } else {
            for i in 0..d.nombre() {
                let image = page(i)?;
                let nom = if format == Format::Png {
                    "capture.png".into()
                } else {
                    format!("{:04}.png", i + 1)
                };
                let png = encoder_png(&image).map_err(|e| (t.ecriture)(&e.to_string()))?;
                crate::disque::ecrire(&temp.join(nom), &png).map_err(|e| panne(&e))?;
                faites.store(i + 1, Ordering::Relaxed);
            }
        }
        permis()?;
        if cible.exists() {
            return Err(t.existe.into());
        }
        crate::disque::renommer(&temp, &cible).map_err(|e| panne(&e))
    };
    publier().map_err(|raison| {
        let nettoye = fs::remove_dir_all(&temp);
        if nettoye.is_err() && temp.exists() {
            let nom = temp.file_name().unwrap_or_default().to_string_lossy();
            let reste = (t.reste)(&nom);
            // « Rien n'est resté » serait faux.
            if raison == t.interrompu {
                reste
            } else {
                format!("{raison} {reste}")
            }
        } else {
            raison
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Trois pannes, trois remèdes ; toute autre dit ce qu'en dit le système.
    #[test]
    fn chaque_panne_d_ecriture_a_son_message() {
        let t = &tr().defilement;
        let dite = |k: io::ErrorKind| panne(&k.into());
        assert_eq!(dite(io::ErrorKind::AlreadyExists), t.existe);
        assert_eq!(dite(io::ErrorKind::PermissionDenied), t.protege);
        assert_eq!(dite(io::ErrorKind::ReadOnlyFilesystem), t.protege);
        assert_eq!(dite(io::ErrorKind::StorageFull), t.disque_plein);
        assert_eq!(dite(io::ErrorKind::QuotaExceeded), t.disque_plein);
        let autre = io::Error::other("câble débranché");
        assert!(panne(&autre).contains("câble débranché"));
        let messages = [t.existe, t.protege, t.disque_plein];
        assert!((0..3).all(|i| messages[i] != messages[(i + 1) % 3]));
    }
}
