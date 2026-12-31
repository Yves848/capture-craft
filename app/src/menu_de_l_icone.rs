//! Le menu de l'icône (issue #61, ADR 0043) : ce qu'il montre, d'après l'état de
//! l'application, et ce que demande chacun de ses choix.
//!
//! Il lance la capture sous ses quatre formes — une zone, une fenêtre, l'écran entier, du
//! texte —, chaque préréglage, choisit le projet où elles se rangent (issue #68), rouvre la
//! dernière vignette fermée (issue #60), et copie l'une des cinq dernières captures. Il se
//! décrit ici,
//! sans le système : [`crate::plateforme::BarreDesMenus`] le pose sous macOS et sous Windows,
//! et le refait quand la description change.
//!
//! Chaque choix porte dans son identifiant tout ce qu'il demande — le rang d'un préréglage,
//! le chemin d'une capture — : un choix fait dans un menu remplacé entre-temps fait encore ce
//! qu'il montrait.
//!
//! La panne silencieuse gardée ici : **un raccourci montré qui ne marche pas**. Le menu ne
//! montre le raccourci d'une entrée que s'il est enregistré et que le système ne le garde
//! pas. Sinon, l'entrée reste, sans raccourci, et l'accueil dit pourquoi.

use std::path::PathBuf;

use ccraft_coeur::{Accord, Prereglage};

use crate::bibliotheque::{self, Recente};
use crate::chaine::Cible;
use crate::epingle;
use crate::langue::tr;
use crate::plateforme::ElementDeMenu;
use crate::raccourci::{self, Declencheur, Systeme};
use crate::selection::Mode;

/// Le début de l'identifiant de chaque choix du menu de l'icône. Un choix qui ne le porte
/// pas vient d'un autre menu : celui d'une épingle.
const PREFIXE: &str = "capture-craft-menu:";

/// Le nombre de captures récentes que montre le menu.
pub const RECENTES: usize = 5;

/// Ce que demande un choix du menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionDuMenu {
    /// Une capture ordinaire, de cette forme : ce qui la suit est ce que les réglages disent
    /// de chaque capture.
    Capturer(Cible),
    /// Le préréglage de ce rang dans la configuration.
    Prereglage(usize),
    /// Copier la capture rangée dont c'est l'image visible.
    Copier(PathBuf),
    /// Rouvrir la dernière vignette fermée (issue #60).
    RouvrirLaVignette,
    /// Ranger les nouvelles captures dans ce projet, ou sans projet (issue #68).
    Projet(Option<String>),
    /// Créer un projet : la fenêtre de la bibliothèque, le nom à taper.
    NouveauProjet,
    Bibliotheque,
    Editeur,
    /// Les réglages (issue #21).
    Reglages,
    Accueil,
    Quitter,
    /// Installer la version trouvée, ou relancer celle qui est installée (ADR 0026).
    MiseAJour,
    /// Les épingles (issue #36).
    EpinglerUnFichier,
    EpinglerLePressePapiers,
    MasquerLesEpingles,
    DeverrouillerLesEpingles,
    /// Arrêter l'enregistrement en cours, et le garder (issue #317).
    ArreterLEnregistrement,
}

/// Les choix sans paramètre, et leur nom dans l'identifiant.
const SIMPLES: [(&str, ActionDuMenu); 18] = [
    ("zone", ActionDuMenu::Capturer(Cible::Selection(Mode::Zone))),
    (
        "fenetre",
        ActionDuMenu::Capturer(Cible::Selection(Mode::Fenetre)),
    ),
    (
        "texte",
        ActionDuMenu::Capturer(Cible::Selection(Mode::Texte)),
    ),
    ("ecran", ActionDuMenu::Capturer(Cible::EcranEntier)),
    ("rouvrir-la-vignette", ActionDuMenu::RouvrirLaVignette),
    ("sans-projet", ActionDuMenu::Projet(None)),
    ("nouveau-projet", ActionDuMenu::NouveauProjet),
    ("bibliotheque", ActionDuMenu::Bibliotheque),
    ("editeur", ActionDuMenu::Editeur),
    ("reglages", ActionDuMenu::Reglages),
    ("accueil", ActionDuMenu::Accueil),
    ("quitter", ActionDuMenu::Quitter),
    ("mise-a-jour", ActionDuMenu::MiseAJour),
    ("epingler-un-fichier", ActionDuMenu::EpinglerUnFichier),
    (
        "epingler-le-presse-papiers",
        ActionDuMenu::EpinglerLePressePapiers,
    ),
    ("masquer-les-epingles", ActionDuMenu::MasquerLesEpingles),
    (
        "deverrouiller-les-epingles",
        ActionDuMenu::DeverrouillerLesEpingles,
    ),
    (
        "arreter-l-enregistrement",
        ActionDuMenu::ArreterLEnregistrement,
    ),
];

