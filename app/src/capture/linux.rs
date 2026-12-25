//! La capture sous Linux, dans une session menée par Hyprland — issue #82, ADR 0057.
//!
//! Hyprland dit les écrans, les fenêtres et le pointeur ; `grim` rend l'image de chaque écran,
//! dans ses pixels. Hors de Hyprland, rien ne se capture, et l'autorisation le dit : la capture
//! factice, à sa place, rangerait une mire dans la bibliothèque comme si c'était l'écran.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use ccraft_coeur::ImageRvba;

use super::nos_fenetres::se_choisit;
use super::{Autorisation, Capteur, Ecran, Fenetre, Placement, Prise};
use crate::langue::tr;
use crate::linux::hyprland::{self, Moniteur};
use crate::linux::programme;

pub struct Hyprland;

impl Capteur for Hyprland {
    fn nom(&self) -> &'static str {
        "Hyprland"
    }

    fn autorisation(&self) -> Autorisation {
        let accordee = hyprland::present();
        Autorisation {
            accordee,
            detail: if accordee {
                tr().capture.linux_autorise
            } else {
                tr().capture.linux_sans_hyprland
            }
            .to_owned(),
        }
    }

    /// `grim` rend ce qui est à l'écran, ou dit son échec.
    fn refuse_parfois_sans_le_dire(&self) -> bool {
        false
    }

    fn fenetres(&self) -> Vec<Fenetre> {
        let (Ok(clients), Ok(moniteurs)) = (hyprland::clients(), hyprland::moniteurs()) else {
            return Vec::new();
        };
        let nous = i64::from(std::process::id());
        let dossiers = dossiers_des_applications();
        hyprland::a_l_ecran(&clients, &moniteurs)
            .into_iter()
            .filter(|c| se_choisit(c.pid == nous, Some(&c.titre)))
            .map(|c| Fenetre {
                application: nom_de_l_application(&c.classe, &dossiers),
                titre: Some(c.titre.clone()).filter(|t| !t.is_empty()),
                cadre: c.cadre,
            })
            .collect()
    }

    fn pointeur(&self) -> Option<[f64; 2]> {
        hyprland::pointeur().ok()
    }

    fn capturer_tout(&self) -> Result<Vec<Prise>, String> {
        let moniteurs = hyprland::moniteurs()?;
        if moniteurs.is_empty() {
            return Err(tr().capture.aucun_ecran.into());
        }
        let _cache = hyprland::SansPointeur::si_besoin(&moniteurs);
        // Tous à la fois : les écrans se figent au même instant, ou presque.
        Ok(std::thread::scope(|fils| {
            let fils: Vec<_> = moniteurs
                .iter()
                .map(|m| fils.spawn(|| capturer(&m.nom)))
                .collect();
            moniteurs
                .iter()
                .zip(fils)
                .enumerate()
                .map(|(rang, (moniteur, fil))| Prise {
                    ecran: ecran(rang, moniteur),
                    image: fil
                        .join()
                        .unwrap_or_else(|_| Err(tr().capture.fil_en_panique.into())),
                    avertissements: Vec::new(),
                })
                .collect()
        }))
    }

    fn cadres_des_ecrans(&self) -> Option<Vec<[f64; 4]>> {
        Some(
            hyprland::moniteurs()
                .ok()?
                .iter()
                .map(|m| m.cadre)
                .collect(),
        )
    }
}

fn ecran(rang: usize, moniteur: &Moniteur) -> Ecran {
    let [x, y, l, h] = moniteur.cadre.map(|v| v as f32);
    Ecran {
        rang,
        nom: moniteur.nom.clone(),
        cadre: Some(moniteur.cadre),
        zone_utile: Some(moniteur.zone_utile),
        // Hyprland place ses fenêtres en points, quelle que soit l'échelle de l'écran.
        unite_par_point: 1.0,
        // La taille seule sert : c'est une règle de Hyprland qui met la fenêtre sur son écran.
        placement: Placement::Geometrie {
            origine: [x, y],
            taille: [l, h],
        },
    }
}

/// Ce qu'on laisse à `grim` pour rendre une image. Il attend la prochaine que Hyprland dessine :
/// il n'en vient pas d'un écran éteint, ni d'une fenêtre affichée hors de l'écran de son espace.
const DELAI_DE_GRIM: Duration = Duration::from_secs(5);
/// Une fenêtre se prend depuis le fil de l'interface, qui ne répond plus en attendant.
const DELAI_D_UNE_FENETRE: Duration = Duration::from_secs(3);

/// L'image d'un écran, par `grim` : en PPM, sans la compression du PNG, qu'il faudrait défaire.
fn capturer(ecran: &str) -> Result<ImageRvba, String> {
    let mut grim = Command::new("grim");
    grim.args(["-t", "ppm", "-o", ecran, "-"]);
    let sortie = programme::attendre(&mut grim, DELAI_DE_GRIM).map_err(|e| match e.kind() {
        ErrorKind::NotFound => tr().capture.grim_introuvable.to_owned(),
        ErrorKind::TimedOut => {
            (tr().capture.grim_en_echec)(&(tr().capture.aucune_image_en)(DELAI_DE_GRIM.as_secs()))
        }
        _ => (tr().capture.grim_en_echec)(&e.to_string()),
    })?;
    if !sortie.status.success() {
        let erreur = String::from_utf8_lossy(&sortie.stderr);
        return Err((tr().capture.grim_en_echec)(erreur.trim()));
    }
    lire_le_ppm(&sortie.stdout).ok_or_else(|| tr().capture.image_de_grim_illisible.into())
}

