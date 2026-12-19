//! Ce qui relie l'écran à l'image, sans dépendre d'aucun système : c'est la partie de la
//! capture qui se vérifie ici, et elle porte les erreurs les plus sournoises — une zone
//! découpée à côté de ce qu'on a sélectionné, une image aux lignes décalées ou aux couleurs
//! échangées parce qu'on a mal lu le tampon que rend le système, une provenance prise à la
//! mauvaise fenêtre.

use ccraft_coeur::{CoteDeLaVignette, Densite, ImageRvba, RectPx};

use super::Fenetre;
use crate::langue::tr;

/// Traduit une sélection tracée à l'écran en rectangle de l'image capturée.
///
/// `selection` est `[x0, y0, x1, y1]` en points de la vue, dans n'importe quel ordre ;
/// `vue` est la taille de la vue en points ; `image` celle de l'image en pixels.
///
/// Le rapport pixels par point est **déduit des deux tailles**, pas lu dans la densité
/// annoncée par la fenêtre : c'est ce qui reste juste si la boîte à outils et le système ne
/// s'accordent pas sur la densité d'un écran — sur deux écrans de densités différentes,
/// c'est ce désaccord qui décale la zone ou rend l'image floue.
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
    Some(RectPx {
        x: x0,
        y: y0,
        largeur: x1 - x0,
        hauteur: y1 - y0,
    })
}

/// Une zone tracée de `debut` vers `fin`, en pixels de l'image, à un rapport largeur sur
/// hauteur verrouillé — `[1, 1]` quand ⇧ est tenue, `[16, 9]`… quand la barre le fixe
/// (issue #59).
///
/// `debut` est l'ancre. La zone grandit jusqu'à contenir le pointeur, du côté où il va, et
/// rapetisse au même rapport plutôt que de passer le bord de l'image. La hauteur se déduit
/// de la largeur arrondie : un carré reste un carré au pixel près. `None` si elle n'a pas de
/// surface — un clic, pas un tracé.
pub fn zone_au_rapport(
    debut: [f32; 2],
    fin: [f32; 2],
    rapport: [u32; 2],
    image: [u32; 2],
) -> Option<RectPx> {
    if rapport[0] == 0 || rapport[1] == 0 || image[0] == 0 || image[1] == 0 {
        return None;
    }
    let r = f64::from(rapport[0]) / f64::from(rapport[1]);
    let (lmax, hmax) = (f64::from(image[0]), f64::from(image[1]));
    let ax = f64::from(debut[0]).round().clamp(0.0, lmax);
    let ay = f64::from(debut[1]).round().clamp(0.0, hmax);
    let (dx, dy) = (f64::from(fin[0]) - ax, f64::from(fin[1]) - ay);
    let (a_droite, en_bas) = (dx >= 0.0, dy >= 0.0);
    // Ce que l'image laisse de l'ancre à son bord, du côté où va le pointeur.
    let place_x = if a_droite { lmax - ax } else { ax };
    let place_y = if en_bas { hmax - ay } else { ay };
    let largeur = dx.abs().max(dy.abs() * r).min(place_x).min(place_y * r);
    let largeur = largeur.round() as u32;
    let hauteur = ((f64::from(largeur) / r).round() as u32).min(place_y as u32);
    if largeur == 0 || hauteur == 0 {
        return None;
    }
    let (ax, ay) = (ax as u32, ay as u32);
    Some(RectPx {
        x: if a_droite { ax } else { ax - largeur },
        y: if en_bas { ay } else { ay - hauteur },
        largeur,
        hauteur,
    })
}

/// Une zone de `taille` pixels centrée sur `centre`, en pixels de l'image, et rentrée dans
/// l'image ; rognée à l'image si elle est plus grande — l'appelant le dit, puisqu'il compare
/// à ce qu'il demandait (issue #59).
pub fn zone_de_taille(centre: [f32; 2], taille: [u32; 2], image: [u32; 2]) -> Option<RectPx> {
    let (largeur, hauteur) = (taille[0].min(image[0]), taille[1].min(image[1]));
    if largeur == 0 || hauteur == 0 {
        return None;
    }
    let coin = |c: f32, cote: u32, max: u32| {
        (c - cote as f32 / 2.0)
            .round()
            .clamp(0.0, (max - cote) as f32) as u32
    };
    Some(RectPx {
        x: coin(centre[0], largeur, image[0]),
        y: coin(centre[1], hauteur, image[1]),
        largeur,
        hauteur,
    })
}

/// `zone` déplacée de `de` pixels, arrêtée au bord de l'image : c'est ce que font les
/// flèches sur une zone posée (issue #59).
pub fn deplacer(zone: RectPx, de: [i64; 2], image: [u32; 2]) -> RectPx {
    let borne = |v: u32, d: i64, cote: u32, max: u32| {
        (i64::from(v) + d).clamp(0, i64::from(max.saturating_sub(cote))) as u32
    };
    RectPx {
        x: borne(zone.x, de[0], zone.largeur, image[0]),
        y: borne(zone.y, de[1], zone.hauteur, image[1]),
        ..zone
    }
}

/// `zone` étirée de `de` pixels par un de ses bords ou de ses coins (issue #83). `prise` dit
/// lequel, sur chaque axe : -1 le bord gauche ou haut, 1 le droit ou bas, 0 aucun. Le bord
/// d'en face ne bouge pas : la zone garde un pixel au moins, et s'arrête au bord de l'image.
pub fn etirer(zone: RectPx, prise: [i8; 2], de: [i64; 2], image: [u32; 2]) -> RectPx {
    let axe = |debut: u32, cote: u32, sens: i8, d: i64, max: u32| {
        let (a, b) = (i64::from(debut), i64::from(debut) + i64::from(cote));
        let (a, b) = match sens {
            -1 => ((a + d).min(b - 1).max(0), b),
            1 => (a, (b + d).min(i64::from(max)).max(a + 1)),
            _ => (a, b),
        };
        (a as u32, (b - a) as u32)
    };
    let (x, largeur) = axe(zone.x, zone.largeur, prise[0], de[0], image[0]);
    let (y, hauteur) = axe(zone.y, zone.hauteur, prise[1], de[1], image[1]);
    RectPx {
        x,
        y,
        largeur,
        hauteur,
    }
}

/// Le rectangle `zone` de l'image, rapporté au repère où le système place ses fenêtres :
/// ce qui permet de dire quelle fenêtre la zone montrait.
pub fn zone_dans_le_repere(zone: RectPx, image: [u32; 2], ecran: [f64; 4]) -> [f64; 4] {
    let (ex, ey) = (
        ecran[2] / f64::from(image[0].max(1)),
        ecran[3] / f64::from(image[1].max(1)),
    );
    [
        ecran[0] + f64::from(zone.x) * ex,
        ecran[1] + f64::from(zone.y) * ey,
        f64::from(zone.largeur) * ex,
        f64::from(zone.hauteur) * ey,
    ]
}