const PREREGLAGE: &str = "prereglage:";
const COPIER: &str = "copier:";
const PROJET: &str = "projet:";

impl ActionDuMenu {
    /// L'identifiant du choix qui la demande.
    pub fn identifiant(&self) -> String {
        let reste = match self {
            ActionDuMenu::Prereglage(rang) => format!("{PREREGLAGE}{rang}"),
            ActionDuMenu::Copier(visible) => format!("{COPIER}{}", visible.to_string_lossy()),
            ActionDuMenu::Projet(Some(projet)) => format!("{PROJET}{projet}"),
            simple => SIMPLES
                .iter()
                .find(|(_, action)| action == simple)
                .map(|(nom, _)| (*nom).to_owned())
                .expect("chaque choix sans paramètre a son nom"),
        };
        format!("{PREFIXE}{reste}")
    }

    /// L'action que demande le choix d'identifiant `identifiant` ; `None` s'il ne vient pas
    /// du menu de l'icône.
    pub fn depuis_l_identifiant(identifiant: &str) -> Option<ActionDuMenu> {
        let reste = identifiant.strip_prefix(PREFIXE)?;
        if let Some(rang) = reste.strip_prefix(PREREGLAGE) {
            return rang.parse().ok().map(ActionDuMenu::Prereglage);
        }
        if let Some(visible) = reste.strip_prefix(COPIER) {
            return (!visible.is_empty()).then(|| ActionDuMenu::Copier(PathBuf::from(visible)));
        }
        if let Some(projet) = reste.strip_prefix(PROJET) {
            return (!projet.is_empty()).then(|| ActionDuMenu::Projet(Some(projet.to_owned())));
        }
        SIMPLES
            .iter()
            .find(|(nom, _)| *nom == reste)
            .map(|(_, action)| action.clone())
    }
}

/// Le choix vient-il du menu de l'icône ?
#[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
pub fn est_du_menu(identifiant: &str) -> bool {
    identifiant.starts_with(PREFIXE)
}

/// Ce que le menu montre.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EtatDuMenu {
    /// Une région de l'écran s'enregistre : de quoi l'arrêter, en tête (issue #317).
    pub enregistrement: bool,
    /// « Installer la version… », « Relancer pour passer à… », en tête ; rien quand tout
    /// est à jour.
    pub mise_a_jour: Option<String>,
    /// Le raccourci principal marche.
    pub principal_pret: bool,
    /// Les préréglages, dans l'ordre de la configuration : leur nom, et leur raccourci s'il
    /// marche.
    pub prereglages: Vec<(String, Option<Accord>)>,
    /// Les dernières captures, de la plus récente à la plus ancienne.
    pub recentes: Vec<Recente>,
    pub epingles: epingle::Etat,
    /// Une vignette fermée peut se rouvrir (issue #60).
    pub vignette_a_rouvrir: bool,
    /// Les projets de la bibliothèque, et celui où se rangent les nouvelles captures
    /// (issue #68).
    pub projets: Vec<String>,
    pub projet: Option<String>,
}

/// Les préréglages tels que le menu les montre : leur nom, et leur raccourci seulement si
/// `marche` le dit — enregistré, et que le système ne garde pas.
pub fn prereglages_du_menu(
    prereglages: &[Prereglage],
    marche: impl Fn(Accord) -> bool,
) -> Vec<(String, Option<Accord>)> {
    prereglages
        .iter()
        .map(|p| (p.nom.clone(), p.raccourci.filter(|a| marche(*a))))
        .collect()
}

