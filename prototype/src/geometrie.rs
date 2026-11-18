//! Ce qui ne dépend d'aucun système : c'est la seule partie du prototype qui se vérifie
//! sur la machine de développement, et elle porte les deux erreurs les plus sournoises —
//! une zone découpée à côté de ce qu'on a sélectionné, et une image aux lignes décalées ou
//! aux couleurs échangées parce qu'on a mal lu le tampon que rend le système.

use serde::Serialize;

/// Une image en RVBA, 8 bits par composante, lignes contiguës.
#[derive(Clone, Debug, PartialEq)]
pub struct ImageRvba {
    pub largeur: u32,
    pub hauteur: u32,
    pub octets: Vec<u8>,
}

impl ImageRvba {
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = (y as usize * self.largeur as usize + x as usize) * 4;
        [self.octets[i], self.octets[i + 1], self.octets[i + 2], self.octets[i + 3]]
    }
}

/// Un rectangle en pixels physiques de l'image capturée.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct RectPx {
    pub x: u32,
    pub y: u32,
    pub largeur: u32,
    pub hauteur: u32,
}

/// Traduit une sélection tracée à l'écran en rectangle de l'image capturée.
///
/// `selection` est `[x0, y0, x1, y1]` en points de la vue, dans n'importe quel ordre ;
/// `vue` est la taille de la vue en points ; `image` celle de l'image en pixels.
///
/// Le rapport pixels par point est **déduit des deux tailles**, pas lu dans la densité
/// annoncée par la fenêtre : c'est ce qui reste juste si la boîte à outils et le système ne
/// s'accordent pas sur la densité d'un écran, cas précis que le prototype doit éprouver.
pub fn selection_en_pixels(selection: [f32; 4], vue: [f32; 2], image: [u32; 2]) -> Option<RectPx> {
    if vue[0] <= 0.0 || vue[1] <= 0.0 || image[0] == 0 || image[1] == 0 {
        return None;
    }
    let (ex, ey) = (image[0] as f32 / vue[0], image[1] as f32 / vue[1]);
    let borne = |v: f32, echelle: f32, max: u32| -> u32 {
        (v * echelle).round().clamp(0.0, max as f32) as u32
    };
    let x0 = borne(selection[0].min(selection[2]), ex, image[0]);
    let x1 = borne(selection[0].max(selection[2]), ex, image[0]);
    let y0 = borne(selection[1].min(selection[3]), ey, image[1]);
    let y1 = borne(selection[1].max(selection[3]), ey, image[1]);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some(RectPx { x: x0, y: y0, largeur: x1 - x0, hauteur: y1 - y0 })
}

/// Découpe un rectangle de l'image. Le rectangle doit tenir dans l'image.
pub fn rogner(image: &ImageRvba, zone: RectPx) -> Result<ImageRvba, String> {
    if zone.largeur == 0 || zone.hauteur == 0 {
        return Err("zone vide".into());
    }
    if zone.x + zone.largeur > image.largeur || zone.y + zone.hauteur > image.hauteur {
        return Err(format!(
            "zone {zone:?} hors de l'image {}×{}",
            image.largeur, image.hauteur
        ));
    }
    let ligne = zone.largeur as usize * 4;
    let mut octets = Vec::with_capacity(ligne * zone.hauteur as usize);
    for y in zone.y..zone.y + zone.hauteur {
        let debut = (y as usize * image.largeur as usize + zone.x as usize) * 4;
        octets.extend_from_slice(&image.octets[debut..debut + ligne]);
    }
    Ok(ImageRvba { largeur: zone.largeur, hauteur: zone.hauteur, octets })
}

/// L'ordre des quatre composantes d'un pixel de 32 bits, tel qu'il est en mémoire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ordre {
    Rvba,
    Bvra,
    Arvb,
    Abvr,
}

