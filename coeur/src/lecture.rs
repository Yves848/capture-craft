//! La lecture d'une zone de l'écran : son texte, que reconnaît le moteur du système, et ses
//! codes QR, que lit le cœur (issue #35, ADR 0039).
//!
//! Le moteur du système — Vision sous macOS, `Windows.Media.Ocr` sous Windows — rend des
//! lignes et leur place dans l'image, chacun dans l'ordre qu'il veut. Le cœur les range en
//! rangées, de haut en bas puis de gauche à droite, et écrit le texte des deux façons : avec
//! ses sauts de ligne, ou sur une seule ligne. Les deux moteurs passent par le même
//! rangement : un même écran donne la même forme de texte sur les deux systèmes, et le
//! rangement s'éprouve ici, sans eux.
//!
//! Les codes QR se lisent dans le cœur, par `rqrr`, sur les trois systèmes : aucun moteur du
//! système n'en lit sous Windows, et deux lecteurs donneraient deux résultats.
//!
//! Avant le moteur, le cœur rogne le fond uni autour du texte ([`cadre_du_texte`]) : Vision
//! perd un texte court au milieu d'une grande zone vide — mesuré sur macOS 27 : « un petit
//! texte », 14 px, se lit dans 400 × 100 pixels, sort en charabia dans 800 × 500 et ne sort
//! pas du tout dans 1600 × 1000 ; rogné, il se lit dans les trois.

use std::collections::HashMap;

use crate::{ImageRvba, RectPx};

/// Une ligne de texte reconnue par le moteur du système, et sa place dans l'image.
#[derive(Clone, Debug, PartialEq)]
pub struct LigneLue {
    pub texte: String,
    /// Le coin haut-gauche, la largeur et la hauteur, en pixels de l'image lue.
    pub cadre: [f32; 4],
    /// Ses mots, de gauche à droite, chacun avec son cadre : le masquage assisté masque des
    /// mots entiers (issue #62, ADR 0049). Vide quand le moteur ne les a pas rendus — la
    /// ligne entière compte alors pour un mot. Le texte rangé ne s'en sert pas.
    pub mots: Vec<MotLu>,
}

/// Un mot d'une [`LigneLue`] : ce que le moteur sépare d'une espace, et son cadre, en pixels
/// de l'image lue.
#[derive(Clone, Debug, PartialEq)]
pub struct MotLu {
    /// Indice fourni par le moteur, ramené à 0..=100. Vision note le
    /// candidat de la ligne. Windows.Media.Ocr ne donne pas cette mesure.
    pub confiance: Option<u8>,
    pub texte: String,
    pub cadre: [f32; 4],
}

/// Le texte d'une zone, rangé : une chaîne par rangée de l'écran, de haut en bas.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TexteReconnu {
    rangees: Vec<String>,
}

impl TexteReconnu {
    /// Range les lignes du moteur ([`en_ordre_de_lecture`]) ; celles d'une même rangée se
    /// joignent d'une espace. Une ligne vide ne compte pas.
    ///
    /// Un texte en colonnes se lit donc rangée par rangée, d'une colonne à l'autre : c'est la
    /// lecture d'un tableau, pas celle d'une page de journal.
    pub fn ranger(lignes: impl IntoIterator<Item = LigneLue>) -> TexteReconnu {
        let lignes = lignes
            .into_iter()
            .map(|l| (l.cadre, l.texte.trim().to_owned()))
            .filter(|(_, texte)| !texte.is_empty());
        let rangees = en_ordre_de_lecture(lignes);
        TexteReconnu {
            rangees: rangees.into_iter().map(|r| r.join(" ")).collect(),
        }
    }

    pub fn est_vide(&self) -> bool {
        self.rangees.is_empty()
    }

    /// Le nombre de rangées : de lignes, avec les sauts de ligne.
    pub fn rangees(&self) -> usize {
        self.rangees.len()
    }

    /// Le texte avec ses sauts de ligne — une rangée par ligne —, ou sur une seule ligne, les
    /// rangées jointes d'une espace. Un trait d'union en fin de rangée reste tel quel : le
    /// retirer recollerait un mot coupé, mais casserait aussi `e-` suivi de `mail`, ou une
    /// option en fin de ligne de commande.
    pub fn ecrire(&self, sauts_de_ligne: bool) -> String {
        self.rangees.join(if sauts_de_ligne { "\n" } else { " " })
    }
}

