//! Les dialogues de fichiers d'AppKit. En feuille sur leur fenêtre, ou seuls et non modaux :
//! jamais `runModal`, qui arrêterait la boucle d'événements.

use std::path::PathBuf;

use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSApplication, NSModalPanelWindowLevel, NSModalResponse, NSModalResponseOK, NSOpenPanel,
    NSSavePanel,
};
use objc2_foundation::{NSArray, NSString, NSURL};

use super::{Demande, Genre};

/// Montre le dialogue sur la fenêtre visible titrée `fenetre`, ou seul, et rend ce qu'on y a
/// choisi quand on y a répondu.
pub fn montrer(
    fenetre: Option<&str>,
    demande: &Demande,
    rendre: impl Fn(Option<PathBuf>) + 'static,
) {
    // Hors du fil principal, `rendre` tombe : le dialogue compte pour annulé.
    let Some(fil) = MainThreadMarker::new() else {
        return;
    };
    let panneau: Retained<NSSavePanel> = match demande.genre {
        Genre::Enregistrer => NSSavePanel::savePanel(fil),
        genre => {
            let panneau = NSOpenPanel::openPanel(fil);
            panneau.setCanChooseFiles(genre == Genre::Ouvrir);
            panneau.setCanChooseDirectories(genre == Genre::Dossier);
            panneau.setAllowsMultipleSelection(false);
            Retained::into_super(panneau)
        }
    };
    let titre = NSString::from_str(&demande.titre);
    panneau.setTitle(Some(&titre));
    // Une feuille n'a pas de barre de titre : ce qu'on demande se lit au-dessus des fichiers.
    panneau.setMessage(Some(&titre));
    panneau.setCanCreateDirectories(true);
    if let Some((_, extensions)) = &demande.filtre {
        let types: Vec<_> = extensions.iter().map(|e| NSString::from_str(e)).collect();
        #[allow(deprecated)]
        panneau.setAllowedFileTypes(Some(&NSArray::from_retained_slice(&types)));
    }
    if let Some(nom) = &demande.nom {
        panneau.setNameFieldStringValue(&NSString::from_str(nom));
    }
    if let Some(dossier) = &demande.dossier {
        let chemin = NSString::from_str(&dossier.to_string_lossy());
        panneau.setDirectoryURL(Some(&NSURL::fileURLWithPath(&chemin)));
    }
    let choisi = {
        let panneau = panneau.clone();
        move || Some(PathBuf::from(panneau.URL()?.path()?.to_string()))
    };
    let fin = RcBlock::new(move |reponse: NSModalResponse| {
        rendre(if reponse == NSModalResponseOK {
            choisi()
        } else {
            None
        });
    });
    // Visible : une fenêtre fermée puis rouverte laisse derrière elle une homonyme cachée.
    let hote = fenetre.and_then(|titre| {
        NSApplication::sharedApplication(fil)
            .windows()
            .iter()
            .find(|f| f.isVisible() && f.title().to_string() == titre)
    });
    match hote {
        Some(hote) => panneau.beginSheetModalForWindow_completionHandler(&hote, &fin),
        None => {
            // Au-dessus des cartes de la pile, qui restent au-dessus des autres fenêtres.
            panneau.setLevel(NSModalPanelWindowLevel);
            panneau.beginWithCompletionHandler(&fin);
        }
    }
}
