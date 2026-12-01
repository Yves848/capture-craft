//! La lecture d'une zone de l'écran — issue #35, ADR 0039 : le mode *Texte* de la sélection
//! en fait du texte dans le presse-papiers, sans image intermédiaire.
//!
//! Les codes QR d'abord, que lit le cœur sur les trois systèmes : une zone qui en montre un
//! donne son contenu. Faute de code, le texte, que reconnaît le moteur du système — Vision
//! sous macOS, `Windows.Media.Ocr` sous Windows — et que le cœur range en rangées. Linux n'a
//! pas de moteur : la lecture le dit, plutôt que de rendre un texte vide.
//!
//! Le même moteur lit, en tâche de fond, le texte de chaque capture de la bibliothèque, que
//! la recherche y trouve ([`fond`] ; issue #63, ADR 0048).
//!
//! Les moteurs de macOS et de Windows ne se contrôlent ici qu'en types ; celui de macOS a
//! son essai, qui tourne sur le Mac. Chacun rend la raison de ce qui échoue — une langue que
//! le système ne lit pas, surtout (spécification, § 5.5) —, jamais un texte vide.

pub mod fond;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

use std::sync::mpsc::{self, Receiver};

use ccraft_coeur::{ImageRvba, LigneLue, TexteReconnu, cadre_du_texte, lire_les_codes_qr};

use crate::capture::geometrie::rogner;
use crate::langue::tr;

/// Ce qu'une zone a donné à lire.
#[derive(Clone, Debug, PartialEq)]
pub enum Lu {
    /// Les codes QR de la zone, dans l'ordre de lecture.
    Codes(Vec<String>),
    /// Son texte, rangé.
    Texte(TexteReconnu),
}

impl Lu {
    /// Ce qui va au presse-papiers. Le contenu d'un code se copie tel qu'il est écrit — c'est
    /// une donnée, pas un texte mis en page : `sur_une_ligne` ne vaut que pour le texte.
    pub fn ecrire(&self, sur_une_ligne: bool) -> String {
        match self {
            Lu::Codes(codes) => codes.join("\n"),
            Lu::Texte(texte) => texte.ecrire(!sur_une_ligne),
        }
    }
}

/// Lit `image` : ses codes QR, puis, s'il n'y en a pas, son texte, en `langue` — un code
/// ISO 639 ; `None`, celle que cherche le moteur. Une zone sans rien à lire est un échec.
///
/// Le moteur ne voit que le contenu, le fond uni autour rogné : Vision perd un texte court au
/// milieu d'une grande zone vide (`cadre_du_texte`). Les cadres des lignes restent ceux de
/// l'image rognée : le rangement ne dépend que de leurs places relatives.
pub fn lire(image: &ImageRvba, langue: Option<&str>) -> Result<Lu, String> {
    let codes = lire_les_codes_qr(image);
    if !codes.is_empty() {
        return Ok(Lu::Codes(codes));
    }
    let texte = lire_le_texte(image, langue)?;
    if texte.est_vide() {
        return Err(tr().lecture.aucun_texte.into());
    }
    Ok(Lu::Texte(texte))
}

/// Le texte de `image`, rangé, sans ses codes QR : ce que la bibliothèque garde de chaque
/// capture (issue #63, ADR 0048). Une image sans texte n'est pas un échec : elle rend un texte
/// vide. Seul le moteur échoue — une langue que le système ne lit pas, Linux qui n'en a pas.
///
/// Le moteur ne voit que le contenu, le fond uni autour rogné : Vision perd un texte court au
/// milieu d'une grande zone vide (`cadre_du_texte`).
pub fn lire_le_texte(image: &ImageRvba, langue: Option<&str>) -> Result<TexteReconnu, String> {
    let rognee;
    let a_lire = match cadre_du_texte(image) {
        Some(cadre) => {
            rognee = rogner(image, cadre)?;
            &rognee
        }
        None => image,
    };
    Ok(TexteReconnu::ranger(reconnaitre(a_lire, langue)?))
}

/// Les lignes de `image` et leurs mots, chacun à sa place dans l'image entière — ce que lit
/// le masquage assisté (issue #62). Le moteur ne voit que le contenu, le fond uni autour
/// rogné, comme pour [`lire`] ; les cadres reviennent ensuite à l'image entière. Une image sans
/// texte rend une liste vide : ce n'est pas un échec, il n'y a rien à proposer.
///
/// Sous Linux, sans moteur, le masquage assisté ne l'appelle pas : il dit d'emblée qu'il ne
/// peut rien proposer.
#[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
pub fn lire_les_mots(image: &ImageRvba, langue: Option<&str>) -> Result<Vec<LigneLue>, String> {
    let cadre = cadre_du_texte(image);
    let rognee;
    let a_lire = match cadre {
        Some(cadre) => {
            rognee = rogner(image, cadre)?;
            &rognee
        }
        None => image,
    };
    let mut lignes = reconnaitre(a_lire, langue)?;
    if let Some(cadre) = cadre {
        let (dx, dy) = (cadre.x as f32, cadre.y as f32);
        for ligne in &mut lignes {
            decaler(&mut ligne.cadre, dx, dy);
            for mot in &mut ligne.mots {
                decaler(&mut mot.cadre, dx, dy);
            }
        }
    }
    Ok(lignes)
}