/// Range des éléments posés sur l'image — `[x, y, largeur, hauteur]` — en rangées : ceux qui
/// partagent au moins la moitié de la hauteur du plus petit sont sur la même, lus de gauche
/// à droite ; les rangées vont de haut en bas.
pub(crate) fn en_ordre_de_lecture<T>(
    elements: impl IntoIterator<Item = ([f32; 4], T)>,
) -> Vec<Vec<T>> {
    let mut elements: Vec<([f32; 4], T)> = elements.into_iter().collect();
    elements.sort_by(|(a, _), (b, _)| a[1].total_cmp(&b[1]).then(a[0].total_cmp(&b[0])));
    // Chaque rangée garde la bande de son premier élément : la comparer à une bande qui
    // grandit ferait glisser, de proche en proche, un texte un peu penché sur une seule
    // rangée.
    let mut rangees: Vec<([f32; 2], Vec<([f32; 4], T)>)> = Vec::new();
    for (cadre, element) in elements {
        let bande = [cadre[1], cadre[1] + cadre[3].max(0.0)];
        match rangees
            .iter_mut()
            .rev()
            .find(|(b, _)| meme_rangee(*b, bande))
        {
            Some((_, membres)) => membres.push((cadre, element)),
            None => rangees.push((bande, vec![(cadre, element)])),
        }
    }
    rangees
        .into_iter()
        .map(|(_, mut membres)| {
            membres.sort_by(|(a, _), (b, _)| a[0].total_cmp(&b[0]));
            membres.into_iter().map(|(_, e)| e).collect()
        })
        .collect()
}

/// Deux bandes verticales sont-elles sur la même rangée ? Elles le sont si elles se
/// recouvrent sur la moitié au moins de la plus basse des deux.
fn meme_rangee(a: [f32; 2], b: [f32; 2]) -> bool {
    let recouvrement = a[1].min(b[1]) - a[0].max(b[0]);
    let plus_petite = (a[1] - a[0]).min(b[1] - b[0]);
    recouvrement > 0.0 && recouvrement >= plus_petite * 0.5
}

/// La marge ajoutée autour de l'image avant d'y chercher des codes, en pixels : une zone
/// tracée au ras d'un code coupe la marge claire qui l'entoure, sans laquelle un petit code
/// ne se trouve pas — mesuré : au ras, des modules d'un pixel ne se lisent qu'avec elle.
///
/// Elle prend la couleur la plus claire du bord de l'image, pas le blanc : `rqrr` seuille
/// chaque pixel contre la moyenne de ses voisins, et un blanc pur contre des modules clairs
/// gris les fait passer pour sombres. Mesuré sur des codes au ras, modules de 1 à 8 pixels :
/// une marge blanche ratait tous les gris et tous les clairs sur sombre, que la couleur du
/// bord lit tous.
const MARGE_DES_CODES: u32 = 24;

/// Les codes QR de l'image, dans l'ordre de lecture — de haut en bas, puis de gauche à
/// droite —, chacun avec son contenu tel qu'il est écrit. Un code clair sur fond sombre se
/// lit aussi. Un code abîmé, ou qui ne se décode pas, est ignoré : un code QR porte de quoi
/// se vérifier, et le cœur ne rend jamais un contenu à moitié lu.
pub fn lire_les_codes_qr(image: &ImageRvba) -> Vec<String> {
    let codes = chercher_les_codes(image, false);
    if !codes.is_empty() {
        return codes;
    }
    chercher_les_codes(image, true)
}