fn choix(action: ActionDuMenu, texte: impl Into<String>) -> ElementDeMenu {
    ElementDeMenu::Choix {
        id: action.identifiant(),
        texte: texte.into(),
        coche: None,
        actif: true,
        raccourci: None,
    }
}

fn avec_raccourci(element: ElementDeMenu, declencheur: Option<Declencheur>) -> ElementDeMenu {
    match element {
        ElementDeMenu::Choix {
            id,
            texte,
            coche,
            actif,
            ..
        } => ElementDeMenu::Choix {
            id,
            texte,
            coche,
            actif,
            raccourci: declencheur,
        },
        autre => autre,
    }
}

fn actif(element: ElementDeMenu, oui: bool) -> ElementDeMenu {
    match element {
        ElementDeMenu::Choix {
            id,
            texte,
            coche,
            raccourci,
            ..
        } => ElementDeMenu::Choix {
            id,
            texte,
            coche,
            actif: oui,
            raccourci,
        },
        autre => autre,
    }
}

/// Le menu, de haut en bas :
///
/// - de quoi arrêter l'enregistrement en cours ;
/// - la mise à jour, s'il y en a une ;
/// - les quatre captures, puis les préréglages, et le projet où elles se rangent ;
/// - la dernière vignette fermée, grisée s'il n'y en a pas ; les dernières captures, la
///   bibliothèque et l'éditeur ;
/// - les épingles ;
/// - les réglages et l'accueil ;
/// - *Quitter*.
pub fn elements(etat: &EtatDuMenu) -> Vec<ElementDeMenu> {
    let (m, c, e) = (&tr().menu, &tr().commun, &tr().epingle);
    let mut elements = Vec::new();
    if etat.enregistrement {
        elements.push(choix(
            ActionDuMenu::ArreterLEnregistrement,
            tr().enregistrement.arreter_l_enregistrement,
        ));
        elements.push(ElementDeMenu::Separateur);
    }
    if let Some(texte) = &etat.mise_a_jour {
        elements.push(choix(ActionDuMenu::MiseAJour, texte.clone()));
        elements.push(ElementDeMenu::Separateur);
    }
    elements.push(avec_raccourci(
        choix(
            ActionDuMenu::Capturer(Cible::Selection(Mode::Zone)),
            c.capturer_une_zone,
        ),
        etat.principal_pret.then_some(Declencheur::Principal),
    ));
    elements.push(choix(
        ActionDuMenu::Capturer(Cible::Selection(Mode::Fenetre)),
        m.capturer_une_fenetre,
    ));
    elements.push(choix(
        ActionDuMenu::Capturer(Cible::EcranEntier),
        m.capturer_l_ecran,
    ));
    elements.push(choix(
        ActionDuMenu::Capturer(Cible::Selection(Mode::Texte)),
        m.capturer_du_texte,
    ));
    if !etat.prereglages.is_empty() {
        elements.push(ElementDeMenu::Separateur);
        for (rang, (nom, raccourci)) in etat.prereglages.iter().enumerate() {
            elements.push(avec_raccourci(
                choix(ActionDuMenu::Prereglage(rang), nom.clone()),
                raccourci.map(Declencheur::Prereglage),
            ));
        }
    }
    elements.push(ElementDeMenu::Sous {
        texte: (m.projet_en_cours)(etat.projet.as_deref()),
        elements: projets(etat),
    });
    elements.push(ElementDeMenu::Separateur);
    elements.push(actif(
        choix(ActionDuMenu::RouvrirLaVignette, m.rouvrir_la_vignette),
        etat.vignette_a_rouvrir,
    ));
    let recentes = if etat.recentes.is_empty() {
        // Grisé : il ne demande rien, son identifiant ne se relit pas.
        vec![ElementDeMenu::Choix {
            id: format!("{PREFIXE}aucune"),
            texte: m.aucune_capture.into(),
            coche: None,
            actif: false,
            raccourci: None,
        }]
    } else {
        etat.recentes
            .iter()
            .take(RECENTES)
            .map(|r| choix(ActionDuMenu::Copier(r.visible.clone()), libelle_de(r)))
            .collect()
    };
    elements.push(ElementDeMenu::Sous {
        texte: m.copier_une_capture_recente.into(),
        elements: recentes,
    });
    elements.push(choix(ActionDuMenu::Bibliotheque, c.ouvrir_la_bibliotheque));
    elements.push(choix(ActionDuMenu::Editeur, c.ouvrir_l_editeur));
    elements.push(ElementDeMenu::Separateur);
    elements.push(choix(
        ActionDuMenu::EpinglerUnFichier,
        e.epingler_un_fichier,
    ));
    elements.push(choix(
        ActionDuMenu::EpinglerLePressePapiers,
        e.epingler_le_presse_papiers,
    ));
    let masquer = if etat.epingles.masquees {
        e.montrer_les_epingles
    } else {
        e.masquer_les_epingles
    };
    elements.push(actif(
        choix(ActionDuMenu::MasquerLesEpingles, masquer),
        etat.epingles.nombre > 0,
    ));
    elements.push(actif(
        choix(
            ActionDuMenu::DeverrouillerLesEpingles,
            e.deverrouiller_les_epingles,
        ),
        etat.epingles.verrouillees > 0,
    ));
    elements.push(ElementDeMenu::Separateur);
    elements.push(choix(
        ActionDuMenu::Reglages,
        format!("{}…", crate::reglages::nom()),
    ));
    elements.push(choix(ActionDuMenu::Accueil, "Capture-Craft…"));
    elements.push(ElementDeMenu::Separateur);
    elements.push(choix(ActionDuMenu::Quitter, m.quitter));
    elements
}

