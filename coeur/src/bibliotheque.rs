//! La bibliothèque sur disque — ADR 0011 : où vont les fichiers d'une capture, et comment on
//! les retrouve d'après leur nom ; ADR 0045 : les projets. Ce module ne lit ni n'écrit aucun
//! fichier : il nomme, et qui l'appelle écrit (ADR 0004).
//!
//! ```text
//! Capture-Craft/
//!   2026-11/
//!     2026-11-19 14.02.11 Safari.png       l'image aplatie : ce qu'on voit, ce qui se partage
//!     2026-11-19 14.05.30 Safari.mp4       un enregistrement, .gif ou .mp4 : lui seul (ADR 0086)
//!   Client A/                              un projet : rien que des images aplaties
//!     2026-11/
//!       2026-11-20 09.15.42 Teams.png
//!   .originaux/
//!     2026-11/
//!       2026-11-19 14.02.11 Safari.png     l'image d'origine, sous les annotations
//!       2026-11-19 14.02.11 Safari.json    le document qui la désigne (ADR 0005)
//!       2026-11-19 14.02.11 Safari.txt     le texte lu dans l'image d'origine (ADR 0048)
//!     Client A/
//!       2026-11/
//!         2026-11-20 09.15.42 Teams.png
//!         2026-11-20 09.15.42 Teams.json
//!         2026-11-20 09.15.42 Teams.txt
//! ```
//!
//! L'image visible et son document se retrouvent par leur nom : même projet, même mois, même
//! nom. Une image renommée à la main perd son document — elle se rouvre alors comme une image
//! quelconque, sans rien perdre de ce qu'elle montre.
//!
//! La panne silencieuse gardée ici : **un dossier de projet qui contiendrait un original**.
//! Le dossier d'un projet se copie, se compresse, se remet en entier ; ses originaux vivent
//! donc sous le `.originaux` de la racine, jamais dans le sien (ADR 0045).
//!
//! Le texte lu dans l'image d'origine ([`TexteDeCapture`]) dit sur quelle image il a été lu,
//! par son empreinte : celui d'une image d'origine remplacée depuis — un assemblage — ne vaut
//! plus pour la capture, et ne doit rien lui faire trouver.

use crate::TexteReconnu;

/// Le dossier, à la racine de la bibliothèque, où vivent les images d'origine et les
/// documents. Le point le cache sous macOS et Linux ; sous Windows, qui l'ignore, l'attribut
/// « caché » s'y ajoute à sa création.
pub const DOSSIER_DES_ORIGINAUX: &str = ".originaux";

/// La première ligne d'un fichier de texte, avant l'empreinte : son format et sa version.
const EN_TETE_DU_TEXTE: &str = "capture-craft/texte 1 sha256=";

/// Au-delà, le nom d'une application est coupé : un nom de fichier doit rester lisible dans
/// une colonne du Finder ou de l'Explorateur. Le nom d'un projet que l'outil crée aussi.
const LONGUEUR_MAX_APPLICATION: usize = 60;

/// Les noms que Windows réserve à ses périphériques : un dossier ne s'y appelle pas ainsi,
/// avec ou sans extension.
const NOMS_RESERVES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Un instant, à la seconde, en heure locale : c'est l'heure de l'horloge de l'utilisateur
/// qui nomme ses captures, pas celle de Greenwich.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Horodatage {
    annee: u16,
    mois: u8,
    jour: u8,
    heure: u8,
    minute: u8,
    seconde: u8,
}

impl Horodatage {
    /// Refuse une date qui n'en est pas une : un mois 13 rangerait la capture dans un dossier
    /// qu'aucun tri ne place nulle part. La seconde 60 — une seconde intercalaire — est admise.
    pub fn new(annee: u16, mois: u8, jour: u8, heure: u8, minute: u8, seconde: u8) -> Option<Self> {
        let valide = (1..=9999).contains(&annee)
            && (1..=12).contains(&mois)
            && (1..=31).contains(&jour)
            && heure < 24
            && minute < 60
            && seconde <= 60;
        valide.then_some(Horodatage {
            annee,
            mois,
            jour,
            heure,
            minute,
            seconde,
        })
    }