/// La fenêtre que la zone montre : la plus en avant de celles qui contiennent son centre.
/// `fenetres` va de la plus en avant à la plus en arrière, comme le système les liste.
///
/// Le centre plutôt que la plus grande surface : une zone tracée sur une fenêtre déborde
/// souvent sur ses voisines, et c'est celle qu'on visait qui est au milieu.
pub fn fenetre_montree(zone: [f64; 4], fenetres: &[Fenetre]) -> Option<&Fenetre> {
    let (cx, cy) = (zone[0] + zone[2] / 2.0, zone[1] + zone[3] / 2.0);
    fenetres.iter().find(|f| {
        let [x, y, l, h] = f.cadre;
        l > 0.0 && h > 0.0 && cx >= x && cx < x + l && cy >= y && cy < y + h
    })
}

/// Le rectangle qu'occupe, dans l'image d'un écran, une fenêtre de cadre `cadre` — l'inverse
/// de [`zone_dans_le_repere`] —, rogné aux bords de l'image. `None` si la fenêtre n'est pas
/// sur cet écran.
///
/// Une fenêtre à cheval sur deux écrans s'arrête au bord de celui où on la choisit, comme
/// une zone : la composer des deux images demanderait d'en rééchantillonner une.
pub fn zone_dans_l_image(cadre: [f64; 4], image: [u32; 2], ecran: [f64; 4]) -> Option<RectPx> {
    if ecran[2] <= 0.0 || ecran[3] <= 0.0 || image[0] == 0 || image[1] == 0 {
        return None;
    }
    let (ex, ey) = (
        f64::from(image[0]) / ecran[2],
        f64::from(image[1]) / ecran[3],
    );
    let borne = |v: f64, max: u32| v.round().clamp(0.0, f64::from(max)) as u32;
    let x0 = borne((cadre[0] - ecran[0]) * ex, image[0]);
    let y0 = borne((cadre[1] - ecran[1]) * ey, image[1]);
    let x1 = borne((cadre[0] + cadre[2] - ecran[0]) * ex, image[0]);
    let y1 = borne((cadre[1] + cadre[3] - ecran[1]) * ey, image[1]);
    (x1 > x0 && y1 > y0).then(|| RectPx {
        x: x0,
        y: y0,
        largeur: x1 - x0,
        hauteur: y1 - y0,
    })
}

/// La fenêtre que montre le pixel `point` d'un écran figé : la plus en avant de celles qui
/// le couvrent. `fenetres` va de la plus en avant à la plus en arrière ; on rend son indice.
///
/// C'est la fenêtre qu'on voit sous le pointeur, pas celle dont la zone est la plus
/// grande : une fenêtre d'arrière-plan en déborde souvent une plus petite, posée devant.
pub fn fenetre_sous(point: [f32; 2], fenetres: &[RectPx]) -> Option<usize> {
    let (x, y) = (point[0], point[1]);
    fenetres.iter().position(|z| {
        x >= z.x as f32
            && y >= z.y as f32
            && x < (z.x + z.largeur) as f32
            && y < (z.y + z.hauteur) as f32
    })
}

/// L'écran où se trouve `point`, parmi des écrans dont on connaît le cadre — le repère est
/// celui de [`super::Ecran::cadre`] — ; à défaut, le plus proche. On rend son indice.
///
/// C'est l'écran où la capture commence (issue #23) : celui dont la fenêtre de sélection
/// prend le clavier et montre la barre des modes. Un cadre est fermé en haut et à gauche,
/// ouvert en bas et à droite : un point sur la frontière de deux écrans voisins n'appartient
/// qu'à un seul. Un point hors de tous — le bord bas d'un écran, que macOS donne parfois
/// une ligne trop loin, ou l'écran du pointeur dont la capture a échoué — va au plus proche,
/// plutôt qu'au premier de la liste : c'est ce premier par défaut qui faisait la panne.
pub fn ecran_sous(point: [f64; 2], cadres: &[Option<[f64; 4]>]) -> Option<usize> {
    let [x, y] = point;
    let distance = |c: &[f64; 4]| {
        let dx = (c[0] - x).max(x - (c[0] + c[2])).max(0.0);
        let dy = (c[1] - y).max(y - (c[1] + c[3])).max(0.0);
        dx * dx + dy * dy
    };
    let connus = || {
        cadres
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.as_ref().map(|c| (i, c)))
    };
    connus()
        .find(|(_, c)| x >= c[0] && y >= c[1] && x < c[0] + c[2] && y < c[1] + c[3])
        .or_else(|| connus().min_by(|(_, a), (_, b)| distance(a).total_cmp(&distance(b))))
        .map(|(i, _)| i)
}

/// La densité de la capture d'un écran : ses pixels par point, multipliés par la densité
/// d'un écran à 1×, `ppp_de_base` (ADR 0028). `image` est sa taille en pixels, `cadre` le
/// rectangle de l'écran et `unite_par_point` ce que vaut un point dans son repère, comme
/// dans [`super::Ecran`] : 2 pixels par point sur un écran Rétina, 1,5 sous Windows à 150 %.
///
/// Comme [`selection_en_pixels`], le rapport se **déduit des tailles** plutôt que de la
/// densité qu'annonce l'écran. `None` à 1× — l'image s'écrit comme avant —, et quand le
/// système ne donne pas le cadre de l'écran.
pub fn densite_de_la_capture(
    image: [u32; 2],
    cadre: Option<[f64; 4]>,
    unite_par_point: f64,
    ppp_de_base: f64,
) -> Option<Densite> {
    let cadre = cadre?;
    if !(cadre[2] > 0.0) || image[0] == 0 {
        return None;
    }
    // Au centième : 2880 pixels pour 1440,5 points restent un écran à 2×.
    let pixels_par_point =
        (f64::from(image[0]) / cadre[2] * unite_par_point * 100.0).round() / 100.0;
    if !(pixels_par_point > 1.0) {
        return None;
    }
    Densite::depuis_ppp(ppp_de_base * pixels_par_point)
}