/// Le sous-menu du projet en cours : *Sans projet*, chaque projet, le projet en cours coché
/// — même si son dossier a disparu : la capture suivante le recrée —, puis *Nouveau projet…*.
fn projets(etat: &EtatDuMenu) -> Vec<ElementDeMenu> {
    let m = &tr().menu;
    let coche = |action: ActionDuMenu, texte: String, oui: bool| ElementDeMenu::Choix {
        id: action.identifiant(),
        texte,
        coche: Some(oui),
        actif: true,
        raccourci: None,
    };
    let mut noms = etat.projets.clone();
    if let Some(projet) = &etat.projet
        && !noms.contains(projet)
    {
        noms.push(projet.clone());
        noms.sort_by(|a, b| bibliotheque::ordre_des_projets(a, b));
    }
    let mut elements = vec![coche(
        ActionDuMenu::Projet(None),
        m.sans_projet.into(),
        etat.projet.is_none(),
    )];
    if !noms.is_empty() {
        elements.push(ElementDeMenu::Separateur);
    }
    for nom in noms {
        let oui = etat.projet.as_ref() == Some(&nom);
        elements.push(coche(ActionDuMenu::Projet(Some(nom.clone())), nom, oui));
    }
    elements.push(ElementDeMenu::Separateur);
    elements.push(choix(ActionDuMenu::NouveauProjet, m.nouveau_projet));
    elements
}

/// Une capture récente dans le menu : `19 nov. · 14:02 — Safari`, d'après son nom. Une
/// image renommée garde son nom.
pub fn libelle_de(recente: &Recente) -> String {
    let Some([_, mois, jour, heure, minute, _]) = bibliotheque::instant_du_nom(&recente.nom) else {
        return recente.nom.clone();
    };
    let quand = (tr().commun.date_courte)(jour, mois, heure, minute);
    match bibliotheque::application_du_nom(&recente.nom) {
        Some(application) => (tr().menu.capture_recente)(&quand, &application),
        None => quand,
    }
}