    /// `2026-11` : le dossier du mois.
    fn mois(&self) -> String {
        format!("{:04}-{:02}", self.annee, self.mois)
    }
}

/// Une capture dans la bibliothèque : son projet, s'il en a un, son dossier du mois, et son
/// nom sans extension.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Emplacement {
    projet: Option<String>,
    mois: String,
    nom: String,
}

impl Emplacement {
    /// L'emplacement d'une capture prise à `quand` dans `application`, sans projet. `rang`
    /// départage les captures qui tomberaient sous le même nom : 1 pour la première, puis 2,
    /// 3… ajoutés à la fin, comme le fait le Finder.
    pub fn nouveau(quand: Horodatage, application: Option<&str>, rang: u32) -> Emplacement {
        let mut nom = format!(
            "{} {:02}.{:02}.{:02}",
            format_args!("{}-{:02}", quand.mois(), quand.jour),
            quand.heure,
            quand.minute,
            quand.seconde
        );
        if let Some(application) = application.and_then(nom_d_application) {
            nom.push(' ');
            nom.push_str(&application);
        }
        if rang >= 2 {
            nom.push_str(&format!(" {rang}"));
        }
        Emplacement {
            projet: None,
            mois: quand.mois(),
            nom,
        }
    }

    /// La même capture, rangée dans `projet` — ou sans projet. Le nom et le mois ne changent
    /// pas : le document désigne son original par son seul nom, et le suit sans être réécrit.
    ///
    /// `projet` doit être un nom que [`est_un_projet`] reconnaît : un autre ferait sortir les
    /// fichiers de la bibliothèque, ou les mêlerait à un mois.
    pub fn dans_le_projet(self, projet: Option<&str>) -> Emplacement {
        debug_assert!(projet.is_none_or(est_un_projet), "{projet:?}");
        Emplacement {
            projet: projet.map(str::to_owned),
            ..self
        }
    }

    /// Reconnaît une image visible de la bibliothèque à la fin de son chemin, relatif à la
    /// racine : `[mois, fichier]` sans projet, `[projet, mois, fichier]` dans un projet.
    pub fn de_l_image_visible(parties: &[&str]) -> Option<Emplacement> {
        let (projet, mois, fichier) = match *parties {
            [mois, fichier] => (None, mois, fichier),
            [projet, mois, fichier] if est_un_projet(projet) => (Some(projet), mois, fichier),
            _ => return None,
        };
        Emplacement::reconnu(projet, mois, fichier, ".png")
    }

    /// Reconnaît un document de la bibliothèque à la fin de son chemin, relatif à la racine :
    /// `[.originaux, mois, fichier]` sans projet, `[.originaux, projet, mois, fichier]` dans
    /// un projet.
    pub fn du_document(parties: &[&str]) -> Option<Emplacement> {
        Emplacement::sous_les_originaux(parties, ".json")
    }

    /// Reconnaît une image d'origine, comme [`Emplacement::du_document`].
    pub fn de_l_image_originale(parties: &[&str]) -> Option<Emplacement> {
        Emplacement::sous_les_originaux(parties, ".png")
    }

    /// Reconnaît le texte d'une capture (ADR 0048), comme [`Emplacement::du_document`].
    pub fn du_texte(parties: &[&str]) -> Option<Emplacement> {
        Emplacement::sous_les_originaux(parties, ".txt")
    }

    fn sous_les_originaux(parties: &[&str], extension: &str) -> Option<Emplacement> {
        let (projet, mois, fichier) = match *parties {
            [DOSSIER_DES_ORIGINAUX, mois, fichier] => (None, mois, fichier),
            [DOSSIER_DES_ORIGINAUX, projet, mois, fichier] if est_un_projet(projet) => {
                (Some(projet), mois, fichier)
            }
            _ => return None,
        };
        Emplacement::reconnu(projet, mois, fichier, extension)
    }

