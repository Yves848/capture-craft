//! La bibliothèque sur disque — ADR 0011 : où vont les fichiers d'une capture, et comment on
//! les retrouve d'après leur nom. Ce module ne lit ni n'écrit aucun fichier : il nomme, et
//! qui l'appelle écrit (ADR 0004).
//!
//! ```text
//! Capture-Craft/
//!   2026-11/
//!     2026-11-19 14.02.11 Safari.png       l'image aplatie : ce qu'on voit, ce qui se partage
//!   .originaux/
//!     2026-11/
//!       2026-11-19 14.02.11 Safari.png     l'image d'origine, sous les annotations
//!       2026-11-19 14.02.11 Safari.json    le document qui la désigne (ADR 0005)
//!       2026-11-19 14.02.11 Safari.txt     le texte lu dans l'image d'origine (ADR 0048)
//! ```
//!
//! L'image visible et son document se retrouvent par leur nom : même mois, même nom. Une
//! image renommée à la main perd son document — elle se rouvre alors comme une image
//! quelconque, sans rien perdre de ce qu'elle montre.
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
/// une colonne du Finder ou de l'Explorateur.
const LONGUEUR_MAX_APPLICATION: usize = 60;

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

/// Une capture dans la bibliothèque : son dossier du mois, et son nom sans extension.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Emplacement {
    mois: String,
    nom: String,
}

impl Emplacement {
    /// L'emplacement d'une capture prise à `quand` dans `application`. `rang` départage les
    /// captures qui tomberaient sous le même nom : 1 pour la première, puis 2, 3… ajoutés à la
    /// fin, comme le fait le Finder.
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
            mois: quand.mois(),
            nom,
        }
    }

    /// Reconnaît une image visible de la bibliothèque à la fin de son chemin : le dossier du
    /// mois, puis le fichier.
    pub fn de_l_image_visible(mois: &str, fichier: &str) -> Option<Emplacement> {
        let nom = sans_extension(fichier, ".png")?;
        est_un_mois(mois).then(|| Emplacement {
            mois: mois.to_owned(),
            nom: nom.to_owned(),
        })
    }

    /// Reconnaît un document de la bibliothèque à la fin de son chemin : le dossier des
    /// originaux, celui du mois, puis le fichier.
    pub fn du_document(originaux: &str, mois: &str, fichier: &str) -> Option<Emplacement> {
        Emplacement::sous_les_originaux(originaux, mois, fichier, ".json")
    }

    /// Reconnaît le texte d'une capture à la fin de son chemin : le dossier des originaux,
    /// celui du mois, puis le fichier.
    pub fn du_texte(originaux: &str, mois: &str, fichier: &str) -> Option<Emplacement> {
        Emplacement::sous_les_originaux(originaux, mois, fichier, ".txt")
    }

    fn sous_les_originaux(
        originaux: &str,
        mois: &str,
        fichier: &str,
        extension: &str,
    ) -> Option<Emplacement> {
        let nom = sans_extension(fichier, extension)?;
        (originaux == DOSSIER_DES_ORIGINAUX && est_un_mois(mois)).then(|| Emplacement {
            mois: mois.to_owned(),
            nom: nom.to_owned(),
        })
    }

    pub fn nom(&self) -> &str {
        &self.nom
    }

    /// L'image aplatie, relative à la racine : `[mois, fichier]`.
    pub fn image_visible(&self) -> [String; 2] {
        [self.mois.clone(), format!("{}.png", self.nom)]
    }

    /// L'image d'origine, relative à la racine : `[.originaux, mois, fichier]`.
    pub fn image_originale(&self) -> [String; 3] {
        [
            DOSSIER_DES_ORIGINAUX.to_owned(),
            self.mois.clone(),
            self.fichier_d_origine(),
        ]
    }

    /// Le document, relatif à la racine : `[.originaux, mois, fichier]`.
    pub fn document(&self) -> [String; 3] {
        [
            DOSSIER_DES_ORIGINAUX.to_owned(),
            self.mois.clone(),
            format!("{}.json", self.nom),
        ]
    }

    /// Le texte lu dans l'image d'origine, relatif à la racine : `[.originaux, mois, fichier]`.
    /// Il est à l'écart avec elle : il dit aussi ce que les masques cachent.
    pub fn texte(&self) -> [String; 3] {
        [
            DOSSIER_DES_ORIGINAUX.to_owned(),
            self.mois.clone(),
            format!("{}.txt", self.nom),
        ]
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

fn sans_extension<'a>(fichier: &'a str, extension: &str) -> Option<&'a str> {
    let coupure = fichier.len().checked_sub(extension.len())?;
    let (nom, fin) = (fichier.get(..coupure)?, fichier.get(coupure..)?);
    (fin.eq_ignore_ascii_case(extension) && !nom.is_empty() && !nom.starts_with('.')).then_some(nom)
}

/// `AAAA-MM`, le mois entre 01 et 12.
fn est_un_mois(dossier: &str) -> bool {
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

    #[test]
    fn une_capture_se_range_au_mois_sous_sa_date_et_son_application() {
        let e = Emplacement::nouveau(quand(), Some("Safari"), 1);
        assert_eq!(e.nom(), "2026-11-19 14.02.11 Safari");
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
        let [mois, fichier] = e.image_visible();
        assert_eq!(
            Emplacement::de_l_image_visible(&mois, &fichier),
            Some(e.clone())
        );
        let [originaux, mois, fichier] = e.document();
        assert_eq!(
            Emplacement::du_document(&originaux, &mois, &fichier),
            Some(e.clone())
        );
        assert_eq!(
            Emplacement::de_l_image_visible("2026-11", "2026-11-19 14.02.11 Safari.PNG"),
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
        let [originaux, mois, fichier] = e.texte();
        assert_eq!(
            Emplacement::du_texte(&originaux, &mois, &fichier),
            Some(e.clone())
        );
        // Le texte n'est ni un document, ni une image : rien ne le prend pour une capture.
        assert_eq!(Emplacement::du_document(&originaux, &mois, &fichier), None);
        assert_eq!(Emplacement::de_l_image_visible(&mois, &fichier), None);
        assert_eq!(Emplacement::du_texte("2026-11", "x", "a.txt"), None);
        assert_eq!(
            Emplacement::du_texte(".originaux", "2026-11", "a.json"),
            None
        );
        assert_eq!(
            Emplacement::du_texte(".originaux", "2026-11", ".a.txt.12.provisoire"),
            None
        );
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
        assert_eq!(
            Emplacement::de_l_image_visible("Bureau", "capture.png"),
            None
        );
        assert_eq!(
            Emplacement::de_l_image_visible("2026-13", "capture.png"),
            None
        );
        assert_eq!(
            Emplacement::de_l_image_visible("2026-1", "capture.png"),
            None
        );
        assert_eq!(
            Emplacement::de_l_image_visible("2026-11", "capture.json"),
            None
        );
        assert_eq!(Emplacement::de_l_image_visible("2026-11", ".png"), None);
        assert_eq!(
            Emplacement::de_l_image_visible("2026-11", ".cache.png"),
            None
        );
        assert_eq!(
            Emplacement::du_document("originaux", "2026-11", "a.json"),
            None
        );
        assert_eq!(
            Emplacement::du_document(".originaux", "2026-11", "a.png"),
            None
        );
        assert_eq!(
            Emplacement::du_document(".originaux", "11-2026", "a.json"),
            None
        );
    }
}