#[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
fn decaler(cadre: &mut [f32; 4], dx: f32, dy: f32) {
    cadre[0] += dx;
    cadre[1] += dy;
}

/// Lit `image` dans un fil à part — le moteur du système peut y passer des secondes, une
/// minute la première fois sous macOS —, et appelle `reveil` une fois la lecture rendue. Un
/// fil qui s'arrête sans rien rendre lâche l'émetteur : c'est au récepteur de le dire.
pub fn lancer(
    image: ImageRvba,
    langue: Option<String>,
    reveil: impl Fn() + Send + 'static,
) -> Receiver<Result<Lu, String>> {
    dans_un_fil(move || lire(&image, langue.as_deref()), reveil)
}

/// Comme [`lancer`], pour [`lire_les_mots`].
#[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
pub fn lancer_les_mots(
    image: ImageRvba,
    langue: Option<String>,
    reveil: impl Fn() + Send + 'static,
) -> Receiver<Result<Vec<LigneLue>, String>> {
    dans_un_fil(move || lire_les_mots(&image, langue.as_deref()), reveil)
}

fn dans_un_fil<T: Send + 'static>(
    lecture: impl FnOnce() -> Result<T, String> + Send + 'static,
    reveil: impl Fn() + Send + 'static,
) -> Receiver<Result<T, String>> {
    let (vers, depuis) = mpsc::channel();
    let lancement = std::thread::Builder::new()
        .name("lecture".into())
        .spawn(move || {
            let _ = vers.send(lecture());
            reveil();
        });
    if let Err(e) = lancement {
        let (vers, depuis) = mpsc::channel();
        let _ = vers.send(Err((tr().lecture.fil_refuse)(&e.to_string())));
        return depuis;
    }
    depuis
}

/// La sous-étiquette de langue d'une étiquette BCP 47 : `fr` pour `fr-FR`, `zh` pour
/// `zh-Hans`. C'est ce qu'on compare au code ISO 639 de la configuration.
#[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
fn langue_de(etiquette: &str) -> String {
    etiquette
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_lowercase()
}

#[cfg(target_os = "macos")]
fn reconnaitre(image: &ImageRvba, langue: Option<&str>) -> Result<Vec<LigneLue>, String> {
    macos::reconnaitre(image, langue)
}

#[cfg(target_os = "windows")]
fn reconnaitre(image: &ImageRvba, langue: Option<&str>) -> Result<Vec<LigneLue>, String> {
    windows::reconnaitre(image, langue)
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn reconnaitre(_image: &ImageRvba, _langue: Option<&str>) -> Result<Vec<LigneLue>, String> {
    Err(tr().lecture.pas_de_moteur.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn la_sous_etiquette_se_compare_au_code_de_la_configuration() {
        assert_eq!(langue_de("fr-FR"), "fr");
        assert_eq!(langue_de("zh-Hans"), "zh");
        assert_eq!(langue_de("EN_us"), "en");
        assert_eq!(langue_de("de"), "de");
    }

    #[test]
    fn le_contenu_d_un_code_ne_perd_pas_ses_sauts_de_ligne() {
        let codes = Lu::Codes(vec!["WIFI:S:maison;;\nfin".into(), "deux".into()]);
        assert_eq!(codes.ecrire(true), "WIFI:S:maison;;\nfin\ndeux");
        assert_eq!(codes.ecrire(false), codes.ecrire(true));
    }

    /// Une zone unie n'a rien à lire : sous Linux, faute de moteur, la lecture le dit ; elle
    /// ne rend jamais un texte vide.
    #[test]
    fn une_zone_sans_code_ne_rend_pas_un_texte_vide() {
        let image = ImageRvba::new(64, 32, [250; 64 * 32 * 4].to_vec()).unwrap();
        let erreur = lire(&image, None).unwrap_err();
        assert!(!erreur.is_empty());
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        assert_eq!(erreur, tr().lecture.pas_de_moteur);
    }

    /// Sous Linux, pas de moteur : la lecture des mots le dit, elle ne rend pas une liste
    /// vide qui passerait pour « rien à masquer ».
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    #[test]
    fn sans_moteur_la_lecture_des_mots_le_dit() {
        let image = ImageRvba::new(64, 32, [250; 64 * 32 * 4].to_vec()).unwrap();
        assert_eq!(
            lire_les_mots(&image, None),
            Err(tr().lecture.pas_de_moteur.to_owned())
        );
    }

    /// Le délai est large : sous macOS, Vision charge son modèle à la première lecture du
    /// processus, et sert les autres essais d'abord — dix secondes n'y suffisaient pas, quand
    /// cet essai seul rend en un vingtième de seconde.
    #[test]
    fn la_lecture_se_rend_par_son_fil_et_reveille() {
        let image = ImageRvba::new(16, 16, [0; 16 * 16 * 4].to_vec()).unwrap();
        let (vers, reveille) = mpsc::channel();
        let depuis = lancer(image, None, move || {
            let _ = vers.send(());
        });
        assert!(depuis.recv_timeout(Duration::from_secs(120)).is_ok());
        assert!(reveille.recv_timeout(Duration::from_secs(120)).is_ok());
    }
}