impl Ordre {
    /// Déduit l'ordre en mémoire de ce que le système annonce : la place de l'alpha dans le
    /// mot de 32 bits, et le sens dans lequel ce mot est écrit.
    ///
    /// Un mot « alpha, rouge, vert, bleu » écrit à l'envers donne en mémoire bleu, vert,
    /// rouge, alpha : c'est le format courant des captures d'écran, et la raison pour
    /// laquelle le rouge et le bleu s'échangent quand on l'oublie.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))] // seul macOS le demande
    pub fn depuis(alpha_en_premier: bool, mot_inverse: bool) -> Self {
        match (alpha_en_premier, mot_inverse) {
            (false, false) => Ordre::Rvba,
            (true, false) => Ordre::Arvb,
            (true, true) => Ordre::Bvra,
            (false, true) => Ordre::Abvr,
        }
    }

    /// Position en mémoire du rouge, du vert et du bleu.
    fn positions(self) -> [usize; 3] {
        match self {
            Ordre::Rvba => [0, 1, 2],
            Ordre::Bvra => [2, 1, 0],
            Ordre::Arvb => [1, 2, 3],
            Ordre::Abvr => [3, 2, 1],
        }
    }
}

/// Convertit un tampon de pixels de 32 bits dont les lignes font `pas` octets — donc avec
/// un éventuel remplissage en fin de ligne — en RVBA contigu et opaque.
///
/// Le remplissage est ce qui se rate en silence : un écran de 1366 pixels de large donne des
/// lignes de 5464 octets que le système arrondit volontiers à 5504. Lire le tampon comme
/// s'il était contigu décale alors chaque ligne un peu plus que la précédente, et l'image
/// sort penchée, sans erreur.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))] // seul macOS rend un tampon brut
pub fn en_rvba(octets: &[u8], largeur: u32, hauteur: u32, pas: usize, ordre: Ordre) -> Result<Vec<u8>, String> {
    let (l, h) = (largeur as usize, hauteur as usize);
    if l == 0 || h == 0 {
        return Err("image vide".into());
    }
    if pas < l * 4 {
        return Err(format!("pas de ligne {pas} inférieur à la largeur utile {}", l * 4));
    }
    let requis = pas * (h - 1) + l * 4;
    if octets.len() < requis {
        return Err(format!("tampon de {} octets, {requis} attendus", octets.len()));
    }
    let [r, v, b] = ordre.positions();
    let mut sortie = Vec::with_capacity(l * h * 4);
    for y in 0..h {
        let ligne = &octets[y * pas..y * pas + l * 4];
        for p in ligne.as_chunks::<4>().0 {
            sortie.extend_from_slice(&[p[r], p[v], p[b], 255]);
        }
    }
    Ok(sortie)
}

/// Vrai si l'image n'a qu'une seule couleur, sur une grille d'échantillons.
///
/// Une capture refusée par le système revient souvent comme une image unie plutôt que
/// comme une erreur : c'est le seul signe mesurable qu'on en ait.
pub fn est_unie(image: &ImageRvba) -> bool {
    if image.largeur == 0 || image.hauteur == 0 {
        return true;
    }
    let reference = image.pixel(0, 0);
    const N: u32 = 48;
    for j in 0..N {
        for i in 0..N {
            let x = (i * (image.largeur - 1)) / (N - 1);
            let y = (j * (image.hauteur - 1)) / (N - 1);
            if image.pixel(x, y) != reference {
                return false;
            }
        }
    }
    true
}