    fn reconnu(
        projet: Option<&str>,
        mois: &str,
        fichier: &str,
        extension: &str,
    ) -> Option<Emplacement> {
        let nom = sans_extension(fichier, extension)?;
        est_un_mois(mois).then(|| Emplacement {
            projet: projet.map(str::to_owned),
            mois: mois.to_owned(),
            nom: nom.to_owned(),
        })
    }

    pub fn nom(&self) -> &str {
        &self.nom
    }

    /// `2026-11`.
    pub fn mois(&self) -> &str {
        &self.mois
    }

    /// Le projet de la capture ; `None` sans projet.
    pub fn projet(&self) -> Option<&str> {
        self.projet.as_deref()
    }

    /// L'image aplatie, relative à la racine : `[projet,] mois, fichier`.
    pub fn image_visible(&self) -> Vec<String> {
        let mut parties: Vec<String> = self.projet.iter().cloned().collect();
        parties.push(self.mois.clone());
        parties.push(format!("{}.png", self.nom));
        parties
    }

    /// L'image d'origine, relative à la racine : `.originaux, [projet,] mois, fichier`.
    pub fn image_originale(&self) -> Vec<String> {
        self.a_l_ecart(self.fichier_d_origine())
    }

    /// Le document, relatif à la racine : `.originaux, [projet,] mois, fichier`.
    pub fn document(&self) -> Vec<String> {
        self.a_l_ecart(format!("{}.json", self.nom))
    }

    /// Sous le `.originaux` de la racine, jamais sous celui d'un projet : le dossier d'un
    /// projet ne contient que ce qui se partage.
    fn a_l_ecart(&self, fichier: String) -> Vec<String> {
        let mut parties = vec![DOSSIER_DES_ORIGINAUX.to_owned()];
        parties.extend(self.projet.iter().cloned());
        parties.push(self.mois.clone());
        parties.push(fichier);
        parties
    }

    /// Le texte lu dans l'image d'origine, relatif à la racine : `.originaux, [projet,] mois,
    /// fichier`. Il est à l'écart avec elle : il dit aussi ce que les masques cachent.
    pub fn texte(&self) -> Vec<String> {
        self.a_l_ecart(format!("{}.txt", self.nom))
    }

    /// Ce que le document écrit dans `origine.fichier` : l'image d'origine est sa voisine.
    pub fn fichier_d_origine(&self) -> String {
        format!("{}.png", self.nom)
    }
}

/// Le texte lu dans l'image d'origine d'une capture, tel que l'écrit son fichier `.txt`
/// (ADR 0048) : une première ligne qui dit le format et l'empreinte de l'image lue, puis le
/// texte, une rangée de l'écran par ligne. Une image sans texte donne l'en-tête seul : elle
/// est lue, et ne se relit pas.
///
/// ```text
/// capture-craft/texte 1 sha256=9f2c…64 caractères hexadécimaux…
/// Issue #42 — GitLab
/// Le rendu échoue sur une image de 1 × 1
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TexteDeCapture {
    /// L'empreinte SHA-256 des octets de l'image lue, en minuscules : celle qu'écrit le
    /// document dans `origine.sha256` tant que l'image d'origine n'a pas changé.
    empreinte: String,
    /// Le texte, une rangée par ligne, sans saut de ligne final ; vide quand l'image n'en
    /// montrait pas.
    texte: String,
}

impl TexteDeCapture {
    /// Le texte `texte`, lu dans l'image dont les octets ont l'empreinte `empreinte`. `None`
    /// pour une empreinte qui n'en est pas une : elle ne désignerait aucune image.
    pub fn new(empreinte: &str, texte: &TexteReconnu) -> Option<TexteDeCapture> {
        est_une_empreinte(empreinte).then(|| TexteDeCapture {
            empreinte: empreinte.to_owned(),
            texte: texte.ecrire(true),
        })
    }

    /// Lit un fichier de texte. `None` pour ce qui n'en est pas un dans ce format et cette
    /// version : un tel fichier ne vaut pour aucune image, et ne se remplace pas.
    pub fn lire(contenu: &str) -> Option<TexteDeCapture> {
        let (premiere, reste) = contenu.split_once('\n').unwrap_or((contenu, ""));
        let empreinte = premiere
            .trim_end_matches('\r')
            .strip_prefix(EN_TETE_DU_TEXTE)?;
        est_une_empreinte(empreinte).then(|| TexteDeCapture {
            empreinte: empreinte.to_owned(),
            texte: reste.lines().collect::<Vec<_>>().join("\n"),
        })
    }

