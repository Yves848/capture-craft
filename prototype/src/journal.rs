//! Les avertissements et les erreurs que les bibliothèques écrivent dans leur journal.
//!
//! La boîte à outils graphique ne rend pas d'erreur quand un écran demandé n'existe pas,
//! quand une fenêtre n'a pas pu être créée ou quand la carte graphique refuse quelque chose :
//! elle écrit une ligne de journal, et continue. Sans personne pour la lire, cette ligne est
//! perdue — or c'est souvent elle qui dit pourquoi un essai a échoué. On la montre donc dans
//! le terminal, et on la garde pour le rapport.

use std::sync::Mutex;

/// Au-delà, on ne retient plus : un avertissement répété à chaque image noierait le rapport.
const PLAFOND: usize = 40;

static LIGNES: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Retient une ligne, sauf si elle l'est déjà ou si le plafond est atteint. Dit si elle a
/// été retenue.
fn retenir(lignes: &mut Vec<String>, ligne: String, plafond: usize) -> bool {
    if lignes.len() >= plafond || lignes.contains(&ligne) {
        return false;
    }
    lignes.push(ligne);
    true
}

struct Journal;

impl log::Log for Journal {
    fn enabled(&self, metadonnees: &log::Metadata) -> bool {
        metadonnees.level() <= log::Level::Warn
    }

    fn log(&self, entree: &log::Record) {
        if !self.enabled(entree.metadata()) {
            return;
        }
        let niveau = if entree.level() == log::Level::Error { "erreur" } else { "avertissement" };
        let ligne = format!("{niveau} [{}] {}", entree.target(), entree.args());
        let Ok(mut lignes) = LIGNES.lock() else { return };
        if retenir(&mut lignes, ligne.clone(), PLAFOND) {
            eprintln!("{ligne}");
        }
    }

    fn flush(&self) {}
}

/// À appeler une fois, avant tout le reste.
pub fn installer() {
    if log::set_logger(&Journal).is_ok() {
        log::set_max_level(log::LevelFilter::Warn);
    }
}

/// Ce qui a été retenu jusqu'ici, dans l'ordre d'arrivée.
pub fn lignes() -> Vec<String> {
    LIGNES.lock().map(|l| l.clone()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_ligne_repetee_n_est_retenue_qu_une_fois() {
        let mut lignes = Vec::new();
        assert!(retenir(&mut lignes, "a".into(), 10));
        assert!(!retenir(&mut lignes, "a".into(), 10));
        assert!(retenir(&mut lignes, "b".into(), 10));
        assert_eq!(lignes, ["a", "b"]);
    }

    #[test]
    fn le_plafond_arrete_la_retenue() {
        let mut lignes = Vec::new();
        assert!(retenir(&mut lignes, "a".into(), 2));
        assert!(retenir(&mut lignes, "b".into(), 2));
        assert!(!retenir(&mut lignes, "c".into(), 2));
        assert_eq!(lignes, ["a", "b"]);
    }

    #[test]
    fn le_journal_ne_garde_que_les_avertissements_et_les_erreurs() {
        use log::Log;
        let niveau = |n| Journal.enabled(&log::Metadata::builder().level(n).build());
        assert!(niveau(log::Level::Error));
        assert!(niveau(log::Level::Warn));
        assert!(!niveau(log::Level::Info));
        assert!(!niveau(log::Level::Debug));
    }
}