fn chercher_les_codes(image: &ImageRvba, inverse: bool) -> Vec<String> {
    let (largeur, hauteur) = (image.largeur(), image.hauteur());
    let marge = MARGE_DES_CODES;
    let gris = |x: u32, y: u32| {
        let gris = gris_sur_blanc(image.pixel(x, y));
        if inverse { 255 - gris } else { gris }
    };
    // Le clair du code, dans les couleurs de cette passe : le plus clair du bord.
    let mut clair = 0;
    for x in 0..largeur {
        clair = clair.max(gris(x, 0)).max(gris(x, hauteur - 1));
    }
    for y in 0..hauteur {
        clair = clair.max(gris(0, y)).max(gris(largeur - 1, y));
    }
    let mut preparee = rqrr::PreparedImage::prepare_from_greyscale(
        (largeur + 2 * marge) as usize,
        (hauteur + 2 * marge) as usize,
        |x, y| {
            let (x, y) = (x as u32, y as u32);
            if x < marge || y < marge || x >= largeur + marge || y >= hauteur + marge {
                return clair;
            }
            gris(x - marge, y - marge)
        },
    );
    let lus = preparee.detect_grids().into_iter().filter_map(|grille| {
        let mut octets = Vec::new();
        grille.decode_to(&mut octets).ok()?;
        let (xs, ys) = (grille.bounds.map(|p| p.x), grille.bounds.map(|p| p.y));
        let (x, y) = (*xs.iter().min()?, *ys.iter().min()?);
        let cadre = [
            x as f32,
            y as f32,
            (*xs.iter().max()? - x) as f32,
            (*ys.iter().max()? - y) as f32,
        ];
        Some((cadre, en_texte(octets)))
    });
    en_ordre_de_lecture(lus).into_iter().flatten().collect()
}

/// La marge laissée autour du texte qu'on rogne, en pixels : Vision lit de même avec 4 ou
/// 40.
const MARGE_DU_TEXTE: u32 = 16;

/// L'écart au fond, en somme des trois composantes, au-delà duquel un pixel est du contenu :
/// l'anticrénelage d'un texte reste dans le cadre de ses lettres, et un fond presque uni —
/// une ombre, un dégradé léger — reste du fond.
const ECART_AU_FOND: u32 = 48;

/// Ce que le moteur du texte doit lire de `image` : son contenu, sans le fond uni qui
/// l'entoure, et une marge de [`MARGE_DU_TEXTE`]. Le fond est la couleur la plus fréquente
/// sur le bord de l'image ; une bande d'une autre couleur sur le bord — une barre d'outils —
/// est du contenu, et reste. `None` quand il n'y a rien à rogner : une image unie, ou un
/// contenu qui touche les bords.
pub fn cadre_du_texte(image: &ImageRvba) -> Option<RectPx> {
    let (largeur, hauteur) = (image.largeur(), image.hauteur());
    let pixel = |x: u32, y: u32| {
        let i = ((y * largeur + x) * 4) as usize;
        let o = image.octets();
        sur_blanc([o[i], o[i + 1], o[i + 2], o[i + 3]])
    };
    let mut bord: HashMap<[u8; 3], usize> = HashMap::new();
    for x in 0..largeur {
        *bord.entry(pixel(x, 0)).or_default() += 1;
        *bord.entry(pixel(x, hauteur - 1)).or_default() += 1;
    }
    for y in 0..hauteur {
        *bord.entry(pixel(0, y)).or_default() += 1;
        *bord.entry(pixel(largeur - 1, y)).or_default() += 1;
    }
    // À égalité, la plus claire : le choix ne dépend pas de l'ordre de la table.
    let fond = bord.into_iter().max_by_key(|(c, n)| (*n, *c))?.0;
    let ecart = |c: [u8; 3]| -> u32 { (0..3).map(|k| u32::from(c[k].abs_diff(fond[k]))).sum() };
    let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
    for y in 0..hauteur {
        for x in 0..largeur {
            if ecart(pixel(x, y)) > ECART_AU_FOND {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            }
        }
    }
    if x0 > x1 {
        return None;
    }
    let (x0, y0) = (
        x0.saturating_sub(MARGE_DU_TEXTE),
        y0.saturating_sub(MARGE_DU_TEXTE),
    );
    let x1 = (x1 + 1 + MARGE_DU_TEXTE).min(largeur);
    let y1 = (y1 + 1 + MARGE_DU_TEXTE).min(hauteur);
    if (x0, y0, x1, y1) == (0, 0, largeur, hauteur) {
        return None;
    }
    Some(RectPx {
        x: x0,
        y: y0,
        largeur: x1 - x0,
        hauteur: y1 - y0,
    })
}