/// Une image PPM binaire : `P6`, la largeur, la hauteur, 255, un blanc, puis les pixels RVB.
fn lire_le_ppm(octets: &[u8]) -> Option<ImageRvba> {
    let mut reste = octets.strip_prefix(b"P6")?;
    let mut nombre = || {
        let debut = reste.iter().position(|o| !o.is_ascii_whitespace())?;
        reste = &reste[debut..];
        let fin = reste.iter().position(|o| !o.is_ascii_digit())?;
        let lu = std::str::from_utf8(&reste[..fin])
            .ok()?
            .parse::<u32>()
            .ok()?;
        reste = &reste[fin..];
        Some(lu)
    };
    let (largeur, hauteur, plein) = (nombre()?, nombre()?, nombre()?);
    // Un seul blanc avant les pixels : le premier d'entre eux peut en valoir un autre.
    let pixels = reste.get(1..)?;
    let voulus = (largeur as usize)
        .checked_mul(hauteur as usize)?
        .checked_mul(3)?;
    if plein != 255 || pixels.len() != voulus {
        return None;
    }
    let mut rvba = Vec::with_capacity(voulus / 3 * 4);
    for p in pixels.chunks_exact(3) {
        rvba.extend_from_slice(&[p[0], p[1], p[2], 255]);
    }
    ImageRvba::new(largeur, hauteur, rvba).ok()
}

// --- Le nom des applications ------------------------------------------------------------------------

/// Où les applications se décrivent, les dossiers de l'utilisateur d'abord.
fn dossiers_des_applications() -> Vec<PathBuf> {
    let systeme = std::env::var("XDG_DATA_DIRS").unwrap_or_default();
    let systeme = if systeme.is_empty() {
        "/usr/local/share:/usr/share".to_owned()
    } else {
        systeme
    };
    dirs::data_dir()
        .into_iter()
        .chain(std::env::split_paths(&systeme))
        .map(|d| d.join("applications"))
        .collect()
}

/// Le nom d'une application, d'après la classe de sa fenêtre : celui de son fichier
/// `.desktop`, qui porte d'ordinaire le nom de la classe ; sinon la classe, sans le domaine
/// renversé qui la précède (`org.gnome.Nautilus`).
fn nom_de_l_application(classe: &str, dossiers: &[PathBuf]) -> Option<String> {
    if classe.is_empty() {
        return None;
    }
    // Une classe est un nom, jamais un chemin : elle vient de l'application d'en face.
    if !classe.contains('/') {
        for dossier in dossiers {
            for nom in [classe.to_owned(), classe.to_lowercase()] {
                if let Some(nom) = nom_du_desktop(&dossier.join(format!("{nom}.desktop"))) {
                    return Some(nom);
                }
            }
        }
    }
    let court = classe.rsplit('.').next().filter(|c| !c.is_empty());
    Some(court.unwrap_or(classe).to_owned())
}