    /// Le contenu du fichier, `\n` en fin de chaque ligne sur tous les systèmes.
    pub fn ecrire(&self) -> String {
        let mut contenu = format!("{EN_TETE_DU_TEXTE}{}\n", self.empreinte);
        if !self.texte.is_empty() {
            contenu.push_str(&self.texte);
            contenu.push('\n');
        }
        contenu
    }

    /// Le texte vaut-il pour l'image d'origine d'empreinte `empreinte` — celle que désigne
    /// le document ? Lu sur une autre, il dirait ce que la capture ne montre plus.
    pub fn vaut_pour(&self, empreinte: &str) -> bool {
        self.empreinte.eq_ignore_ascii_case(empreinte)
    }

    pub fn empreinte(&self) -> &str {
        &self.empreinte
    }

    pub fn texte(&self) -> &str {
        &self.texte
    }
}

/// Soixante-quatre chiffres hexadécimaux en minuscules : la forme que rend
/// [`crate::empreinte_sha256`].
fn est_une_empreinte(texte: &str) -> bool {
    texte.len() == 64
        && texte
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

/// Le nom d'une application, tel qu'il peut entrer dans un nom de fichier sur les trois
/// systèmes : sans `/ \ : * ? " < > |` ni caractère de contrôle — Windows les refuse, et
/// `/` ou `:` changent de sens sous macOS —, sans espace ni point aux bouts, d'au plus
/// soixante caractères. `None` s'il n'en reste rien.
pub fn nom_d_application(brut: &str) -> Option<String> {
    let propre: String = brut
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
                ' '
            } else {
                c
            }
        })
        .collect();
    let mut nom = propre.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some((coupure, _)) = nom.char_indices().nth(LONGUEUR_MAX_APPLICATION) {
        nom.truncate(coupure);
    }
    let nom = nom.trim_matches(|c: char| c == '.' || c.is_whitespace());
    (!nom.is_empty()).then(|| nom.to_owned())
}

/// Le nom d'un projet que l'outil crée, ou que la configuration désigne : nettoyé comme celui
/// d'une application, il entre dans un nom de dossier sur les trois systèmes (ADR 0045).
/// `None` s'il n'en reste rien, s'il a la forme d'un mois — `2026-11` se lirait comme le
/// dossier de novembre, et ses captures s'y mêleraient —, ou si Windows le réserve à un
/// périphérique : `CON`, `NUL`, `COM1`…
pub fn nom_de_projet(brut: &str) -> Option<String> {
    let nom = nom_d_application(brut)?;
    let tronc = nom.split('.').next().unwrap_or_default().trim_end();
    let reserve = NOMS_RESERVES.iter().any(|r| tronc.eq_ignore_ascii_case(r));
    (!est_un_mois(&nom) && !reserve).then_some(nom)
}

/// Le dossier `dossier`, à la racine de la bibliothèque, est-il un projet ? Tout dossier qui
/// n'est pas un mois et dont le nom ne commence pas par un point — un dossier fait dans le
/// Finder en est un, même si l'outil ne l'aurait pas nommé ainsi (ADR 0045).
///
/// Un nom qui porte `/`, `\`, `:` ou un caractère de contrôle n'en est pas un : joint à la
/// racine, il en sortirait — `C:` désigne un lecteur sous Windows — ou n'y désignerait pas
/// un seul dossier.
pub fn est_un_projet(dossier: &str) -> bool {
    !dossier.is_empty()
        && !dossier.starts_with('.')
        && !est_un_mois(dossier)
        && !dossier
            .chars()
            .any(|c| c.is_control() || matches!(c, '/' | '\\' | ':'))
}