/// Un pixel posé sur du blanc, comme le montre l'écran : la couleur d'un coin transparent ne
/// compte pas.
fn sur_blanc([r, v, b, a]: [u8; 4]) -> [u8; 3] {
    let a = u32::from(a);
    let c = |x: u8| ((u32::from(x) * a + 255 * (255 - a)) / 255) as u8;
    [c(r), c(v), c(b)]
}

/// La luminance d'un pixel posé sur du blanc : une zone transparente — le coin d'une fenêtre
/// détourée — se lit comme la marge d'un code.
fn gris_sur_blanc([r, v, b, a]: [u8; 4]) -> u8 {
    let luminance = (299 * u32::from(r) + 587 * u32::from(v) + 114 * u32::from(b)) / 1000;
    let a = u32::from(a);
    ((luminance * a + 255 * (255 - a)) / 255) as u8
}

/// Le contenu d'un code : de l'UTF-8 s'il en est — ce qu'écrivent presque tous les
/// générateurs —, sinon du Latin-1, l'encodage que la norme donne par défaut au mode octet.
/// Jamais un caractère de remplacement : il rendrait plausible un contenu faux.
fn en_texte(octets: Vec<u8>) -> String {
    match String::from_utf8(octets) {
        Ok(texte) => texte,
        Err(e) => e.into_bytes().into_iter().map(char::from).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une image `largeur` × `hauteur` de la couleur `fond`, et ces rectangles `[x, y, l, h]`
    /// de la couleur `encre`.
    fn peinte(
        largeur: u32,
        hauteur: u32,
        fond: [u8; 4],
        encre: [u8; 4],
        rectangles: &[[u32; 4]],
    ) -> ImageRvba {
        let mut pixels = fond.repeat((largeur * hauteur) as usize);
        for [x, y, l, h] in rectangles {
            for yy in *y..y + h {
                for xx in *x..x + l {
                    let i = ((yy * largeur + xx) * 4) as usize;
                    pixels[i..i + 4].copy_from_slice(&encre);
                }
            }
        }
        ImageRvba::new(largeur, hauteur, pixels).unwrap()
    }

    const FOND_BLANC: [u8; 4] = [255, 255, 255, 255];
    const ENCRE_NOIRE: [u8; 4] = [0, 0, 0, 255];

    /// Le cas mesuré sur Vision : un texte court dans une grande zone vide se rogne, une marge
    /// autour.
    #[test]
    fn un_texte_court_dans_une_grande_zone_se_rogne() {
        let image = peinte(1600, 1000, FOND_BLANC, ENCRE_NOIRE, &[[40, 40, 90, 12]]);
        assert_eq!(
            cadre_du_texte(&image),
            Some(RectPx {
                x: 24,
                y: 24,
                largeur: 90 + 32,
                hauteur: 12 + 32
            })
        );
    }

    /// La marge s'arrête au bord de l'image.
    #[test]
    fn la_marge_s_arrete_au_bord() {
        let image = peinte(400, 300, FOND_BLANC, ENCRE_NOIRE, &[[5, 100, 50, 10]]);
        assert_eq!(
            cadre_du_texte(&image),
            Some(RectPx {
                x: 0,
                y: 84,
                largeur: 5 + 50 + 16,
                hauteur: 10 + 32
            })
        );
    }

    /// Un texte clair sur un fond sombre : le fond est la couleur du bord, pas le blanc.
    #[test]
    fn le_fond_est_la_couleur_du_bord() {
        let sombre = [30, 30, 46, 255];
        let image = peinte(
            800,
            500,
            sombre,
            [205, 214, 244, 255],
            &[[300, 200, 60, 14]],
        );
        assert_eq!(
            cadre_du_texte(&image),
            Some(RectPx {
                x: 284,
                y: 184,
                largeur: 60 + 32,
                hauteur: 14 + 32
            })
        );
    }

    /// Une bande d'une autre couleur sur le bord — une barre d'outils — est du contenu : elle
    /// reste, et le texte avec elle.
    #[test]
    fn une_bande_sur_le_bord_reste() {
        let mut image = peinte(
            800,
            500,
            FOND_BLANC,
            [200, 200, 210, 255],
            &[[0, 0, 800, 40]],
        );
        let encre = peinte(800, 500, FOND_BLANC, ENCRE_NOIRE, &[[300, 300, 60, 14]]);
        let mut pixels = image.octets().to_vec();
        for (i, p) in encre.octets().chunks_exact(4).enumerate() {
            if p == ENCRE_NOIRE {
                pixels[i * 4..i * 4 + 4].copy_from_slice(&ENCRE_NOIRE);
            }
        }
        image = ImageRvba::new(800, 500, pixels).unwrap();
        let cadre = cadre_du_texte(&image).unwrap();
        assert_eq!((cadre.x, cadre.y), (0, 0));
        assert_eq!(cadre.hauteur, 314 + 16);
        assert_eq!(cadre.largeur, 800);
    }

    /// Rien à rogner : une image unie, un contenu qui touche les bords, un fond presque uni.
    #[test]
    fn rien_a_rogner() {
        assert_eq!(
            cadre_du_texte(&peinte(300, 200, FOND_BLANC, ENCRE_NOIRE, &[])),
            None
        );
        assert_eq!(
            cadre_du_texte(&peinte(
                300,
                200,
                FOND_BLANC,
                ENCRE_NOIRE,
                &[[2, 2, 296, 196]]
            )),
            None
        );
        let ombre = peinte(
            300,
            200,
            FOND_BLANC,
            [240, 240, 240, 255],
            &[[100, 50, 80, 40]],
        );
        assert_eq!(cadre_du_texte(&ombre), None);
    }

    /// Un coin transparent — une fenêtre détourée — est du blanc, comme à l'écran.
    #[test]
    fn un_coin_transparent_est_du_blanc() {
        let image = peinte(400, 300, FOND_BLANC, [0, 0, 0, 0], &[[0, 0, 20, 20]]);
        assert_eq!(cadre_du_texte(&image), None);
    }

    fn ligne(texte: &str, x: f32, y: f32, l: f32, h: f32) -> LigneLue {
        LigneLue {
            texte: texte.into(),
            cadre: [x, y, l, h],
            mots: Vec::new(),
        }
    }

    #[test]
    fn les_lignes_se_rangent_de_haut_en_bas_quel_que_soit_l_ordre_du_moteur() {
        let texte = TexteReconnu::ranger([
            ligne("troisième", 10.0, 80.0, 120.0, 16.0),
            ligne("première", 10.0, 10.0, 120.0, 16.0),
            ligne("deuxième", 10.0, 45.0, 120.0, 16.0),
        ]);
        assert_eq!(texte.ecrire(true), "première\ndeuxième\ntroisième");
        assert_eq!(texte.ecrire(false), "première deuxième troisième");
        assert_eq!(texte.rangees(), 3);
    }

    /// Vision rend parfois une rangée en morceaux — les cellules d'un tableau, un libellé et
    /// sa valeur : ils se rejoignent, de gauche à droite.
    #[test]
    fn les_morceaux_d_une_rangee_se_rejoignent_de_gauche_a_droite() {
        // Chaque valeur un pixel plus haut que son libellé, comme Vision en rend : rangée de
        // haut en bas seulement, elle passerait devant.
        let texte = TexteReconnu::ranger([
            ligne("192.168.50.10", 200.0, 9.0, 110.0, 15.0),
            ligne("Adresse", 10.0, 10.0, 70.0, 16.0),
            ligne("Masque", 10.0, 40.0, 60.0, 16.0),
            ligne("255.255.255.0", 200.0, 39.0, 110.0, 15.0),
        ]);
        assert_eq!(
            texte.ecrire(true),
            "Adresse 192.168.50.10\nMasque 255.255.255.0"
        );
    }

    /// Un titre haut et un petit texte posés sur la même ligne de base restent ensemble ;
    /// deux lignes serrées d'un paragraphe, qui se touchent à peine, restent deux.
    #[test]
    fn la_rangee_se_juge_sur_la_plus_petite_des_deux_hauteurs() {
        let texte = TexteReconnu::ranger([
            ligne("Titre", 10.0, 0.0, 80.0, 40.0),
            ligne("(brouillon)", 100.0, 22.0, 60.0, 14.0),
            ligne("ligne un", 10.0, 50.0, 80.0, 16.0),
            ligne("ligne deux", 10.0, 64.0, 80.0, 16.0),
        ]);
        assert_eq!(
            texte.ecrire(true),
            "Titre (brouillon)\nligne un\nligne deux"
        );
    }

    /// Un texte un peu penché : chaque ligne recouvre à moitié la suivante, mais pas la
    /// première. Comparer à une bande qui grandirait les mettrait toutes sur une rangée.
    #[test]
    fn un_texte_penche_ne_se_replie_pas_sur_une_seule_rangee() {
        let texte = TexteReconnu::ranger([
            ligne("a", 0.0, 0.0, 10.0, 10.0),
            ligne("b", 20.0, 4.0, 10.0, 10.0),
            ligne("c", 40.0, 8.0, 10.0, 10.0),
        ]);
        assert_eq!(texte.ecrire(true), "a b\nc");
    }

    #[test]
    fn les_lignes_vides_ne_comptent_pas_et_les_espaces_autour_tombent() {
        let texte = TexteReconnu::ranger([
            ligne("  ", 0.0, 0.0, 10.0, 10.0),
            ligne(" mot ", 0.0, 30.0, 10.0, 10.0),
        ]);
        assert_eq!(texte.ecrire(true), "mot");
        assert!(TexteReconnu::ranger([ligne("", 0.0, 0.0, 1.0, 1.0)]).est_vide());
    }

    #[test]
    fn le_trait_d_union_en_fin_de_ligne_reste() {
        let texte = TexteReconnu::ranger([
            ligne("recon-", 0.0, 0.0, 10.0, 10.0),
            ligne("naissance", 0.0, 20.0, 10.0, 10.0),
        ]);
        assert_eq!(texte.ecrire(false), "recon- naissance");
    }

    /// Un code QR dessiné en noir sur blanc, `module` pixels par module, entouré de
    /// `marge` modules de blanc, posé en (`x`, `y`) dans une image de `taille` pixels.
    fn poser_un_code(
        pixels: &mut [u8],
        taille: [u32; 2],
        contenu: &[u8],
        module: u32,
        marge: u32,
        coin: [u32; 2],
        couleurs: ([u8; 3], [u8; 3]),
    ) {
        let code = qrcode::QrCode::new(contenu).unwrap();
        let cote = code.width() as u32;
        let modules = code.to_colors();
        let (fonce, clair) = couleurs;
        for my in 0..cote + 2 * marge {
            for mx in 0..cote + 2 * marge {
                let dedans = mx >= marge && my >= marge && mx < cote + marge && my < cote + marge;
                let sombre = dedans
                    && modules[((my - marge) * cote + (mx - marge)) as usize]
                        == qrcode::Color::Dark;
                let couleur = if sombre { fonce } else { clair };
                for dy in 0..module {
                    for dx in 0..module {
                        let x = coin[0] + mx * module + dx;
                        let y = coin[1] + my * module + dy;
                        if x < taille[0] && y < taille[1] {
                            let i = ((y * taille[0] + x) * 4) as usize;
                            pixels[i..i + 4]
                                .copy_from_slice(&[couleur[0], couleur[1], couleur[2], 255]);
                        }
                    }
                }
            }
        }
    }

    fn image_unie(taille: [u32; 2], couleur: [u8; 3]) -> Vec<u8> {
        [couleur[0], couleur[1], couleur[2], 255].repeat((taille[0] * taille[1]) as usize)
    }

    const NOIR: [u8; 3] = [0, 0, 0];
    const BLANC: [u8; 3] = [255, 255, 255];

    #[test]
    fn un_code_qr_se_lit() {
        let taille = [300, 300];
        let mut pixels = image_unie(taille, [230, 235, 240]);
        let adresse = b"https://gitlab.yg-devworks.com/yves/capture-craft/-/issues/35";
        poser_un_code(&mut pixels, taille, adresse, 4, 4, [40, 40], (NOIR, BLANC));
        let image = ImageRvba::new(taille[0], taille[1], pixels).unwrap();
        assert_eq!(
            lire_les_codes_qr(&image),
            vec![String::from_utf8(adresse.to_vec()).unwrap()]
        );
    }

    /// La zone tracée au ras du code, sans sa marge blanche : le cœur la rajoute.
    #[test]
    fn un_code_coupe_au_ras_de_ses_modules_se_lit() {
        // Les cas qui départagent : un petit code, que seule une marge fait lire ; un clair
        // sur sombre et un gris, que seule une marge de leur clair fait lire.
        for (module, fonce, clair) in [
            (1, NOIR, BLANC),
            (3, BLANC, NOIR),
            (3, [60, 60, 60], [200, 200, 200]),
        ] {
            let code = qrcode::QrCode::new(b"au ras").unwrap();
            let cote = code.width() as u32 * module;
            let taille = [cote, cote];
            let mut pixels = image_unie(taille, clair);
            poser_un_code(
                &mut pixels,
                taille,
                b"au ras",
                module,
                0,
                [0, 0],
                (fonce, clair),
            );
            let image = ImageRvba::new(taille[0], taille[1], pixels).unwrap();
            assert_eq!(
                lire_les_codes_qr(&image),
                vec!["au ras".to_owned()],
                "module {module}, {fonce:?} sur {clair:?}"
            );
        }
    }

    /// Un thème sombre : modules clairs sur fond sombre.
    #[test]
    fn un_code_clair_sur_fond_sombre_se_lit() {
        let taille = [220, 220];
        let mut pixels = image_unie(taille, [30, 30, 34]);
        poser_un_code(
            &mut pixels,
            taille,
            b"mode sombre",
            4,
            4,
            [20, 20],
            ([240, 240, 240], [30, 30, 34]),
        );
        let image = ImageRvba::new(taille[0], taille[1], pixels).unwrap();
        assert_eq!(lire_les_codes_qr(&image), vec!["mode sombre".to_owned()]);
    }

    #[test]
    fn plusieurs_codes_se_lisent_dans_l_ordre_de_lecture() {
        let taille = [520, 420];
        let mut pixels = image_unie(taille, BLANC);
        poser_un_code(&mut pixels, taille, b"bas", 3, 4, [20, 260], (NOIR, BLANC));
        poser_un_code(
            &mut pixels,
            taille,
            b"haut droite",
            3,
            4,
            [300, 10],
            (NOIR, BLANC),
        );
        poser_un_code(
            &mut pixels,
            taille,
            b"haut gauche",
            3,
            4,
            [20, 20],
            (NOIR, BLANC),
        );
        let image = ImageRvba::new(taille[0], taille[1], pixels).unwrap();
        assert_eq!(
            lire_les_codes_qr(&image),
            vec!["haut gauche", "haut droite", "bas"]
        );
    }

    #[test]
    fn une_image_sans_code_n_en_donne_aucun() {
        let taille = [200, 120];
        let mut pixels = image_unie(taille, BLANC);
        // Des carrés noirs qui ressemblent à des repères, sans code autour.
        for (x0, y0) in [(10, 10), (150, 10), (10, 70)] {
            for y in y0..y0 + 35 {
                for x in x0..x0 + 35 {
                    let i = ((y * taille[0] + x) * 4) as usize;
                    pixels[i..i + 3].copy_from_slice(&NOIR);
                }
            }
        }
        let image = ImageRvba::new(taille[0], taille[1], pixels).unwrap();
        assert!(lire_les_codes_qr(&image).is_empty());
    }

    #[test]
    fn un_contenu_qui_n_est_pas_de_l_utf8_se_lit_en_latin_1() {
        assert_eq!(en_texte(vec![b'c', 0xe9, b'!']), "cé!");
        assert_eq!(en_texte("déjà".as_bytes().to_vec()), "déjà");
    }

    #[test]
    fn un_pixel_transparent_se_lit_comme_du_blanc() {
        assert_eq!(gris_sur_blanc([0, 0, 0, 0]), 255);
        assert_eq!(gris_sur_blanc([0, 0, 0, 255]), 0);
        assert_eq!(gris_sur_blanc([255, 255, 255, 255]), 255);
    }
}
