//! L'icône de l'application — issue #9 : « ça manque d'une icône ».
//!
//! Elle se dessine dans le code, comme celles de l'interface (ADR 0009) : un carreau bleu,
//! le viseur blanc de la capture, et la flèche jaune de l'annotation. Les fichiers que les
//! systèmes lisent en sont tirés et versionnés dans `app/icone/` :
//!
//! - `capture-craft.icns`, que `scripts/construire-sur-mac.sh` pose dans le paquet `.app` ;
//! - `capture-craft.ico`, et `capture-craft.res`, la même icône en ressource Windows, que
//!   `build.rs` fait lier à l'exécutable : c'est elle que montrent l'Explorateur et la barre
//!   des tâches ;
//! - `capture-craft.png`, pour la lire sans outil.
//!
//! Un test les compare, octet pour octet, à ce que le code dessine : une icône retouchée
//! sans les régénérer le fait échouer (`CAPTURE_CRAFT_ICONE=ecrire cargo test` les
//! réécrit). Le dessin n'emploie que `+`, `-`, `*`, `/` et la racine carrée, que l'IEEE 754
//! arrondit de la même façon partout : les fichiers sont les mêmes sur toutes les machines.
//!
//! Deux variantes : celle de macOS laisse autour du carreau la marge et l'ombre de la
//! grille d'Apple — 824 points sur 1024 —, sans quoi elle paraît plus grosse que ses voisines
//! dans le Dock ; celle de Windows et de Linux occupe le carré.

use ccraft_coeur::ImageRvba;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variante {
    Mac,
    Carre,
}

type P = (f32, f32);

const BLEU_HAUT: [f32; 3] = [76.0, 157.0, 255.0];
const BLEU_BAS: [f32; 3] = [10.0, 84.0, 214.0];
const BLANC: [f32; 3] = [255.0, 255.0, 255.0];
const JAUNE: [f32; 3] = [255.0, 204.0, 46.0];

fn longueur(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt()
}

