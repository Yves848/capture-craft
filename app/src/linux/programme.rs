//! Un programme du système qu'on attend, mais pas pour toujours — suivi #303.
//!
//! `grim` attend l'image que Hyprland lui promet. D'une fenêtre affichée hors de l'écran de son
//! espace, il n'en vient jamais, et le fil de l'interface attendait avec lui : l'application
//! était figée, sans un mot, jusqu'à ce qu'on l'arrête.

use std::io::{Error, ErrorKind, Read, Result};
use std::process::{Command, Output, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

/// Ce que rend `commande`, comme [`Command::output`], ou l'erreur [`ErrorKind::TimedOut`] au bout
/// de `delai` : le programme est alors arrêté.
pub fn attendre(commande: &mut Command, delai: Duration) -> Result<Output> {
    let limite = Instant::now() + delai;
    let mut fils = commande
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let (reponse, erreur) = (lire(fils.stdout.take()), lire(fils.stderr.take()));
    let reste = || limite.saturating_duration_since(Instant::now());
    let resultat = (|| {
        // Les deux se ferment quand il finit : c'est lui qu'on attend ici, sans tourner à vide.
        let stdout = reponse.recv_timeout(reste()).map_err(|_| trop_tard())??;
        let stderr = erreur.recv_timeout(reste()).map_err(|_| trop_tard())??;
        loop {
            if let Some(status) = fils.try_wait()? {
                return Ok(Output {
                    status,
                    stdout,
                    stderr,
                });
            }
            if reste().is_zero() {
                return Err(trop_tard());
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    })();
    if resultat.is_err() {
        // Déjà fini, il n'y a rien à arrêter ; sinon, l'attendre ne prend qu'un instant.
        let _ = fils.kill();
        let _ = fils.wait();
    }
    resultat
}

fn trop_tard() -> Error {
    ErrorKind::TimedOut.into()
}

/// Lit `flux` jusqu'au bout dans un fil à lui : le programme ne s'arrête pas sur un tube plein.
fn lire(flux: Option<impl Read + Send + 'static>) -> Receiver<Result<Vec<u8>>> {
    let (vers, depuis) = channel();
    std::thread::spawn(move || {
        let mut lu = Vec::new();
        let fini = flux.map_or(Ok(0), |mut f| f.read_to_end(&mut lu));
        let _ = vers.send(fini.map(|_| lu));
    });
    depuis
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sh(script: &str) -> Command {
        let mut c = Command::new("sh");
        c.args(["-c", script]);
        c
    }

    #[test]
    fn un_programme_qui_ne_repond_pas_est_arrete() {
        let debut = Instant::now();
        let e = attendre(&mut sh("exec sleep 5"), Duration::from_millis(200)).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::TimedOut);
        assert!(debut.elapsed() < Duration::from_secs(3));
    }

    /// Une image d'écran dépasse de loin ce qu'un tube retient : sans la lire à mesure, le
    /// programme et nous nous attendrions l'un l'autre jusqu'au délai.
    #[test]
    fn une_grande_reponse_arrive_entiere() {
        let sortie = attendre(
            &mut sh("head -c 3000000 /dev/zero; echo non >&2; exit 3"),
            Duration::from_secs(20),
        )
        .unwrap();
        assert_eq!(sortie.stdout.len(), 3_000_000);
        assert_eq!(sortie.stderr, b"non\n");
        assert_eq!(sortie.status.code(), Some(3));
    }

    #[test]
    fn un_programme_absent_se_dit() {
        let e = attendre(
            &mut Command::new("capture-craft-absent"),
            Duration::from_secs(1),
        )
        .unwrap_err();
        assert_eq!(e.kind(), ErrorKind::NotFound);
    }
}