/// Le `Name` de la section principale, sans traduction : la provenance se relit dans une autre
/// langue, et sur un autre poste.
fn nom_du_desktop(fichier: &Path) -> Option<String> {
    std::fs::read_to_string(fichier)
        .ok()?
        .lines()
        .skip_while(|l| l.trim() != "[Desktop Entry]")
        .skip(1)
        .take_while(|l| !l.starts_with('['))
        .find_map(|l| l.strip_prefix("Name="))
        .map(|n| n.trim().to_owned())
        .filter(|n| !n.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_ppm_se_lit() {
        // Le premier pixel vaut un saut de ligne : il n'est pas un blanc de l'en-tête.
        let image = lire_le_ppm(b"P6\n2 1\n255\n\x0a\x14\x1e\x28\x32\x3c").unwrap();
        assert_eq!((image.largeur(), image.hauteur()), (2, 1));
        assert_eq!(image.octets(), [10, 20, 30, 255, 40, 50, 60, 255]);
    }

    /// Une image tronquée — grim interrompu — n'est pas une image.
    #[test]
    fn un_ppm_tronque_est_refuse() {
        assert!(lire_le_ppm(b"P6\n2 1\n255\n\x0a\x14\x1e").is_none());
        assert!(lire_le_ppm(b"P6\n2 1\n65535\n\x0a\x14\x1e\x28\x32\x3c").is_none());
        assert!(lire_le_ppm(b"P5\n1 1\n255\n\x0a").is_none());
        assert!(lire_le_ppm(b"").is_none());
    }

    #[test]
    fn une_application_se_nomme_par_son_fichier_desktop() {
        let dossier = std::env::temp_dir().join(format!("ccraft-desktop-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        std::fs::write(
            dossier.join("firefox.desktop"),
            "[Desktop Action neuf]\nName=Nouvelle fenêtre\n[Desktop Entry]\nName[fr]=Le Firefox\n\
             Name=Firefox\n",
        )
        .unwrap();
        let dossiers = [dossier.clone()];
        let nom = |classe| nom_de_l_application(classe, &dossiers);
        assert_eq!(nom("Firefox").as_deref(), Some("Firefox"));
        assert_eq!(nom("org.gnome.Nautilus").as_deref(), Some("Nautilus"));
        assert_eq!(nom("foot").as_deref(), Some("foot"));
        assert_eq!(nom(""), None);
        assert_eq!(nom("../x/firefox").as_deref(), Some("/x/firefox"));
        std::fs::remove_dir_all(&dossier).unwrap();
    }

    /// Une fenêtre affichée hors de l'écran de son espace n'est jamais dessinée : `grim` attend
    /// son image sans fin, et figeait l'application (critère 108.3).
    #[test]
    fn une_fenetre_que_hyprland_ne_dessine_pas_se_refuse() {
        let mut muet = Command::new("sh");
        muet.args(["-c", "exec sleep 5"]);
        assert_eq!(
            image_d_une_fenetre(&mut muet, Duration::from_millis(200)),
            Err(tr().procedure.sans_reponse.to_owned())
        );
    }

    /// Sous test, aucune session n'est lue : rien ne s'y capture, et la raison se dit.
    #[test]
    fn hors_de_hyprland_rien_ne_se_capture() {
        let autorisation = Hyprland.autorisation();
        assert!(!autorisation.accordee);
        assert_eq!(autorisation.detail, tr().capture.linux_sans_hyprland);
        assert!(Hyprland.capturer_tout().is_err());
    }
}

pub(super) fn cibles() -> Vec<super::ciblee::Cible> {
    let (Ok(clients), Ok(moniteurs)) = (hyprland::clients(), hyprland::moniteurs()) else {
        return vec![];
    };
    let Some(couches) = hyprland::superpositions() else {
        return vec![];
    };
    let liste = crate::linux::fenetres::liste();
    let ici = hyprland::a_l_ecran(&clients, &moniteurs);
    let sur = couches.into_iter().map(|cadre| super::ciblee::Cible {
        id: String::new(),
        pid: 0,
        application: String::new(),
        titre: String::new(),
        cadre,
    });
    sur.chain(ici.iter().map(|client| {
        super::ciblee::Cible {
            // Une fenêtre sans identifiant peut masquer la cible. La conserver
            // pour le contrôle de visibilité mais jamais dans la liste des choix.
            id: if clients
                .iter()
                .filter(|a| a.classe == client.classe && a.titre == client.titre)
                .count()
                == 1
            {
                liste
                    .identifiant(&client.classe, &client.titre)
                    .unwrap_or_default()
            } else {
                String::new()
            },
            pid: u32::try_from(client.pid).unwrap_or_default(),
            application: client.classe.clone(),
            titre: client.titre.clone(),
            cadre: client.cadre,
        }
    }))
    .collect()
}

pub(super) fn bouton() -> Option<([f64; 2], bool)> {
    // Hyprland publie la position du curseur, pas les événements des
    // boutons des autres applications. La prise à la demande reste distincte.
    None
}

pub(super) fn isoler(cible: &super::ciblee::Cible) -> Result<(ImageRvba, Option<f64>), String> {
    if cible.id.is_empty() || cible.id.starts_with('-') {
        return Err(tr().procedure.hors_perimetre.into());
    }
    let mut grim = Command::new("grim");
    grim.args(["-t", "ppm", "-T", &cible.id, "-"]);
    let image = image_d_une_fenetre(&mut grim, DELAI_D_UNE_FENETRE)?;
    Ok((image, hyprland::echelle_de_la_fenetre(cible.cadre)))
}

fn image_d_une_fenetre(grim: &mut Command, delai: Duration) -> Result<ImageRvba, String> {
    let sortie = programme::attendre(grim, delai).map_err(|e| match e.kind() {
        ErrorKind::TimedOut => tr().procedure.sans_reponse,
        _ => tr().procedure.indisponible,
    })?;
    if !sortie.status.success() {
        return Err(tr().procedure.indisponible.into());
    }
    lire_le_ppm(&sortie.stdout).ok_or_else(|| tr().capture.image_de_grim_illisible.into())
}

pub(super) fn dimensions_cible(cible: &super::ciblee::Cible) -> Option<([u32; 2], f64)> {
    let k = hyprland::echelle_de_la_fenetre(cible.cadre)?;
    let [_, _, w, h] = cible.cadre;
    Some(([(w * k).round() as u32, (h * k).round() as u32], k))
}

// Un axe Wayland synthétique viserait la surface sous le pointeur. Le
// protocole de capture ne sait pas adresser la molette à un toplevel.
pub(super) fn pilotage() -> bool {
    false
}
pub(super) fn avancer(_: &super::ciblee::Cible, _: [f64; 2], _: bool, _: i32) -> bool {
    false
}