fn borne(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

/// La distance signée à un rectangle arrondi de centre `c`, de demi-côtés `d`.
fn rectangle_arrondi(p: P, c: P, d: P, rayon: f32) -> f32 {
    let qx = (p.0 - c.0).abs() - (d.0 - rayon);
    let qy = (p.1 - c.1).abs() - (d.1 - rayon);
    longueur(qx.max(0.0), qy.max(0.0)) + qx.max(qy).min(0.0) - rayon
}

/// La distance signée à un trait de `a` à `b`, d'épaisseur `2 × rayon`, aux bouts ronds.
fn trait_(p: P, a: P, b: P, rayon: f32) -> f32 {
    let (pax, pay) = (p.0 - a.0, p.1 - a.1);
    let (bax, bay) = (b.0 - a.0, b.1 - a.1);
    let h = borne((pax * bax + pay * bay) / (bax * bax + bay * bay));
    longueur(pax - bax * h, pay - bay * h) - rayon
}

/// Un pixel en cours de composition, en couleurs prémultipliées.
#[derive(Clone, Copy, Default)]
struct Pixel {
    c: [f32; 3],
    a: f32,
}

impl Pixel {
    /// Pose `couleur`, d'opacité `a`, par-dessus.
    fn poser(&mut self, couleur: [f32; 3], a: f32) {
        for (dst, src) in self.c.iter_mut().zip(couleur) {
            *dst = src * a + *dst * (1.0 - a);
        }
        self.a = a + self.a * (1.0 - a);
    }

    fn octets(self) -> [u8; 4] {
        let octet = |v: f32| (v + 0.5).floor().clamp(0.0, 255.0) as u8;
        if self.a <= 0.0 {
            return [0; 4];
        }
        [
            octet(self.c[0] / self.a),
            octet(self.c[1] / self.a),
            octet(self.c[2] / self.a),
            octet(self.a * 255.0),
        ]
    }
}

/// L'icône, `cote` pixels de côté.
pub fn rendre(cote: u32, variante: Variante) -> ImageRvba {
    let n = cote as f32;
    // Le carreau : son coin haut-gauche, son côté et son rayon, en unités du carré.
    let (origine, cote_carreau) = match variante {
        Variante::Mac => (100.0 / 1024.0, 824.0 / 1024.0),
        Variante::Carre => (1.0 / 32.0, 30.0 / 32.0),
    };
    let rayon = cote_carreau * 0.225;
    let demi = cote_carreau / 2.0;
    let centre = (origine + demi, origine + demi);
    // Dans le carreau, de 0 à 1.
    let dans = |u: f32, v: f32| (origine + u * cote_carreau, origine + v * cote_carreau);
    // Aux petites tailles, la flèche se confondrait avec le viseur : il reste seul, plus épais.
    let detaille = cote >= 48;
    let epaisseur = cote_carreau * if detaille { 0.032 } else { 0.05 };
    // Petits, les bras raccourcissent : les quatre coins restent quatre coins.
    let (a, b, bras) = (0.22, 0.78, if detaille { 0.18 } else { 0.14 });
    let mut viseur = Vec::new();
    for (x, sx) in [(a, 1.0), (b, -1.0)] {
        for (y, sy) in [(a, 1.0), (b, -1.0)] {
            viseur.push((dans(x + sx * bras, y), dans(x, y)));
            viseur.push((dans(x, y), dans(x, y + sy * bras)));
        }
    }
    let pointe = dans(0.645, 0.355);
    let fleche = [
        (dans(0.355, 0.645), dans(0.625, 0.375)),
        (pointe, dans(0.495, 0.355)),
        (pointe, dans(0.645, 0.505)),
    ];
    let epaisseur_fleche = cote_carreau * 0.036;

    let mut octets = Vec::with_capacity((cote * cote * 4) as usize);
    for j in 0..cote {
        for i in 0..cote {
            let p = ((i as f32 + 0.5) / n, (j as f32 + 0.5) / n);
            // Une distance en unités devient une couverture du pixel.
            let couverture = |d: f32| borne(0.5 - d * n);
            let mut pixel = Pixel::default();
            if variante == Variante::Mac {
                let flou = 24.0 / 1024.0;
                let d =
                    rectangle_arrondi(p, (centre.0, centre.1 + 10.0 / 1024.0), (demi, demi), rayon);
                let t = borne(0.5 - d / flou);
                pixel.poser([0.0; 3], 0.30 * t * t * (3.0 - 2.0 * t));
            }
            let carreau = couverture(rectangle_arrondi(p, centre, (demi, demi), rayon));
            if carreau > 0.0 {
                let v = borne((p.1 - origine) / cote_carreau);
                let mut fond = [0.0; 3];
                for (k, f) in fond.iter_mut().enumerate() {
                    *f = BLEU_HAUT[k] + (BLEU_BAS[k] - BLEU_HAUT[k]) * v;
                }
                pixel.poser(fond, carreau);
                let d = viseur
                    .iter()
                    .map(|&(a, b)| trait_(p, a, b, epaisseur))
                    .fold(f32::INFINITY, f32::min);
                pixel.poser(BLANC, couverture(d).min(carreau));
                if detaille {
                    let d = fleche
                        .iter()
                        .map(|&(a, b)| trait_(p, a, b, epaisseur_fleche))
                        .fold(f32::INFINITY, f32::min);
                    pixel.poser(JAUNE, couverture(d).min(carreau));
                }
            }
            octets.extend_from_slice(&pixel.octets());
        }
    }
    ImageRvba::new(cote, cote, octets).expect("une icône a la taille qu'elle annonce")
}

/// L'icône que la fenêtre donne au système, à l'exécution.
///
/// Sous macOS, aucune : c'est celle du paquet `.app`, à toutes les tailles. eframe, à qui
/// l'on ne donne rien, y poserait **son propre logo** à la place — une icône vide le
/// retient.
pub fn de_la_fenetre() -> eframe::egui::IconData {
    if cfg!(target_os = "macos") {
        return eframe::egui::IconData::default();
    }
    let image = rendre(256, Variante::Carre);
    eframe::egui::IconData {
        rgba: image.octets().to_vec(),
        width: image.largeur(),
        height: image.hauteur(),
    }
}

/// Les fichiers que lisent les systèmes. Ils ne se fabriquent que pour être comparés aux
/// fichiers versionnés, ou les réécrire : ce sont ces derniers que la construction emploie.
#[cfg(test)]
mod fichiers {
    use super::*;
    use ccraft_coeur::encoder_png;

    /// Les tailles du `.icns`, et le type de chacune : toutes en PNG.
    const ICNS: [(&[u8; 4], u32); 9] = [
        (b"icp4", 16),
        (b"icp5", 32),
        (b"ic11", 32),
        (b"ic12", 64),
        (b"ic07", 128),
        (b"ic08", 256),
        (b"ic13", 256),
        (b"ic09", 512),
        (b"ic14", 512),
    ];

    /// Les tailles de l'icône Windows.
    pub const ICO: [u32; 7] = [16, 20, 24, 32, 48, 64, 256];

    pub fn png(cote: u32, variante: Variante) -> Vec<u8> {
        encoder_png(&rendre(cote, variante)).expect("l'encodage d'une icône ne manque pas")
    }

    /// Le `.icns` de macOS : un en-tête, puis chaque image, PNG, derrière son type et sa taille.
    pub fn icns() -> Vec<u8> {
        let mut images: Vec<(&[u8; 4], Vec<u8>)> = ICNS
            .iter()
            .map(|&(type_, cote)| (type_, png(cote, Variante::Mac)))
            .collect();
        images.push((b"ic10", png(1024, Variante::Mac)));
        let mut corps = Vec::new();
        for (type_, donnees) in &images {
            corps.extend_from_slice(*type_);
            corps.extend_from_slice(&(donnees.len() as u32 + 8).to_be_bytes());
            corps.extend_from_slice(donnees);
        }
        let mut sortie = b"icns".to_vec();
        sortie.extend_from_slice(&(corps.len() as u32 + 8).to_be_bytes());
        sortie.extend(corps);
        sortie
    }

    /// Les images de l'icône Windows, du plus petit au plus grand.
    fn images_windows() -> Vec<(u32, Vec<u8>)> {
        ICO.iter().map(|&c| (c, png(c, Variante::Carre))).collect()
    }

    /// Une entrée du répertoire d'un `.ico` ou d'un groupe d'icônes : les douze premiers
    /// octets, communs aux deux. 256 s'écrit 0.
    fn entree(cote: u32, taille: usize) -> Vec<u8> {
        let c = if cote >= 256 { 0 } else { cote as u8 };
        let mut e = vec![c, c, 0, 0];
        e.extend_from_slice(&1u16.to_le_bytes()); // plans
        e.extend_from_slice(&32u16.to_le_bytes()); // bits par pixel
        e.extend_from_slice(&(taille as u32).to_le_bytes());
        e
    }

    /// Le `.ico` : un répertoire, puis les images en PNG.
    pub fn ico() -> Vec<u8> {
        let images = images_windows();
        let mut sortie = Vec::new();
        for v in [0u16, 1, images.len() as u16] {
            sortie.extend_from_slice(&v.to_le_bytes());
        }
        let mut position = 6 + 16 * images.len();
        for (cote, donnees) in &images {
            sortie.extend(entree(*cote, donnees.len()));
            sortie.extend_from_slice(&(position as u32).to_le_bytes());
            position += donnees.len();
        }
        for (_, donnees) in &images {
            sortie.extend_from_slice(donnees);
        }
        sortie
    }

    /// Le `.res` de Windows : ce qu'un compilateur de ressources ferait d'un `.rc` d'une ligne,
    /// `1 ICON "capture-craft.ico"`. Une ressource RT_ICON par image, et le groupe RT_GROUP_ICON
    /// qui les nomme ; c'est le premier groupe que l'Explorateur montre.
    pub fn res() -> Vec<u8> {
        const RT_ICON: u16 = 3;
        const RT_GROUP_ICON: u16 = 14;
        const ANGLAIS_ETATS_UNIS: u16 = 0x0409;
        fn ressource(sortie: &mut Vec<u8>, type_: u16, nom: u16, drapeaux: u16, donnees: &[u8]) {
            sortie.extend_from_slice(&(donnees.len() as u32).to_le_bytes());
            sortie.extend_from_slice(&32u32.to_le_bytes()); // taille de cet en-tête
            for v in [0xffff, type_, 0xffff, nom] {
                sortie.extend_from_slice(&v.to_le_bytes());
            }
            sortie.extend_from_slice(&0u32.to_le_bytes()); // version des données
            sortie.extend_from_slice(&drapeaux.to_le_bytes());
            sortie.extend_from_slice(&ANGLAIS_ETATS_UNIS.to_le_bytes());
            sortie.extend_from_slice(&0u32.to_le_bytes()); // version
            sortie.extend_from_slice(&0u32.to_le_bytes()); // caractéristiques
            sortie.extend_from_slice(donnees);
            while sortie.len() % 4 != 0 {
                sortie.push(0);
            }
        }
        let mut sortie = Vec::new();
        // L'en-tête vide par lequel commence tout fichier `.res`.
        sortie.extend_from_slice(&0u32.to_le_bytes());
        sortie.extend_from_slice(&32u32.to_le_bytes());
        for v in [0xffffu16, 0, 0xffff, 0] {
            sortie.extend_from_slice(&v.to_le_bytes());
        }
        sortie.extend_from_slice(&[0; 16]);

        let images = images_windows();
        let mut groupe = Vec::new();
        for v in [0u16, 1, images.len() as u16] {
            groupe.extend_from_slice(&v.to_le_bytes());
        }
        for (rang, (cote, donnees)) in images.iter().enumerate() {
            let nom = rang as u16 + 1;
            ressource(&mut sortie, RT_ICON, nom, 0x1010, donnees);
            groupe.extend(entree(*cote, donnees.len()));
            groupe.extend_from_slice(&nom.to_le_bytes());
        }
        ressource(&mut sortie, RT_GROUP_ICON, 1, 0x1030, &groupe);
        sortie
    }
}

#[cfg(test)]
mod tests {
    use super::fichiers::{ICO, icns, ico, png, res};
    use super::*;
    use std::path::PathBuf;

    fn dossier() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("icone")
    }

    /// Les fichiers versionnés sont ceux que le code dessine. Une icône retouchée sans eux
    /// échoue ici ; `CAPTURE_CRAFT_ICONE=ecrire` les réécrit.
    #[test]
    fn les_fichiers_de_l_icone_sont_ceux_que_le_code_dessine() {
        let attendus = [
            ("capture-craft.icns", icns()),
            ("capture-craft.ico", ico()),
            ("capture-craft.res", res()),
            ("capture-craft.png", png(1024, Variante::Mac)),
        ];
        let ecrire = std::env::var("CAPTURE_CRAFT_ICONE").as_deref() == Ok("ecrire");
        let mut perimes = Vec::new();
        for (nom, octets) in attendus {
            let chemin = dossier().join(nom);
            if ecrire {
                std::fs::create_dir_all(dossier()).unwrap();
                std::fs::write(&chemin, &octets).unwrap();
            } else if std::fs::read(&chemin).ok().as_deref() != Some(&octets[..]) {
                perimes.push(nom);
            }
        }
        assert!(
            perimes.is_empty(),
            "{perimes:?} ne sont plus ce que dessine le code : \
             CAPTURE_CRAFT_ICONE=ecrire cargo test -p ccraft-app icone_application"
        );
    }

    /// La variante de macOS laisse sa marge transparente et son ombre sous le carreau ; celle
    /// de Windows remplit le carré.
    #[test]
    fn la_variante_de_macos_garde_la_marge_de_la_grille_d_apple() {
        let mac = rendre(1024, Variante::Mac);
        assert_eq!(mac.pixel(50, 512)[3], 0, "marge transparente");
        assert_eq!(mac.pixel(512, 512)[3], 255, "carreau opaque");
        let sous = mac.pixel(512, 930);
        assert!(
            sous[3] > 0 && sous[3] < 128,
            "l'ombre, sous le carreau : {sous:?}"
        );
        let carre = rendre(1024, Variante::Carre);
        assert_eq!(carre.pixel(50, 512)[3], 255);
    }

    /// La fenêtre donne au système l'icône de Capture-Craft, jamais rien : eframe y
    /// mettrait son logo. Sous macOS, elle laisse celle du paquet `.app` — l'icône vide est
    /// celle qu'eframe ignore.
    #[test]
    fn la_fenetre_ne_laisse_pas_eframe_choisir_l_icone() {
        let icone = de_la_fenetre();
        if cfg!(target_os = "macos") {
            assert_eq!(icone, eframe::egui::IconData::default());
        } else {
            assert_eq!((icone.width, icone.height), (256, 256));
            assert_eq!(icone.rgba, rendre(256, Variante::Carre).octets());
        }
    }

    /// Le `.ico` et le `.res` annoncent les mêmes images, aux bons décalages.
    #[test]
    fn le_repertoire_du_ico_pointe_sur_ses_images() {
        let ico = ico();
        let nombre = u16::from_le_bytes([ico[4], ico[5]]) as usize;
        assert_eq!(nombre, ICO.len());
        for (k, &cote) in ICO.iter().enumerate() {
            let e = &ico[6 + 16 * k..6 + 16 * (k + 1)];
            assert_eq!(e[0], if cote == 256 { 0 } else { cote as u8 });
            let taille = u32::from_le_bytes(e[8..12].try_into().unwrap()) as usize;
            let position = u32::from_le_bytes(e[12..16].try_into().unwrap()) as usize;
            let image = ccraft_coeur::decoder_png(&ico[position..position + taille])
                .unwrap()
                .image;
            assert_eq!((image.largeur(), image.hauteur()), (cote, cote));
        }
    }
}