/// Découpe un rectangle de l'image. Le rectangle doit tenir dans l'image ; la découpe garde
/// sa densité.
pub fn rogner(image: &ImageRvba, zone: RectPx) -> Result<ImageRvba, String> {
    if zone.largeur == 0 || zone.hauteur == 0 {
        return Err(tr().capture.zone_vide.into());
    }
    if zone.x + zone.largeur > image.largeur() || zone.y + zone.hauteur > image.hauteur() {
        return Err((tr().capture.zone_hors_de_l_image)(
            &format!("{zone:?}"),
            image.largeur(),
            image.hauteur(),
        ));
    }
    let ligne = zone.largeur as usize * 4;
    let mut octets = Vec::with_capacity(ligne * zone.hauteur as usize);
    for y in zone.y..zone.y + zone.hauteur {
        let debut = (y as usize * image.largeur() as usize + zone.x as usize) * 4;
        octets.extend_from_slice(&image.octets()[debut..debut + ligne]);
    }
    ImageRvba::new(zone.largeur, zone.hauteur, octets)
        .map(|decoupe| decoupe.avec_densite(image.densite()))
        .map_err(|e| e.to_string())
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
    #[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))] // seul macOS le demande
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
/// un éventuel remplissage en fin de ligne — en image RVBA opaque.
///
/// Le remplissage est ce qui se rate en silence : un écran de 1366 pixels de large donne des
/// lignes de 5464 octets que le système arrondit volontiers à 5504. Lire le tampon comme
/// s'il était contigu décale alors chaque ligne un peu plus que la précédente, et l'image
/// sort penchée, sans erreur.
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))] // seul macOS rend un tampon brut
pub fn en_rvba(
    octets: &[u8],
    largeur: u32,
    hauteur: u32,
    pas: usize,
    ordre: Ordre,
) -> Result<ImageRvba, String> {
    let (l, h) = (largeur as usize, hauteur as usize);
    if l == 0 || h == 0 {
        return Err(tr().capture.image_vide.into());
    }
    if pas < l * 4 {
        return Err((tr().capture.pas_de_ligne)(pas, l * 4));
    }
    let requis = pas * (h - 1) + l * 4;
    if octets.len() < requis {
        return Err((tr().capture.tampon_trop_court)(octets.len(), requis));
    }

    let [r, v, b] = ordre.positions();
    let mut sortie = Vec::with_capacity(l * h * 4);
    for y in 0..h {
        let ligne = &octets[y * pas..y * pas + l * 4];
        for p in ligne.as_chunks::<4>().0 {
            sortie.extend_from_slice(&[p[r], p[v], p[b], 255]);
        }
    }
    ImageRvba::new(largeur, hauteur, sortie).map_err(|e| e.to_string())
}

/// Vrai si l'image n'a qu'une seule couleur, sur une grille d'échantillons.
///
/// Une capture refusée par le système revient souvent comme une image unie plutôt que
/// comme une erreur : c'est le seul signe mesurable qu'on en ait (spécification, § 5.4).
pub fn est_unie(image: &ImageRvba) -> bool {
    let reference = image.pixel(0, 0);
    const N: u32 = 48;
    for j in 0..N {
        for i in 0..N {
            let x = (i * (image.largeur() - 1)) / (N - 1);
            let y = (j * (image.hauteur() - 1)) / (N - 1);
            if image.pixel(x, y) != reference {
                return false;
            }
        }
    }
    true
}

/// Réduit une image pour qu'elle tienne dans un carré de `cote` pixels, au plus proche
/// voisin. Sert à la vignette et à l'image qui suit le pointeur pendant le glisser, jamais
/// à ce qui sort de l'outil.
pub fn reduire(image: &ImageRvba, cote: u32) -> ImageRvba {
    let plus_grand = image.largeur().max(image.hauteur());
    if plus_grand <= cote || cote == 0 {
        return image.clone();
    }
    let largeur =
        (u64::from(image.largeur()) * u64::from(cote) / u64::from(plus_grand)).max(1) as u32;
    let hauteur =
        (u64::from(image.hauteur()) * u64::from(cote) / u64::from(plus_grand)).max(1) as u32;
    let mut octets = Vec::with_capacity(largeur as usize * hauteur as usize * 4);
    for y in 0..hauteur {
        let sy = (u64::from(y) * u64::from(image.hauteur()) / u64::from(hauteur)) as u32;
        for x in 0..largeur {
            let sx = (u64::from(x) * u64::from(image.largeur()) / u64::from(largeur)) as u32;
            octets.extend_from_slice(&image.pixel(sx, sy));
        }
    }
    ImageRvba::new(largeur, hauteur, octets).expect("la réduction garde la taille du tampon")
}

/// Un cadre du repère des écrans de macOS — celui de ScreenCaptureKit et de la liste des
/// fenêtres : origine au coin haut-gauche de l'écran principal, y vers le bas — dans le
/// repère d'AppKit, où se posent les fenêtres : origine au coin bas-gauche de l'écran
/// principal, y vers le haut. `hauteur_principal` : la hauteur de l'écran principal, en
/// points.
///
/// L'erreur qu'on garde ici : une fenêtre de sélection posée d'après le mauvais bord. Sur un
/// écran plus petit que l'écran principal, ou placé au-dessus de lui, elle laisserait voir
/// la vraie barre des menus au-dessus de l'image figée, et en couperait autant en bas.
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))] // seul macOS le demande
pub fn cadre_appkit(cadre: [f64; 4], hauteur_principal: f64) -> [f64; 4] {
    [
        cadre[0],
        hauteur_principal - cadre[1] - cadre[3],
        cadre[2],
        cadre[3],
    ]
}

/// Le coin bas, du côté `cote`, d'un écran où poser une fenêtre de `taille` points, dans le
/// repère du système. `unite_par_point` : ce que vaut un point d'une fenêtre sur cet écran,
/// dans ce repère — 1 sous macOS, où le repère est en points ; la densité de l'écran sous
/// Windows, où il est en pixels.
pub fn coin_bas(
    zone_utile: [f64; 4],
    taille: [f32; 2],
    marge: [f32; 2],
    unite_par_point: f64,
    cote: CoteDeLaVignette,
) -> [f64; 2] {
    let u = unite_par_point.max(0.1);
    let x = match cote {
        CoteDeLaVignette::Gauche => zone_utile[0] + f64::from(marge[0]) * u,
        CoteDeLaVignette::Droite => {
            zone_utile[0] + zone_utile[2] - (f64::from(taille[0]) + f64::from(marge[0])) * u
        }
    };
    [
        x,
        zone_utile[1] + zone_utile[3] - (f64::from(taille[1]) + f64::from(marge[1])) * u,
    ]
}