/// Le texte d'un choix tel que le système l'affiche : sous macOS, le raccourci est un
/// équivalent du menu, que le système montre lui-même ; ailleurs, il suit une tabulation,
/// qui l'aligne à droite.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
pub fn libelle(texte: &str, raccourci: Option<Declencheur>, systeme: Systeme) -> String {
    match (raccourci, systeme) {
        (Some(declencheur), Systeme::Windows | Systeme::Linux) => {
            format!("{texte}\t{}", raccourci::etiquette_du(declencheur, systeme))
        }
        _ => texte.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::{Modificateur, Touche};

    fn accord(avec: Modificateur, c: char) -> Accord {
        Accord::nouveau(avec, Touche::Lettre(c)).unwrap()
    }

    fn recente(nom: &str) -> Recente {
        Recente {
            nom: nom.into(),
            visible: PathBuf::from(format!("/Images/Capture-Craft/2026-11/{nom}.png")),
        }
    }

    /// Les choix du menu, sous-menus compris : leur texte, leur action, s'ils sont actifs,
    /// et leur raccourci.
    fn choix_de(
        elements: &[ElementDeMenu],
    ) -> Vec<(String, Option<ActionDuMenu>, bool, Option<Declencheur>)> {
        let mut tous = Vec::new();
        for element in elements {
            match element {
                ElementDeMenu::Choix {
                    id,
                    texte,
                    actif,
                    raccourci,
                    ..
                } => tous.push((
                    texte.clone(),
                    ActionDuMenu::depuis_l_identifiant(id),
                    *actif,
                    *raccourci,
                )),
                ElementDeMenu::Sous { elements, .. } => tous.extend(choix_de(elements)),
                ElementDeMenu::Separateur => {}
            }
        }
        tous
    }

    /// Un préréglage, une entrée : dans l'ordre de la configuration, sous son nom, et son
    /// raccourci seulement s'il marche. Un préréglage sans raccourci, ou dont le raccourci
    /// est refusé, a son entrée quand même : c'est le seul geste qui lui reste.
    #[test]
    fn une_entree_par_prereglage_et_son_raccourci_s_il_marche() {
        let copier = accord(Modificateur::Commande, 'C');
        let etat = EtatDuMenu {
            principal_pret: true,
            prereglages: vec![
                ("Zone puis copier".into(), Some(copier)),
                ("Fenêtre puis éditeur".into(), None),
                ("Refusé".into(), None),
            ],
            ..EtatDuMenu::default()
        };
        let choix = choix_de(&elements(&etat));
        let prereglages: Vec<_> = choix
            .iter()
            .filter(|(_, action, ..)| matches!(action, Some(ActionDuMenu::Prereglage(_))))
            .map(|(texte, action, actif, raccourci)| {
                (texte.as_str(), action.clone().unwrap(), *actif, *raccourci)
            })
            .collect();
        assert_eq!(
            prereglages,
            [
                (
                    "Zone puis copier",
                    ActionDuMenu::Prereglage(0),
                    true,
                    Some(Declencheur::Prereglage(copier))
                ),
                (
                    "Fenêtre puis éditeur",
                    ActionDuMenu::Prereglage(1),
                    true,
                    None
                ),
                ("Refusé", ActionDuMenu::Prereglage(2), true, None),
            ]
        );
        // Sans préréglage, aucune entrée, et pas de séparateur de trop.
        let sans = elements(&EtatDuMenu::default());
        assert!(
            !sans
                .windows(2)
                .any(|p| p[0] == ElementDeMenu::Separateur && p[1] == ElementDeMenu::Separateur),
            "{sans:#?}"
        );
    }

    /// Pendant un enregistrement, l'arrêter est le premier choix ; il n'y est pas autrement
    /// (issue #317).
    #[test]
    fn l_enregistrement_en_cours_s_arrete_depuis_l_icone() {
        let premier = |enregistrement| {
            let etat = EtatDuMenu {
                enregistrement,
                ..EtatDuMenu::default()
            };
            let choix = choix_de(&elements(&etat));
            let arrets = (choix.iter())
                .filter(|(_, a, ..)| *a == Some(ActionDuMenu::ArreterLEnregistrement))
                .count();
            (choix[0].1.clone(), choix[0].2, arrets)
        };
        let arreter = Some(ActionDuMenu::ArreterLEnregistrement);
        assert_eq!(premier(true), (arreter.clone(), true, 1));
        assert_ne!(premier(false).0, arreter);
        assert_eq!(premier(false).2, 0);
    }

    /// La panne gardée : un raccourci refusé, ou gardé par le système, ne se montre pas ; le
    /// préréglage garde son entrée, sous son nom.
    #[test]
    fn seul_un_raccourci_qui_marche_se_montre() {
        use ccraft_coeur::{Actions, ModeDeCapture};
        let prereglage = |nom: &str, raccourci| Prereglage {
            profil: None,
            nom: nom.into(),
            raccourci,
            mode: ModeDeCapture::Zone,
            actions: Actions::default(),
        };
        let pret = accord(Modificateur::Commande, 'C');
        let refuse = accord(Modificateur::Option, 'D');
        let montres = prereglages_du_menu(
            &[
                prereglage("Prêt", Some(pret)),
                prereglage("Refusé", Some(refuse)),
                prereglage("Sans", None),
            ],
            |a| a == pret,
        );
        assert_eq!(
            montres,
            [
                ("Prêt".to_owned(), Some(pret)),
                ("Refusé".to_owned(), None),
                ("Sans".to_owned(), None),
            ]
        );
    }

    /// La zone, la fenêtre, l'écran entier et le texte, en tête, dans cet ordre. Seule la
    /// zone a un raccourci — le principal —, et seulement s'il marche.
    #[test]
    fn les_quatre_captures_du_menu() {
        let quatre = |principal_pret| -> Vec<_> {
            let etat = EtatDuMenu {
                principal_pret,
                ..EtatDuMenu::default()
            };
            choix_de(&elements(&etat))
                .into_iter()
                .take(4)
                .map(|(_, action, _, raccourci)| (action.unwrap(), raccourci))
                .collect()
        };
        assert_eq!(
            quatre(true),
            [
                (
                    ActionDuMenu::Capturer(Cible::Selection(Mode::Zone)),
                    Some(Declencheur::Principal)
                ),
                (
                    ActionDuMenu::Capturer(Cible::Selection(Mode::Fenetre)),
                    None
                ),
                (ActionDuMenu::Capturer(Cible::EcranEntier), None),
                (ActionDuMenu::Capturer(Cible::Selection(Mode::Texte)), None),
            ]
        );
        // ⇧⌘4 gardé par macOS : le menu ne le promet pas.
        assert_eq!(quatre(false)[0].1, None);
    }

    /// Les cinq plus récentes, dans l'ordre, et un clic copie celle qu'il montre. Sans
    /// capture, une ligne grisée le dit, qui ne demande rien.
    #[test]
    fn les_cinq_dernieres_captures_se_copient() {
        let noms = [
            "2026-11-30 18.05.09 Safari",
            "2026-11-30 17.00.00",
            "2026-11-29 09.15.00 Code",
            "2026-11-28 08.00.00 Mail",
            "2026-11-27 07.00.00 Finder",
            "2026-11-26 06.00.00 Notes",
        ];
        let etat = EtatDuMenu {
            recentes: noms.iter().map(|n| recente(n)).collect(),
            ..EtatDuMenu::default()
        };
        let copies: Vec<_> = choix_de(&elements(&etat))
            .into_iter()
            .filter_map(|(texte, action, ..)| match action {
                Some(ActionDuMenu::Copier(visible)) => Some((texte, visible)),
                _ => None,
            })
            .collect();
        assert_eq!(copies.len(), RECENTES);
        for ((texte, visible), nom) in copies.iter().zip(noms) {
            assert_eq!(visible, &recente(nom).visible);
            assert_eq!(texte, &libelle_de(&recente(nom)));
        }
        let vide = choix_de(&elements(&EtatDuMenu::default()));
        assert!(
            vide.iter().any(
                |(texte, action, actif, _)| texte == tr().menu.aucune_capture
                    && action.is_none()
                    && !actif
            ),
            "{vide:#?}"
        );
    }

    /// *Rouvrir la dernière vignette fermée* (issue #60) est toujours là, juste avant les
    /// dernières captures, et grisé tant qu'aucune carte n'a été fermée : une entrée active
    /// qui ne ferait rien passerait pour cassée.
    #[test]
    fn rouvrir_la_derniere_vignette_n_est_actif_que_s_il_y_en_a_une() {
        let rouvrir = |vignette_a_rouvrir| {
            let etat = EtatDuMenu {
                vignette_a_rouvrir,
                ..EtatDuMenu::default()
            };
            let elements = elements(&etat);
            let rang = elements
                .iter()
                .position(|e| {
                    matches!(e, ElementDeMenu::Choix { id, .. }
                        if *id == ActionDuMenu::RouvrirLaVignette.identifiant())
                })
                .expect("l'entrée est là");
            assert!(
                matches!(&elements[rang + 1], ElementDeMenu::Sous { texte, .. }
                    if texte == tr().menu.copier_une_capture_recente),
                "{elements:#?}"
            );
            match &elements[rang] {
                ElementDeMenu::Choix { texte, actif, .. } => {
                    assert_eq!(texte, tr().menu.rouvrir_la_vignette);
                    *actif
                }
                _ => unreachable!(),
            }
        };
        assert!(!rouvrir(false));
        assert!(rouvrir(true));
    }

    /// Le libellé d'une capture : sa date et son heure, puis son application ; une image
    /// renommée garde son nom.
    #[test]
    fn une_capture_recente_se_lit_a_sa_date() {
        let quand = (tr().commun.date_courte)(30, 11, 18, 5);
        assert_eq!(
            libelle_de(&recente("2026-11-30 18.05.09 Safari")),
            (tr().menu.capture_recente)(&quand, "Safari")
        );
        assert_eq!(
            libelle_de(&recente("2026-11-30 17.00.00")),
            (tr().commun.date_courte)(30, 11, 17, 0)
        );
        assert_eq!(libelle_de(&recente("plan du salon")), "plan du salon");
    }

    /// Le sous-menu du projet (issue #68) : *Sans projet*, chaque projet, *Nouveau projet…* ;
    /// seul le projet en cours est coché — même quand son dossier a disparu, puisque la
    /// capture suivante y va et le recrée —, et le titre le nomme.
    #[test]
    fn le_sous_menu_du_projet_coche_celui_en_cours() {
        let sous_menu =
            |etat: &EtatDuMenu| -> (String, Vec<(String, Option<ActionDuMenu>, Option<bool>)>) {
                let elements = elements(etat);
                let (texte, sous) = elements
                    .iter()
                    .find_map(|e| match e {
                        ElementDeMenu::Sous { texte, elements }
                            if elements.iter().any(|e| {
                                matches!(e,
                            ElementDeMenu::Choix { id, .. }
                                if id == &ActionDuMenu::NouveauProjet.identifiant())
                            }) =>
                        {
                            Some((texte.clone(), elements.clone()))
                        }
                        _ => None,
                    })
                    .expect("le sous-menu du projet");
                let choix = sous
                    .iter()
                    .filter_map(|e| match e {
                        ElementDeMenu::Choix {
                            id, texte, coche, ..
                        } => Some((
                            texte.clone(),
                            ActionDuMenu::depuis_l_identifiant(id),
                            *coche,
                        )),
                        _ => None,
                    })
                    .collect();
                (texte, choix)
            };
        let m = &tr().menu;
        let sans = EtatDuMenu {
            projets: vec!["Client A".into(), "client b".into()],
            ..EtatDuMenu::default()
        };
        let (titre, choix) = sous_menu(&sans);
        assert_eq!(titre, (m.projet_en_cours)(None));
        assert_eq!(
            choix,
            [
                (
                    m.sans_projet.to_owned(),
                    Some(ActionDuMenu::Projet(None)),
                    Some(true)
                ),
                (
                    "Client A".to_owned(),
                    Some(ActionDuMenu::Projet(Some("Client A".into()))),
                    Some(false)
                ),
                (
                    "client b".to_owned(),
                    Some(ActionDuMenu::Projet(Some("client b".into()))),
                    Some(false)
                ),
                (
                    m.nouveau_projet.to_owned(),
                    Some(ActionDuMenu::NouveauProjet),
                    None
                ),
            ]
        );

        // Le projet en cours, son dossier disparu : il reste là, coché, à sa place.
        let disparu = EtatDuMenu {
            projet: Some("Bureau".into()),
            ..sans
        };
        let (titre, choix) = sous_menu(&disparu);
        assert_eq!(titre, (m.projet_en_cours)(Some("Bureau")));
        let coches: Vec<_> = choix
            .iter()
            .map(|(texte, _, coche)| (texte.as_str(), *coche))
            .collect();
        assert_eq!(
            coches,
            [
                (m.sans_projet, Some(false)),
                ("Bureau", Some(true)),
                ("Client A", Some(false)),
                ("client b", Some(false)),
                (m.nouveau_projet, None),
            ]
        );
    }

    /// Chaque choix se relit de son identifiant, chemins de Windows compris ; ceux d'un autre
    /// menu, d'une épingle, ne se prennent pas pour lui.
    #[test]
    fn chaque_identifiant_se_relit() {
        let mut toutes: Vec<ActionDuMenu> =
            SIMPLES.iter().map(|(_, action)| action.clone()).collect();
        toutes.extend([
            ActionDuMenu::Prereglage(0),
            ActionDuMenu::Prereglage(19),
            ActionDuMenu::Copier(PathBuf::from(
                r"C:\Users\yves\Pictures\Capture-Craft\2026-11\2026-11-30 18.05.09 Code.png",
            )),
            ActionDuMenu::Copier(PathBuf::from(
                "/Users/yves/Pictures/Capture-Craft/2026-11/2026-11-30 18.05.09 Safari.png",
            )),
            ActionDuMenu::Projet(Some("Client A".into())),
            // Un projet qui porte le nom d'un choix n'est pas ce choix.
            ActionDuMenu::Projet(Some("sans-projet".into())),
            ActionDuMenu::Projet(Some("zone".into())),
        ]);
        for action in &toutes {
            let identifiant = action.identifiant();
            assert!(est_du_menu(&identifiant), "{identifiant}");
            assert_eq!(
                ActionDuMenu::depuis_l_identifiant(&identifiant).as_ref(),
                Some(action),
                "{identifiant}"
            );
        }
        let mut identifiants: Vec<_> = toutes.iter().map(ActionDuMenu::identifiant).collect();
        identifiants.sort();
        identifiants.dedup();
        assert_eq!(
            identifiants.len(),
            toutes.len(),
            "deux choix, un identifiant"
        );
        for etranger in [
            "capture-craft-epingle:3:copier",
            "zone",
            "capture-craft-menu:",
            "capture-craft-menu:aucune",
            "capture-craft-menu:prereglage:x",
            "capture-craft-menu:copier:",
            "capture-craft-menu:projet:",
        ] {
            assert_eq!(
                ActionDuMenu::depuis_l_identifiant(etranger),
                None,
                "{etranger}"
            );
        }
        assert!(!est_du_menu("capture-craft-epingle:3:copier"));
    }

    /// Sous Windows, le raccourci suit une tabulation, tel qu'on le lit au clavier ; sous
    /// macOS, le système le montre lui-même : le texte reste seul.
    #[test]
    fn le_raccourci_d_une_entree_se_lit_sur_chaque_systeme() {
        let copier = Declencheur::Prereglage(accord(Modificateur::Option, 'C'));
        assert_eq!(
            libelle("Zone puis copier", Some(copier), Systeme::Windows),
            format!(
                "Zone puis copier\t{}",
                raccourci::etiquette_de(accord(Modificateur::Option, 'C'), Systeme::Windows)
            )
        );
        assert_eq!(
            libelle("Zone puis copier", Some(copier), Systeme::MacOs),
            "Zone puis copier"
        );
        assert_eq!(
            libelle(
                "Capturer une zone",
                Some(Declencheur::Principal),
                Systeme::Windows
            ),
            format!("Capturer une zone\t{}", tr().raccourci.impr_ecran)
        );
        assert_eq!(
            libelle("Capturer une fenêtre", None, Systeme::Windows),
            "Capturer une fenêtre"
        );
    }
}