/// Réduit une image pour qu'elle tienne dans un carré de `cote` pixels, au plus proche
/// voisin. Sert à la vignette et à l'image de glisser-déposer, pas à l'export.
pub fn reduire(image: &ImageRvba, cote: u32) -> ImageRvba {
    let plus_grand = image.largeur.max(image.hauteur);
    if plus_grand <= cote || cote == 0 {
        return image.clone();
    }
    let largeur = (image.largeur as u64 * cote as u64 / plus_grand as u64).max(1) as u32;
    let hauteur = (image.hauteur as u64 * cote as u64 / plus_grand as u64).max(1) as u32;
    let mut octets = Vec::with_capacity(largeur as usize * hauteur as usize * 4);
    for y in 0..hauteur {
        let sy = (y as u64 * image.hauteur as u64 / hauteur as u64) as u32;
        for x in 0..largeur {
            let sx = (x as u64 * image.largeur as u64 / largeur as u64) as u32;
            octets.extend_from_slice(&image.pixel(sx, sy));
        }
    }
    ImageRvba { largeur, hauteur, octets }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une image où chaque pixel dit où il est : rouge = x, vert = y.
    fn reperee(largeur: u32, hauteur: u32) -> ImageRvba {
        let mut octets = Vec::new();
        for y in 0..hauteur {
            for x in 0..largeur {
                octets.extend_from_slice(&[x as u8, y as u8, 7, 255]);
            }
        }
        ImageRvba { largeur, hauteur, octets }
    }

    #[test]
    fn selection_a_densite_1_garde_les_coordonnees() {
        let r = selection_en_pixels([10.0, 20.0, 110.0, 70.0], [1920.0, 1080.0], [1920, 1080]);
        assert_eq!(r, Some(RectPx { x: 10, y: 20, largeur: 100, hauteur: 50 }));
    }

    #[test]
    fn selection_a_densite_2_double_les_coordonnees() {
        // Vue de 1280×720 points sur une image de 2560×1440 pixels.
        let r = selection_en_pixels([10.0, 20.0, 110.0, 70.0], [1280.0, 720.0], [2560, 1440]);
        assert_eq!(r, Some(RectPx { x: 20, y: 40, largeur: 200, hauteur: 100 }));
    }

    #[test]
    fn selection_a_densite_fractionnaire() {
        // Windows à 150 % : 1707×960 points environ pour 2560×1440 pixels.
        let vue = [2560.0 / 1.5, 1440.0 / 1.5];
        let r = selection_en_pixels([100.0, 100.0, 300.0, 200.0], vue, [2560, 1440]);
        assert_eq!(r, Some(RectPx { x: 150, y: 150, largeur: 300, hauteur: 150 }));
    }

    #[test]
    fn selection_tracee_a_l_envers() {
        let droit = selection_en_pixels([10.0, 20.0, 110.0, 70.0], [800.0, 600.0], [800, 600]);
        let envers = selection_en_pixels([110.0, 70.0, 10.0, 20.0], [800.0, 600.0], [800, 600]);
        assert_eq!(droit, envers);
    }

    #[test]
    fn selection_qui_deborde_est_bornee_a_l_image() {
        let r = selection_en_pixels([-50.0, -50.0, 9000.0, 9000.0], [800.0, 600.0], [1600, 1200]);
        assert_eq!(r, Some(RectPx { x: 0, y: 0, largeur: 1600, hauteur: 1200 }));
    }

    #[test]
    fn selection_vide_ne_donne_rien() {
        assert_eq!(selection_en_pixels([10.0, 10.0, 10.0, 80.0], [800.0, 600.0], [800, 600]), None);
        assert_eq!(selection_en_pixels([10.0, 10.0, 80.0, 10.2], [800.0, 600.0], [800, 600]), None);
        assert_eq!(selection_en_pixels([0.0, 0.0, 10.0, 10.0], [0.0, 600.0], [800, 600]), None);
    }

    #[test]
    fn rogner_rend_les_pixels_de_la_zone_et_pas_ceux_d_a_cote() {
        let image = reperee(40, 30);
        let zone = RectPx { x: 5, y: 7, largeur: 3, hauteur: 2 };
        let r = rogner(&image, zone).unwrap();
        assert_eq!((r.largeur, r.hauteur), (3, 2));
        assert_eq!(r.pixel(0, 0), [5, 7, 7, 255]);
        assert_eq!(r.pixel(2, 0), [7, 7, 7, 255]);
        assert_eq!(r.pixel(0, 1), [5, 8, 7, 255]);
        assert_eq!(r.pixel(2, 1), [7, 8, 7, 255]);
    }

    #[test]
    fn rogner_refuse_une_zone_qui_sort() {
        let image = reperee(40, 30);
        assert!(rogner(&image, RectPx { x: 38, y: 0, largeur: 3, hauteur: 1 }).is_err());
        assert!(rogner(&image, RectPx { x: 0, y: 29, largeur: 1, hauteur: 2 }).is_err());
        assert!(rogner(&image, RectPx { x: 0, y: 0, largeur: 0, hauteur: 1 }).is_err());
    }

    #[test]
    fn chaque_ordre_de_composantes_rend_le_meme_pixel() {
        // Le même pixel — rouge 1, vert 2, bleu 3, alpha 9 — dans les quatre ordres.
        let attendu = vec![1, 2, 3, 255];
        assert_eq!(en_rvba(&[1, 2, 3, 9], 1, 1, 4, Ordre::Rvba).unwrap(), attendu);
        assert_eq!(en_rvba(&[3, 2, 1, 9], 1, 1, 4, Ordre::Bvra).unwrap(), attendu);
        assert_eq!(en_rvba(&[9, 1, 2, 3], 1, 1, 4, Ordre::Arvb).unwrap(), attendu);
        assert_eq!(en_rvba(&[9, 3, 2, 1], 1, 1, 4, Ordre::Abvr).unwrap(), attendu);
    }

    #[test]
    fn l_ordre_se_deduit_de_la_place_de_l_alpha_et_du_sens_du_mot() {
        assert_eq!(Ordre::depuis(false, false), Ordre::Rvba);
        assert_eq!(Ordre::depuis(true, false), Ordre::Arvb);
        // Le cas des captures d'écran : alpha en tête du mot, mot écrit à l'envers.
        assert_eq!(Ordre::depuis(true, true), Ordre::Bvra);
        assert_eq!(Ordre::depuis(false, true), Ordre::Abvr);
    }

    #[test]
    fn la_conversion_saute_le_remplissage_de_fin_de_ligne() {
        // Image de 1×3, lignes de 12 octets : 4 utiles, 8 de remplissage à 0xEE.
        let mut tampon = Vec::new();
        for y in 0..3u8 {
            tampon.extend_from_slice(&[10 + y, 20 + y, 30 + y, 0]);
            tampon.extend_from_slice(&[0xEE; 8]);
        }
        let rvba = en_rvba(&tampon, 1, 3, 12, Ordre::Bvra).unwrap();
        assert_eq!(rvba, vec![30, 20, 10, 255, 31, 21, 11, 255, 32, 22, 12, 255]);
    }

    #[test]
    fn la_conversion_accepte_une_derniere_ligne_sans_remplissage() {
        // Le système ne fournit pas toujours le remplissage de la dernière ligne.
        let tampon = [1, 2, 3, 0, 0xEE, 0xEE, 0xEE, 0xEE, 4, 5, 6, 0];
        let rvba = en_rvba(&tampon, 1, 2, 8, Ordre::Bvra).unwrap();
        assert_eq!(rvba, vec![3, 2, 1, 255, 6, 5, 4, 255]);
    }

    #[test]
    fn la_conversion_refuse_un_tampon_trop_court_ou_un_pas_trop_petit() {
        assert!(en_rvba(&[0; 7], 2, 1, 8, Ordre::Bvra).is_err());
        assert!(en_rvba(&[0; 16], 2, 2, 4, Ordre::Bvra).is_err());
        assert!(en_rvba(&[], 0, 0, 0, Ordre::Bvra).is_err());
    }

    #[test]
    fn une_image_d_une_seule_couleur_est_unie() {
        let image = ImageRvba { largeur: 64, hauteur: 64, octets: [40, 40, 40, 255].repeat(64 * 64) };
        assert!(est_unie(&image));
    }

    #[test]
    fn un_seul_pixel_different_au_coin_oppose_suffit() {
        let mut image = ImageRvba { largeur: 64, hauteur: 64, octets: [40, 40, 40, 255].repeat(64 * 64) };
        let dernier = image.octets.len() - 4;
        image.octets[dernier] = 41;
        assert!(!est_unie(&image));
    }

    #[test]
    fn reduire_garde_le_rapport_et_ne_grandit_jamais() {
        let image = reperee(200, 100);
        let r = reduire(&image, 50);
        assert_eq!((r.largeur, r.hauteur), (50, 25));
        assert_eq!(r.octets.len(), 50 * 25 * 4);
        assert_eq!(reduire(&image, 400), image);
    }
}