/// D'où la vignette entre en glissant (issue #39) : juste hors de son écran, du bord de son
/// côté, à la hauteur où elle se pose. `coin` : où elle se pose, comme le rend [`coin_bas`] ;
/// `cadre` : son écran entier ; `autres` : les cadres des autres écrans ; tous dans le même
/// repère. Si un autre écran touche ce bord sur le chemin de la vignette, elle s'y montrerait
/// avant d'entrer : elle part alors d'où elle se pose, et paraît sans glisser.
pub fn depart_de_la_vignette(
    coin: [f64; 2],
    taille: [f32; 2],
    unite_par_point: f64,
    cadre: [f64; 4],
    autres: &[[f64; 4]],
    cote: CoteDeLaVignette,
) -> [f64; 2] {
    let u = unite_par_point.max(0.1);
    let (largeur, hauteur) = (f64::from(taille[0]) * u, f64::from(taille[1]) * u);
    let x = match cote {
        CoteDeLaVignette::Gauche => cadre[0] - largeur,
        CoteDeLaVignette::Droite => cadre[0] + cadre[2],
    };
    // Tout ce que la vignette couvre en glissant, du départ jusqu'au coin.
    let chemin = [
        x.min(coin[0]),
        coin[1],
        (x - coin[0]).abs() + largeur,
        hauteur,
    ];
    let couvre = |a: &[f64; 4]| {
        let l = (chemin[0] + chemin[2]).min(a[0] + a[2]) - chemin[0].max(a[0]);
        let h = (chemin[1] + chemin[3]).min(a[1] + a[3]) - chemin[1].max(a[1]);
        l > 0.0 && h > 0.0
    };
    if autres.iter().any(couvre) {
        coin
    } else {
        [x, coin[1]]
    }
}

/// Où se pose chaque carte d'une pile, sur un écran (issue #40). `tailles` : celles de ses
/// cartes, en points, de la plus récente à la plus ancienne. La plus récente se pose au coin
/// bas, comme le dit [`coin_bas`] ; chacune des autres au-dessus de la suivante, à `ecart`
/// points. Une carte qui passerait au-dessus du haut de la zone utile, marge comprise, n'a pas
/// de place — `None` —, ni aucune plus ancienne qu'elle, posée plus haut encore : la pile ne
/// dépasse pas la hauteur de l'écran. La plus récente a toujours la sienne.
pub fn empiler(
    zone_utile: [f64; 4],
    tailles: &[[f32; 2]],
    marge: [f32; 2],
    ecart: f32,
    unite_par_point: f64,
    cote: CoteDeLaVignette,
) -> Vec<Option<[f64; 2]>> {
    // Une demi-unité de tolérance : les zones arrivent en flottants, convertis des pixels.
    const JEU: f64 = 0.5;
    let haut = zone_utile[1] + f64::from(marge[1]) * unite_par_point.max(0.1);
    // Ce que prennent, en points, les cartes plus récentes et leurs écarts.
    let mut dessous = 0.0_f32;
    tailles
        .iter()
        .enumerate()
        .map(|(rang, &taille)| {
            let coin = coin_bas(
                zone_utile,
                taille,
                [marge[0], marge[1] + dessous],
                unite_par_point,
                cote,
            );
            dessous += taille[1] + ecart;
            (rang == 0 || coin[1] >= haut - JEU).then_some(coin)
        })
        .collect()
}