fn sans_extension<'a>(fichier: &'a str, extension: &str) -> Option<&'a str> {
    let coupure = fichier.len().checked_sub(extension.len())?;
    let (nom, fin) = (fichier.get(..coupure)?, fichier.get(coupure..)?);
    (fin.eq_ignore_ascii_case(extension) && !nom.is_empty() && !nom.starts_with('.')).then_some(nom)
}

/// `AAAA-MM`, le mois entre 01 et 12 : le nom d'un dossier de mois.
pub fn est_un_mois(dossier: &str) -> bool {
    let o = dossier.as_bytes();
    o.len() == 7
        && o[..4].iter().all(u8::is_ascii_digit)
        && o[4] == b'-'
        && o[5..].iter().all(u8::is_ascii_digit)
        && matches!(
            &dossier[5..],
            "01" | "02" | "03" | "04" | "05" | "06" | "07" | "08" | "09" | "10" | "11" | "12"
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quand() -> Horodatage {
        Horodatage::new(2026, 11, 19, 14, 2, 11).unwrap()
    }

    /// Reconnaît `chemin`, relatif à la racine, par `f`.
    fn reconnu(chemin: &[String], f: fn(&[&str]) -> Option<Emplacement>) -> Option<Emplacement> {
        f(&chemin.iter().map(String::as_str).collect::<Vec<_>>())
    }

    #[test]
    fn une_capture_se_range_au_mois_sous_sa_date_et_son_application() {
        let e = Emplacement::nouveau(quand(), Some("Safari"), 1);
        assert_eq!(e.nom(), "2026-11-19 14.02.11 Safari");
        assert_eq!(e.projet(), None);
        assert_eq!(
            e.image_visible(),
            ["2026-11", "2026-11-19 14.02.11 Safari.png"]
        );
        assert_eq!(
            e.image_originale(),
            [".originaux", "2026-11", "2026-11-19 14.02.11 Safari.png"]
        );
        assert_eq!(
            e.document(),
            [".originaux", "2026-11", "2026-11-19 14.02.11 Safari.json"]
        );
        assert_eq!(e.fichier_d_origine(), "2026-11-19 14.02.11 Safari.png");
    }

    /// La garde de l'ADR 0045 : le dossier d'un projet ne contient que l'image aplatie. Son
    /// original et son document vont sous le `.originaux` de la racine — copier le dossier du
    /// projet ne les emporte pas.
    #[test]
    fn dans_un_projet_seule_l_image_visible_est_dans_son_dossier() {
        let e = Emplacement::nouveau(quand(), Some("Teams"), 1).dans_le_projet(Some("Client A"));
        assert_eq!(e.projet(), Some("Client A"));
        assert_eq!(
            e.image_visible(),
            ["Client A", "2026-11", "2026-11-19 14.02.11 Teams.png"]
        );
        assert_eq!(
            e.image_originale(),
            [
                ".originaux",
                "Client A",
                "2026-11",
                "2026-11-19 14.02.11 Teams.png"
            ]
        );
        assert_eq!(
            e.document(),
            [
                ".originaux",
                "Client A",
                "2026-11",
                "2026-11-19 14.02.11 Teams.json"
            ]
        );
        // Le document désigne toujours son original par son seul nom.
        assert_eq!(e.fichier_d_origine(), "2026-11-19 14.02.11 Teams.png");
        assert_eq!(
            e.clone().dans_le_projet(None),
            Emplacement::nouveau(quand(), Some("Teams"), 1)
        );
    }

    #[test]
    fn les_nombres_sont_completes_de_zeros_pour_se_trier() {
        let e = Emplacement::nouveau(Horodatage::new(2027, 1, 5, 9, 7, 3).unwrap(), None, 1);
        assert_eq!(e.image_visible(), ["2027-01", "2027-01-05 09.07.03.png"]);
    }

    #[test]
    fn le_rang_departage_deux_captures_de_la_meme_seconde() {
        assert_eq!(
            Emplacement::nouveau(quand(), Some("Safari"), 2).nom(),
            "2026-11-19 14.02.11 Safari 2"
        );
        assert_eq!(
            Emplacement::nouveau(quand(), None, 3).nom(),
            "2026-11-19 14.02.11 3"
        );
    }

    #[test]
    fn le_nom_d_application_entre_dans_un_nom_de_fichier_partout() {
        assert_eq!(nom_d_application("Safari").as_deref(), Some("Safari"));
        assert_eq!(
            nom_d_application("Mail: Boîte").as_deref(),
            Some("Mail Boîte")
        );
        assert_eq!(
            nom_d_application(r#"a/b\c:d*e?f"g<h>i|j"#).as_deref(),
            Some("a b c d e f g h i j")
        );
        assert_eq!(
            nom_d_application("  Teams\t\n(work)  ").as_deref(),
            Some("Teams (work)")
        );
        assert_eq!(
            nom_d_application("Visual Studio Code.").as_deref(),
            Some("Visual Studio Code")
        );
        assert_eq!(nom_d_application(" ... "), None);
        assert_eq!(nom_d_application("/:*"), None);
        assert_eq!(nom_d_application(""), None);
        let long = "é".repeat(80);
        assert_eq!(nom_d_application(&long).unwrap().chars().count(), 60);
        // Ce qui ne donne rien s'efface du nom de la capture, sans espace en trop.
        assert_eq!(
            Emplacement::nouveau(quand(), Some(" | "), 1).nom(),
            "2026-11-19 14.02.11"
        );
    }

    #[test]
    fn le_nom_d_un_projet_entre_dans_un_nom_de_dossier_partout() {
        assert_eq!(nom_de_projet("Client A").as_deref(), Some("Client A"));
        assert_eq!(
            nom_de_projet("  Refonte : site  ").as_deref(),
            Some("Refonte site")
        );
        // Sortir de la bibliothèque, ou se cacher sous un point : nettoyé.
        assert_eq!(nom_de_projet("../Ailleurs").as_deref(), Some("Ailleurs"));
        assert_eq!(nom_de_projet(".originaux").as_deref(), Some("originaux"));
        assert_eq!(nom_de_projet("C:").as_deref(), Some("C"));
        assert_eq!(nom_de_projet(" ... "), None);
        assert_eq!(nom_de_projet(&"x".repeat(80)).unwrap().len(), 60);
        // Ce que nom_de_projet rend, la bibliothèque le lit comme un projet.
        for brut in [
            "Client A",
            "../Ailleurs",
            ".originaux",
            "C:",
            "2026-13",
            "COM10",
        ] {
            let nom = nom_de_projet(brut).unwrap();
            assert!(est_un_projet(&nom), "{nom}");
        }
    }

    /// La garde : un projet nommé comme un mois se lirait comme le dossier de ce mois, et
    /// ses captures s'y mêleraient sans que rien le dise.
    #[test]
    fn un_projet_ne_s_appelle_pas_comme_un_mois() {
        assert_eq!(nom_de_projet("2026-11"), None);
        assert_eq!(nom_de_projet(" 2026-11. "), None);
        assert!(!est_un_projet("2026-11"));
        // Ce qui ressemble à un mois sans en être un reste un nom possible.
        assert_eq!(nom_de_projet("2026-13").as_deref(), Some("2026-13"));
        assert_eq!(
            nom_de_projet("2026-11 Client").as_deref(),
            Some("2026-11 Client")
        );
    }

    #[test]
    fn un_projet_ne_prend_pas_un_nom_que_windows_reserve() {
        for nom in ["CON", "con", "Nul", "aux.txt", "COM1", "lpt9", "PRN . x"] {
            assert_eq!(nom_de_projet(nom), None, "{nom}");
        }
        assert_eq!(nom_de_projet("Console").as_deref(), Some("Console"));
        assert_eq!(nom_de_projet("COM10").as_deref(), Some("COM10"));
    }

    #[test]
    fn un_dossier_fait_a_la_main_est_un_projet_s_il_n_est_ni_mois_ni_cache() {
        assert!(est_un_projet("Client A"));
        assert!(est_un_projet(&"long ".repeat(30)));
        assert!(est_un_projet("Fin. "));
        assert!(!est_un_projet(""));
        assert!(!est_un_projet(".originaux"));
        assert!(!est_un_projet(".."));
        assert!(!est_un_projet("2026-11"));
        assert!(!est_un_projet("a/b"));
        assert!(!est_un_projet(r"a\b"));
        assert!(!est_un_projet("C:"));
        assert!(!est_un_projet("a\nb"));
    }

    #[test]
    fn une_date_impossible_est_refusee() {
        assert!(Horodatage::new(2026, 13, 1, 0, 0, 0).is_none());
        assert!(Horodatage::new(2026, 0, 1, 0, 0, 0).is_none());
        assert!(Horodatage::new(2026, 11, 32, 0, 0, 0).is_none());
        assert!(Horodatage::new(2026, 11, 19, 24, 0, 0).is_none());
        assert!(Horodatage::new(2026, 11, 19, 23, 60, 0).is_none());
        assert!(Horodatage::new(2026, 12, 31, 23, 59, 60).is_some());
    }

    #[test]
    fn l_image_visible_et_le_document_se_retrouvent_l_un_l_autre() {
        let e = Emplacement::nouveau(quand(), Some("Safari"), 1);
        for e in [e.clone(), e.clone().dans_le_projet(Some("Client A"))] {
            assert_eq!(
                reconnu(&e.image_visible(), Emplacement::de_l_image_visible),
                Some(e.clone())
            );
            assert_eq!(
                reconnu(&e.document(), Emplacement::du_document),
                Some(e.clone())
            );
            assert_eq!(
                reconnu(&e.image_originale(), Emplacement::de_l_image_originale),
                Some(e.clone())
            );
        }
        assert_eq!(
            Emplacement::de_l_image_visible(&["2026-11", "2026-11-19 14.02.11 Safari.PNG"]),
            Some(e)
        );
    }

    #[test]
    fn le_texte_se_range_a_cote_du_document_et_s_y_reconnait() {
        let e = Emplacement::nouveau(quand(), Some("Safari"), 1);
        assert_eq!(
            e.texte(),
            [".originaux", "2026-11", "2026-11-19 14.02.11 Safari.txt"]
        );
        assert_eq!(reconnu(&e.texte(), Emplacement::du_texte), Some(e.clone()));
        // Le texte n'est ni un document, ni une image : rien ne le prend pour une capture.
        assert_eq!(reconnu(&e.texte(), Emplacement::du_document), None);
        assert_eq!(
            reconnu(&e.texte()[1..], Emplacement::de_l_image_visible),
            None
        );
        assert_eq!(Emplacement::du_texte(&["2026-11", "x", "a.txt"]), None);
        assert_eq!(
            Emplacement::du_texte(&[".originaux", "2026-11", "a.json"]),
            None
        );
        assert_eq!(
            Emplacement::du_texte(&[".originaux", "2026-11", ".a.txt.12.provisoire"]),
            None
        );
        // Dans un projet, il reste à l'écart avec l'original, sous `.originaux/<projet>/`.
        let dans = e.dans_le_projet(Some("Client A"));
        assert_eq!(
            dans.texte(),
            [
                ".originaux",
                "Client A",
                "2026-11",
                "2026-11-19 14.02.11 Safari.txt"
            ]
        );
        assert_eq!(reconnu(&dans.texte(), Emplacement::du_texte), Some(dans));
    }

    const EMPREINTE: &str = "9f2c000000000000000000000000000000000000000000000000000000000abc";

    fn rangees(lignes: &[&str]) -> TexteReconnu {
        TexteReconnu::ranger(lignes.iter().enumerate().map(|(i, texte)| crate::LigneLue {
            texte: (*texte).to_owned(),
            cadre: [0.0, 30.0 * i as f32, 100.0, 20.0],
            mots: Vec::new(),
        }))
    }

    #[test]
    fn le_texte_d_une_capture_dit_l_image_lue_puis_ses_rangees() {
        let texte =
            TexteDeCapture::new(EMPREINTE, &rangees(&["Issue #42 — GitLab", "Relevé"])).unwrap();
        let contenu = texte.ecrire();
        assert_eq!(
            contenu,
            format!("capture-craft/texte 1 sha256={EMPREINTE}\nIssue #42 — GitLab\nRelevé\n")
        );
        assert_eq!(TexteDeCapture::lire(&contenu), Some(texte.clone()));
        assert_eq!(texte.texte(), "Issue #42 — GitLab\nRelevé");
        // Relu après un passage par Windows, ses fins de ligne changées.
        assert_eq!(
            TexteDeCapture::lire(&contenu.replace('\n', "\r\n")),
            Some(texte)
        );
    }

    #[test]
    fn une_image_sans_texte_est_lue_quand_meme() {
        let vide = TexteDeCapture::new(EMPREINTE, &TexteReconnu::default()).unwrap();
        assert_eq!(
            vide.ecrire(),
            format!("capture-craft/texte 1 sha256={EMPREINTE}\n")
        );
        let relu = TexteDeCapture::lire(&vide.ecrire()).unwrap();
        assert_eq!(relu.texte(), "");
        assert!(relu.vaut_pour(EMPREINTE));
    }

    #[test]
    fn le_texte_ne_vaut_que_pour_l_image_ou_il_a_ete_lu() {
        let texte = TexteDeCapture::new(EMPREINTE, &rangees(&["un"])).unwrap();
        assert!(texte.vaut_pour(EMPREINTE));
        assert!(texte.vaut_pour(&EMPREINTE.to_uppercase()));
        let autre = EMPREINTE.replace("abc", "abd");
        assert!(!texte.vaut_pour(&autre));
        assert!(!texte.vaut_pour(""));
    }

    #[test]
    fn un_fichier_d_un_autre_format_ne_vaut_pour_aucune_image() {
        for contenu in [
            "",
            "Issue #42 — GitLab\n",
            &format!("capture-craft/texte 2 sha256={EMPREINTE}\nun\n"),
            &format!("capture-craft/texte 1 sha256={}\nun\n", &EMPREINTE[1..]),
            &format!(
                "capture-craft/texte 1 sha256={}\n",
                EMPREINTE.to_uppercase()
            ),
            &format!("capture-craft/texte 1 sha256={EMPREINTE} \n"),
            &format!(" capture-craft/texte 1 sha256={EMPREINTE}\n"),
        ] {
            assert_eq!(TexteDeCapture::lire(contenu), None, "{contenu:?}");
        }
        assert_eq!(
            TexteDeCapture::new("pas une empreinte", &rangees(&["un"])),
            None
        );
    }

    #[test]
    fn ce_qui_n_est_pas_range_ainsi_n_est_pas_reconnu() {
        let visible = Emplacement::de_l_image_visible;
        assert_eq!(visible(&["Bureau", "capture.png"]), None);
        assert_eq!(visible(&["2026-13", "capture.png"]), None);
        assert_eq!(visible(&["2026-1", "capture.png"]), None);
        assert_eq!(visible(&["2026-11", "capture.json"]), None);
        assert_eq!(visible(&["2026-11", ".png"]), None);
        assert_eq!(visible(&["2026-11", ".cache.png"]), None);
        assert_eq!(visible(&["capture.png"]), None);
        // Un original n'est pas une image visible d'un projet nommé « .originaux ».
        assert_eq!(visible(&[".originaux", "2026-11", "a.png"]), None);
        assert_eq!(visible(&["Client A", "Bureau", "a.png"]), None);
        assert_eq!(visible(&["a", "Client A", "2026-11", "a.png"]), None);
        let document = Emplacement::du_document;
        assert_eq!(document(&["originaux", "2026-11", "a.json"]), None);
        assert_eq!(document(&[".originaux", "2026-11", "a.png"]), None);
        assert_eq!(document(&[".originaux", "11-2026", "a.json"]), None);
        assert_eq!(
            document(&[".originaux", ".cache", "2026-11", "a.json"]),
            None
        );
        assert_eq!(
            document(&[".originaux", "2026-10", "2026-11", "a.json"]),
            None
        );
        assert_eq!(document(&["Client A", "2026-11", "a.json"]), None);
        assert_eq!(
            Emplacement::de_l_image_originale(&[".originaux", "2026-11", "a.json"]),
            None
        );
    }
}