/// Une fenêtre capturée se détoure-t-elle (issue #41) ? Seulement si elle tient entière dans
/// son écran sans le couvrir ; `fenetre` et `ecran` sont dans le même repère.
///
/// La découpe vient de l'écran figé (ADR 0013) : une fenêtre coupée par le bord de l'écran y
/// perd des coins, et arrondir sa découpe rognerait le contenu de son bord coupé. Une fenêtre
/// qui couvre son écran de gauche à droite depuis le haut — plein écran sous macOS, maximisée
/// sous Windows — a des angles droits, que le système n'arrondit pas non plus. Une demi-unité
/// de tolérance : les cadres arrivent en flottants, convertis des pixels du système.
pub fn fenetre_a_detourer(fenetre: [f64; 4], ecran: [f64; 4]) -> bool {
    const JEU: f64 = 0.5;
    let [fx, fy, fl, fh] = fenetre;
    let [ex, ey, el, eh] = ecran;
    let dedans =
        fx >= ex - JEU && fy >= ey - JEU && fx + fl <= ex + el + JEU && fy + fh <= ey + eh + JEU;
    let couvre = fx <= ex + JEU && fy <= ey + JEU && fx + fl >= ex + el - JEU;
    dedans && !couvre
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
        ImageRvba::new(largeur, hauteur, octets).unwrap()
    }

    fn rect(x: u32, y: u32, largeur: u32, hauteur: u32) -> RectPx {
        RectPx {
            x,
            y,
            largeur,
            hauteur,
        }
    }

    /// Le bord d'en face ne bouge jamais : ni en butée sur l'image, ni quand la prise le
    /// dépasse — la zone garde alors un pixel.
    #[test]
    fn etirer_une_zone_laisse_le_bord_d_en_face() {
        let zone = rect(10, 20, 100, 50);
        let image = [200, 100];
        assert_eq!(etirer(zone, [-1, 0], [5, 9], image), rect(15, 20, 95, 50));
        assert_eq!(etirer(zone, [1, 1], [-5, 10], image), rect(10, 20, 95, 60));
        assert_eq!(
            etirer(zone, [-1, -1], [-99, -99], image),
            rect(0, 0, 110, 70)
        );
        assert_eq!(
            etirer(zone, [1, 1], [999, 999], image),
            rect(10, 20, 190, 80)
        );
        assert_eq!(etirer(zone, [-1, 0], [999, 0], image), rect(109, 20, 1, 50));
        assert_eq!(etirer(zone, [0, 1], [0, -999], image), rect(10, 20, 100, 1));
    }

    #[test]
    fn selection_a_densite_1_garde_les_coordonnees() {
        let r = selection_en_pixels([10.0, 20.0, 110.0, 70.0], [1920.0, 1080.0], [1920, 1080]);
        assert_eq!(r, Some(rect(10, 20, 100, 50)));
    }

    /// Les deux écrans d'un essai : la même zone en points donne deux fois plus de pixels
    /// sur l'écran de densité 2. Une densité lue au mauvais endroit — celle de l'autre
    /// écran — décalerait la zone et en changerait la taille.
    #[test]
    fn selection_a_densite_2_double_les_coordonnees() {
        let r = selection_en_pixels([10.0, 20.0, 110.0, 70.0], [1280.0, 720.0], [2560, 1440]);
        assert_eq!(r, Some(rect(20, 40, 200, 100)));
    }

    #[test]
    fn selection_a_densite_fractionnaire() {
        // Windows à 150 % : 1707×960 points environ pour 2560×1440 pixels.
        let vue = [2560.0 / 1.5, 1440.0 / 1.5];
        let r = selection_en_pixels([100.0, 100.0, 300.0, 200.0], vue, [2560, 1440]);
        assert_eq!(r, Some(rect(150, 150, 300, 150)));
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
        assert_eq!(r, Some(rect(0, 0, 1600, 1200)));
    }

    #[test]
    fn selection_vide_ne_donne_rien() {
        assert_eq!(
            selection_en_pixels([10.0, 10.0, 10.0, 80.0], [800.0, 600.0], [800, 600]),
            None
        );
        assert_eq!(
            selection_en_pixels([10.0, 10.0, 80.0, 10.2], [800.0, 600.0], [800, 600]),
            None
        );
        assert_eq!(
            selection_en_pixels([0.0, 0.0, 10.0, 10.0], [0.0, 600.0], [800, 600]),
            None
        );
    }

    /// ⇧ pendant le tracé (issue #59) : un carré, du côté où va le pointeur, assez grand
    /// pour le contenir — vers le bas et la droite comme vers le haut et la gauche.
    #[test]
    fn un_rapport_de_un_fait_un_carre_qui_contient_le_pointeur() {
        let image = [800, 600];
        assert_eq!(
            zone_au_rapport([10.0, 20.0], [110.0, 70.0], [1, 1], image),
            Some(rect(10, 20, 100, 100))
        );
        assert_eq!(
            zone_au_rapport([200.0, 200.0], [170.0, 120.0], [1, 1], image),
            Some(rect(120, 120, 80, 80))
        );
        // Un clic n'a pas de surface.
        assert_eq!(
            zone_au_rapport([50.0, 50.0], [50.0, 50.0], [1, 1], image),
            None
        );
    }

    /// Un rapport fixé dans la barre : 16:9 au pixel près, la hauteur tirée de la largeur.
    #[test]
    fn un_rapport_fixe_se_tient_au_pixel_pres() {
        let z = zone_au_rapport([0.0, 0.0], [160.0, 50.0], [16, 9], [1920, 1080]).unwrap();
        assert_eq!(z, rect(0, 0, 160, 90));
        // Le pointeur plus bas que large : c'est la hauteur qui mène.
        let z = zone_au_rapport([0.0, 0.0], [10.0, 90.0], [16, 9], [1920, 1080]).unwrap();
        assert_eq!(z, rect(0, 0, 160, 90));
    }

    /// Au bord de l'image, la zone rapetisse au même rapport plutôt que d'en sortir : une zone
    /// rognée d'un seul côté perdrait son rapport sans que rien ne le dise.
    #[test]
    fn au_bord_le_rapport_tient_et_la_zone_reste_dans_l_image() {
        let image = [800, 600];
        // Vers la droite, 100 pixels de place, mais 200 vers le bas : un carré de 100.
        let z = zone_au_rapport([700.0, 100.0], [900.0, 300.0], [1, 1], image).unwrap();
        assert_eq!(z, rect(700, 100, 100, 100));
        // 16:9 vers le bas, 45 pixels de place : 80 × 45.
        let z = zone_au_rapport([0.0, 555.0], [400.0, 700.0], [16, 9], image).unwrap();
        assert_eq!(z, rect(0, 555, 80, 45));
    }

    /// Une taille imposée se centre sur le pointeur, rentre dans l'image près d'un bord, et
    /// s'y rogne quand l'image est plus petite.
    #[test]
    fn une_taille_imposee_se_centre_et_reste_dans_l_image() {
        let image = [800, 600];
        assert_eq!(
            zone_de_taille([400.0, 300.0], [200, 100], image),
            Some(rect(300, 250, 200, 100))
        );
        assert_eq!(
            zone_de_taille([790.0, 5.0], [200, 100], image),
            Some(rect(600, 0, 200, 100))
        );
        assert_eq!(
            zone_de_taille([400.0, 300.0], [1920, 1080], image),
            Some(rect(0, 0, 800, 600))
        );
    }

    /// Les flèches déplacent une zone posée sans la faire sortir de l'image, ni changer sa
    /// taille.
    #[test]
    fn deplacer_une_zone_s_arrete_au_bord() {
        let image = [800, 600];
        let z = rect(10, 20, 100, 50);
        assert_eq!(deplacer(z, [1, 0], image), rect(11, 20, 100, 50));
        assert_eq!(deplacer(z, [-10, -10], image), rect(0, 10, 100, 50));
        assert_eq!(deplacer(z, [1000, 1000], image), rect(700, 550, 100, 50));
    }

    #[test]
    fn la_zone_se_rapporte_au_repere_des_fenetres() {
        // Écran de densité 2, placé à droite d'un écran de 1280 points de large.
        let zone = zone_dans_le_repere(
            rect(200, 100, 400, 300),
            [1600, 1200],
            [1280.0, 0.0, 800.0, 600.0],
        );
        assert_eq!(zone, [1380.0, 50.0, 200.0, 150.0]);
    }

    fn fenetre(application: &str, cadre: [f64; 4]) -> Fenetre {
        Fenetre {
            application: Some(application.into()),
            titre: Some(format!("{application} — titre")),
            cadre,
        }
    }

    #[test]
    fn la_provenance_est_la_fenetre_la_plus_en_avant_sous_le_centre() {
        let fenetres = [
            fenetre("Teams", [0.0, 0.0, 300.0, 300.0]),
            fenetre("Safari", [100.0, 100.0, 800.0, 600.0]),
            fenetre("Finder", [0.0, 0.0, 2000.0, 2000.0]),
        ];
        // Centre (500, 400) : hors de Teams, dans Safari, devant le Finder.
        let zone = [300.0, 300.0, 400.0, 200.0];
        assert_eq!(
            fenetre_montree(zone, &fenetres)
                .unwrap()
                .application
                .as_deref(),
            Some("Safari")
        );
        // Centre (150, 150) : Teams est devant Safari.
        assert_eq!(
            fenetre_montree([100.0, 100.0, 100.0, 100.0], &fenetres)
                .unwrap()
                .application
                .as_deref(),
            Some("Teams")
        );
        assert_eq!(fenetre_montree([3000.0, 0.0, 10.0, 10.0], &fenetres), None);
    }

    /// Une fenêtre de l'écran de densité 2 occupe deux fois plus de pixels que de points,
    /// à partir du bord de son écran — pas de celui de l'écran principal.
    #[test]
    fn une_fenetre_se_rapporte_a_l_image_de_son_ecran() {
        let ecran_b = [1280.0, 0.0, 800.0, 600.0];
        assert_eq!(
            zone_dans_l_image([1380.0, 50.0, 200.0, 150.0], [1600, 1200], ecran_b),
            Some(rect(200, 100, 400, 300))
        );
        // L'aller et le retour se rejoignent.
        let zone = rect(200, 100, 400, 300);
        assert_eq!(
            zone_dans_l_image(
                zone_dans_le_repere(zone, [1600, 1200], ecran_b),
                [1600, 1200],
                ecran_b
            ),
            Some(zone)
        );
    }

    #[test]
    fn une_fenetre_a_cheval_s_arrete_au_bord_de_l_ecran() {
        // Une fenêtre de 1200 à 1500 points, sur deux écrans : 1280 points les séparent.
        let fenetre = [1200.0, 50.0, 300.0, 200.0];
        assert_eq!(
            zone_dans_l_image(fenetre, [1280, 720], [0.0, 0.0, 1280.0, 720.0]),
            Some(rect(1200, 50, 80, 200))
        );
        assert_eq!(
            zone_dans_l_image(fenetre, [1600, 1200], [1280.0, 0.0, 800.0, 600.0]),
            Some(rect(0, 100, 440, 400))
        );
        // Ailleurs, elle n'est pas.
        assert_eq!(
            zone_dans_l_image(
                [3000.0, 0.0, 100.0, 100.0],
                [1280, 720],
                [0.0, 0.0, 1280.0, 720.0]
            ),
            None
        );
    }

    #[test]
    fn la_fenetre_sous_le_pointeur_est_la_plus_en_avant() {
        // De la plus en avant à la plus en arrière : une petite devant une grande.
        let fenetres = [rect(300, 200, 100, 100), rect(0, 0, 1000, 800)];
        assert_eq!(fenetre_sous([350.0, 250.0], &fenetres), Some(0));
        assert_eq!(fenetre_sous([50.0, 50.0], &fenetres), Some(1));
        assert_eq!(
            fenetre_sous([400.0, 250.0], &fenetres),
            Some(1),
            "bord droit exclu"
        );
        assert_eq!(fenetre_sous([2000.0, 50.0], &fenetres), None);
    }

    #[test]
    fn rogner_rend_les_pixels_de_la_zone_et_pas_ceux_d_a_cote() {
        let image = reperee(40, 30);
        let r = rogner(&image, rect(5, 7, 3, 2)).unwrap();
        assert_eq!((r.largeur(), r.hauteur()), (3, 2));
        assert_eq!(r.pixel(0, 0), [5, 7, 7, 255]);
        assert_eq!(r.pixel(2, 0), [7, 7, 7, 255]);
        assert_eq!(r.pixel(0, 1), [5, 8, 7, 255]);
        assert_eq!(r.pixel(2, 1), [7, 8, 7, 255]);
    }

    /// La densité se déduit des tailles, dans le repère de chaque système : en points
    /// sous macOS, en pixels sous Windows, où chaque point vaut la densité de l'écran.
    #[test]
    fn la_densite_d_une_capture_est_ses_pixels_par_point() {
        let ppp = |d: Option<Densite>| d.map(|d| (d.ppp() * 10.0).round() / 10.0);
        // Un écran Rétina vu par macOS : 2880 pixels pour 1440 points.
        let retina =
            densite_de_la_capture([2880, 1800], Some([0.0, 0.0, 1440.0, 900.0]), 1.0, 72.0);
        assert_eq!(ppp(retina), Some(144.0));
        // Un écran à 150 % vu par Windows : le cadre est en pixels, un point en vaut 1,5.
        let windows =
            densite_de_la_capture([2880, 1620], Some([0.0, 0.0, 2880.0, 1620.0]), 1.5, 96.0);
        assert_eq!(ppp(windows), Some(144.0));
        // Un point et demi de travers ne fait pas un autre écran.
        let presque =
            densite_de_la_capture([2880, 1800], Some([0.0, 0.0, 1440.5, 900.0]), 1.0, 72.0);
        assert_eq!(ppp(presque), Some(144.0));
        // À 1× : rien à dire, l'image s'écrit comme avant.
        assert_eq!(
            densite_de_la_capture([1440, 900], Some([0.0, 0.0, 1440.0, 900.0]), 1.0, 72.0),
            None
        );
        assert_eq!(densite_de_la_capture([2880, 1800], None, 1.0, 72.0), None);
        assert_eq!(
            densite_de_la_capture([2880, 1800], Some([0.0, 0.0, 0.0, 900.0]), 1.0, 72.0),
            None
        );
    }

    #[test]
    fn rogner_garde_la_densite() {
        let densite = Densite::depuis_ppp(144.0);
        let image = reperee(40, 30).avec_densite(densite);
        assert_eq!(rogner(&image, rect(5, 7, 3, 2)).unwrap().densite(), densite);
        assert_eq!(
            rogner(&reperee(40, 30), rect(5, 7, 3, 2))
                .unwrap()
                .densite(),
            None
        );
    }

    #[test]
    fn rogner_refuse_une_zone_qui_sort() {
        let image = reperee(40, 30);
        assert!(rogner(&image, rect(38, 0, 3, 1)).is_err());
        assert!(rogner(&image, rect(0, 29, 1, 2)).is_err());
        assert!(rogner(&image, rect(0, 0, 0, 1)).is_err());
    }

    #[test]
    fn chaque_ordre_de_composantes_rend_le_meme_pixel() {
        // Le même pixel — rouge 1, vert 2, bleu 3, alpha 9 — dans les quatre ordres.
        let attendu = [1, 2, 3, 255];
        for (tampon, ordre) in [
            ([1, 2, 3, 9], Ordre::Rvba),
            ([3, 2, 1, 9], Ordre::Bvra),
            ([9, 1, 2, 3], Ordre::Arvb),
            ([9, 3, 2, 1], Ordre::Abvr),
        ] {
            assert_eq!(
                en_rvba(&tampon, 1, 1, 4, ordre).unwrap().octets(),
                attendu,
                "{ordre:?}"
            );
        }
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
        assert_eq!(
            rvba.octets(),
            [30, 20, 10, 255, 31, 21, 11, 255, 32, 22, 12, 255]
        );
    }

    #[test]
    fn la_conversion_accepte_une_derniere_ligne_sans_remplissage() {
        let tampon = [1, 2, 3, 0, 0xEE, 0xEE, 0xEE, 0xEE, 4, 5, 6, 0];
        let rvba = en_rvba(&tampon, 1, 2, 8, Ordre::Bvra).unwrap();
        assert_eq!(rvba.octets(), [3, 2, 1, 255, 6, 5, 4, 255]);
    }

    #[test]
    fn la_conversion_refuse_un_tampon_trop_court_ou_un_pas_trop_petit() {
        assert!(en_rvba(&[0; 7], 2, 1, 8, Ordre::Bvra).is_err());
        assert!(en_rvba(&[0; 16], 2, 2, 4, Ordre::Bvra).is_err());
        assert!(en_rvba(&[], 0, 0, 0, Ordre::Bvra).is_err());
    }

    #[test]
    fn une_image_d_une_seule_couleur_est_unie() {
        let image = ImageRvba::new(64, 64, [40, 40, 40, 255].repeat(64 * 64)).unwrap();
        assert!(est_unie(&image));
    }

    #[test]
    fn un_seul_pixel_different_au_coin_oppose_suffit() {
        let mut octets = [40, 40, 40, 255].repeat(64 * 64);
        let dernier = octets.len() - 4;
        octets[dernier] = 41;
        assert!(!est_unie(&ImageRvba::new(64, 64, octets).unwrap()));
    }

    #[test]
    fn reduire_garde_le_rapport_et_ne_grandit_jamais() {
        let image = reperee(200, 100);
        let r = reduire(&image, 50);
        assert_eq!((r.largeur(), r.hauteur()), (50, 25));
        assert_eq!(reduire(&image, 400), image);
    }

    /// L'issue #23 : la capture commence sur l'écran du pointeur. Trois écrans d'un Mac —
    /// l'écran principal, un externe à sa droite, un autre au-dessus, en y négatif.
    #[test]
    fn l_ecran_du_pointeur_est_celui_qui_le_contient() {
        let ecrans = [
            Some([0.0, 0.0, 1512.0, 982.0]),
            Some([1512.0, 0.0, 1280.0, 720.0]),
            Some([-200.0, -1080.0, 1920.0, 1080.0]),
        ];
        assert_eq!(ecran_sous([700.0, 500.0], &ecrans), Some(0));
        assert_eq!(ecran_sous([2000.0, 300.0], &ecrans), Some(1));
        assert_eq!(ecran_sous([100.0, -10.0], &ecrans), Some(2));
        // La frontière entre deux écrans voisins appartient à celui qui commence là.
        assert_eq!(ecran_sous([1512.0, 10.0], &ecrans), Some(1));
        assert_eq!(ecran_sous([10.0, 0.0], &ecrans), Some(0));
    }

    /// Hors de tous les écrans — le bord bas, une ligne trop loin, ou l'écran du pointeur
    /// écarté parce que sa capture a échoué —, le plus proche ; jamais le premier par défaut.
    #[test]
    fn hors_des_ecrans_le_pointeur_va_au_plus_proche() {
        let ecrans = [
            Some([0.0, 0.0, 1512.0, 982.0]),
            Some([1512.0, 0.0, 1280.0, 720.0]),
        ];
        // Sous l'écran externe, plus court que l'écran principal.
        assert_eq!(ecran_sous([2000.0, 721.0], &ecrans), Some(1));
        assert_eq!(ecran_sous([2000.0, 900.0], &ecrans), Some(1));
        // Juste sous le bord bas de l'écran principal.
        assert_eq!(ecran_sous([700.0, 982.0], &ecrans), Some(0));
        // Un écran sans cadre n'est jamais choisi ; aucun cadre, aucun écran.
        assert_eq!(
            ecran_sous([10.0, 10.0], &[None, Some([1512.0, 0.0, 10.0, 10.0])]),
            Some(1)
        );
        assert_eq!(ecran_sous([10.0, 10.0], &[None, None]), None);
        assert_eq!(ecran_sous([10.0, 10.0], &[]), None);
    }

    /// L'issue #9 : « ma barre des menus apparaît en double ». Une fenêtre de sélection
    /// posée un cran trop bas laisse la vraie barre au-dessus de l'image figée de la barre.
    #[test]
    fn le_cadre_d_un_ecran_passe_dans_le_repere_d_appkit() {
        // L'écran principal, 1512 × 982 points : il garde son origine.
        assert_eq!(
            cadre_appkit([0.0, 0.0, 1512.0, 982.0], 982.0),
            [0.0, 0.0, 1512.0, 982.0]
        );
        // Un écran externe plus petit, à droite, aligné en haut : son bas est plus haut que
        // celui de l'écran principal.
        assert_eq!(
            cadre_appkit([1512.0, 0.0, 1280.0, 720.0], 982.0),
            [1512.0, 262.0, 1280.0, 720.0]
        );
        // Un écran au-dessus de l'écran principal : y négatif dans le repère des écrans.
        assert_eq!(
            cadre_appkit([-200.0, -1080.0, 1920.0, 1080.0], 982.0),
            [-200.0, 982.0, 1920.0, 1080.0]
        );
    }

    #[test]
    fn la_vignette_se_pose_dans_le_coin_de_son_ecran() {
        use CoteDeLaVignette::{Droite, Gauche};
        // macOS : repère en points, un second écran à droite du premier.
        let ecran = [1280.0, 0.0, 800.0, 600.0];
        assert_eq!(
            coin_bas(ecran, [300.0, 200.0], [20.0, 80.0], 1.0, Droite),
            [1760.0, 320.0]
        );
        assert_eq!(
            coin_bas(ecran, [300.0, 200.0], [20.0, 80.0], 1.0, Gauche),
            [1300.0, 320.0]
        );
        // Windows à 150 % : repère en pixels, la fenêtre y est une fois et demie plus grande,
        // sa marge aussi.
        let ecran = [0.0, 0.0, 2560.0, 1392.0];
        assert_eq!(
            coin_bas(ecran, [300.0, 200.0], [20.0, 20.0], 1.5, Droite),
            [2080.0, 1062.0]
        );
        assert_eq!(
            coin_bas(ecran, [300.0, 200.0], [20.0, 20.0], 1.5, Gauche),
            [30.0, 1062.0]
        );
    }

    /// La plus récente au coin, les autres au-dessus, alignées sur le bord de leur côté ; celle
    /// qui passerait le haut de l'écran se ferme, et les plus anciennes avec elle — jamais la
    /// plus récente.
    #[test]
    fn les_cartes_s_empilent_au_dessus_de_la_plus_recente() {
        use CoteDeLaVignette::{Droite, Gauche};
        // macOS : 600 points de haut sous la barre des menus, marges de 16, écart de 10.
        let ecran = [0.0, 25.0, 1440.0, 600.0];
        let tailles = [
            [280.0, 172.0],
            [208.0, 132.0],
            [280.0, 160.0],
            [240.0, 140.0],
        ];
        let pile = empiler(ecran, &tailles, [16.0, 16.0], 10.0, 1.0, Droite);
        assert_eq!(
            pile,
            vec![
                Some([1144.0, 437.0]),
                Some([1216.0, 295.0]),
                Some([1144.0, 125.0]),
                None,
            ]
        );
        // Une de moins dans la pile : toutes ont leur place.
        assert!(
            empiler(ecran, &tailles[..3], [16.0, 16.0], 10.0, 1.0, Droite)
                .iter()
                .all(Option::is_some)
        );
        // Du côté gauche, quatre grandes cartes : la quatrième n'a plus de place.
        let pile = empiler(ecran, &[[280.0, 172.0]; 4], [16.0, 16.0], 10.0, 1.0, Gauche);
        assert_eq!(
            pile,
            vec![
                Some([16.0, 437.0]),
                Some([16.0, 255.0]),
                Some([16.0, 73.0]),
                None
            ]
        );
        // Un écran trop bas pour une seule carte : la plus récente se pose quand même.
        let bas = [0.0, 0.0, 800.0, 150.0];
        assert!(empiler(bas, &tailles[..1], [16.0, 16.0], 10.0, 1.0, Droite)[0].is_some());
        // Windows à 150 % : la pile, ses marges et ses écarts en pixels.
        let ecran = [0.0, 0.0, 2560.0, 1392.0];
        let pile = empiler(ecran, &tailles[..2], [16.0, 16.0], 10.0, 1.5, Droite);
        assert_eq!(pile, vec![Some([2116.0, 1110.0]), Some([2224.0, 897.0])]);
        // La cinquième grande carte passerait à 18 pixels du haut, sous la marge de 24.
        let pile = empiler(ecran, &[[280.0, 172.0]; 5], [16.0, 16.0], 10.0, 1.5, Droite);
        assert_eq!(pile[3], Some([2116.0, 291.0]));
        assert_eq!(pile[4], None);
    }

    /// Se détoure la fenêtre qui tient dans son écran, même collée à un bord ; pas celle que
    /// le bord coupe, d'un côté ou de l'autre, ni celle qui couvre l'écran depuis le haut.
    #[test]
    fn seule_une_fenetre_entiere_et_pas_plein_ecran_se_detoure() {
        let ecran = [1440.0, -200.0, 1280.0, 800.0];
        let [ex, ey, el, eh] = ecran;
        let a_detourer = |f: [f64; 4]| fenetre_a_detourer(f, ecran);
        // Au milieu, et collée à chacun des quatre bords, à l'arrondi des flottants près.
        assert!(a_detourer([ex + 100.0, ey + 100.0, 600.0, 400.0]));
        assert!(a_detourer([ex, ey + 100.0, 600.0, 400.0]));
        assert!(a_detourer([
            ex + el - 600.0 + 0.2,
            ey + 100.0,
            600.0,
            400.0
        ]));
        assert!(a_detourer([ex + 100.0, ey - 0.2, 600.0, 400.0]));
        assert!(a_detourer([ex + 100.0, ey + eh - 400.0, 600.0, 400.0]));
        // Coupée par un bord : à gauche, à droite, en haut, en bas.
        assert!(!a_detourer([ex - 50.0, ey + 100.0, 600.0, 400.0]));
        assert!(!a_detourer([ex + el - 550.0, ey + 100.0, 600.0, 400.0]));
        assert!(!a_detourer([ex + 100.0, ey - 50.0, 600.0, 400.0]));
        assert!(!a_detourer([ex + 100.0, ey + eh - 350.0, 600.0, 400.0]));
        // Plein écran, et maximisée au-dessus d'une barre des tâches.
        assert!(!a_detourer(ecran));
        assert!(!a_detourer([ex, ey, el, eh - 48.0]));
        // Pleine hauteur sans pleine largeur, pleine largeur sous la barre des menus : des
        // fenêtres posées, aux coins arrondis.
        assert!(a_detourer([ex, ey, el / 2.0, eh]));
        assert!(a_detourer([ex, ey + 25.0, el, eh - 25.0]));
    }

    /// La vignette entre du bord de son côté, hors de l'écran ; jamais en passant sur un
    /// autre écran, où elle se montrerait d'abord, ailleurs que là où on l'attend.
    #[test]
    fn la_vignette_n_entre_pas_en_passant_sur_un_autre_ecran() {
        use CoteDeLaVignette::{Droite, Gauche};
        // macOS : l'écran du Mac, 1512 × 982 points, seul.
        let mac = [0.0, 0.0, 1512.0, 982.0];
        let coin = coin_bas(mac, [208.0, 132.0], [16.0, 16.0], 1.0, Droite);
        assert_eq!(
            depart_de_la_vignette(coin, [208.0, 132.0], 1.0, mac, &[], Droite),
            [1512.0, coin[1]]
        );
        let coin = coin_bas(mac, [208.0, 132.0], [16.0, 16.0], 1.0, Gauche);
        assert_eq!(
            depart_de_la_vignette(coin, [208.0, 132.0], 1.0, mac, &[], Gauche),
            [-208.0, coin[1]]
        );
        // Un écran externe à droite, de la même hauteur : la vignette de droite y passerait.
        let externe = [1512.0, 0.0, 1920.0, 1080.0];
        let coin = coin_bas(mac, [208.0, 132.0], [16.0, 16.0], 1.0, Droite);
        assert_eq!(
            depart_de_la_vignette(coin, [208.0, 132.0], 1.0, mac, &[externe], Droite),
            coin
        );
        // … mais pas celle de gauche, dont le bord est libre.
        let coin = coin_bas(mac, [208.0, 132.0], [16.0, 16.0], 1.0, Gauche);
        assert_eq!(
            depart_de_la_vignette(coin, [208.0, 132.0], 1.0, mac, &[externe], Gauche),
            [-208.0, coin[1]]
        );
        // Un externe plus bas que haut, aligné en haut : la vignette, en bas du Mac, passe
        // sous lui.
        let petit = [1512.0, 0.0, 1280.0, 720.0];
        let coin = coin_bas(mac, [208.0, 132.0], [16.0, 16.0], 1.0, Droite);
        assert_eq!(
            depart_de_la_vignette(coin, [208.0, 132.0], 1.0, mac, &[petit], Droite),
            [1512.0, coin[1]]
        );
        // Windows à 150 % : repère en pixels, la vignette y est une fois et demie plus large.
        let pc = [0.0, 0.0, 2560.0, 1440.0];
        let utile = [0.0, 0.0, 2560.0, 1392.0];
        let coin = coin_bas(utile, [208.0, 132.0], [16.0, 16.0], 1.5, Gauche);
        assert_eq!(
            depart_de_la_vignette(coin, [208.0, 132.0], 1.5, pc, &[], Gauche),
            [-312.0, coin[1]]
        );
        // Un second écran à gauche du PC, qui ne touche le chemin que d'un coin : il compte.
        let gauche = [-1920.0, 1300.0, 1920.0, 1080.0];
        assert_eq!(
            depart_de_la_vignette(coin, [208.0, 132.0], 1.5, pc, &[gauche], Gauche),
            coin
        );
    }
}
