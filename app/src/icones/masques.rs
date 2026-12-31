//! Les icônes au trait de l'application (issue #89, ADR 0067) : celles de Fluent, de Microsoft, et
//! le tampon de Phosphor. `app/icones/README.md` dit d'où elles viennent et comment les refaire.
//!
//! Chacune est un masque, la part d'encre de chaque pixel, en trois tailles : 16, 20 et 24 points.
//! Fluent les dessine une à une, calées sur les pixels. Une icône se montre donc à l'une de ces
//! tailles, et posée sur un pixel entier : entre deux, sur un écran à 1×, son trait se
//! partagerait entre deux rangées de pixels et pâlirait.

use eframe::egui::{
    Color32, ColorImage, Id, Painter, Pos2, Rect, TextureHandle, TextureOptions, Vec2,
};

use super::Icone;

/// Les tailles dessinées, en points.
const TAILLES: [f32; 3] = [16.0, 20.0, 24.0];

macro_rules! masques {
    ($($icone:pat => $nom:literal),+ $(,)?) => {
        /// Les trois masques de `icone`, un par taille. `None` : un échantillon de style —
        /// épaisseur, forme, pointe de flèche —, que `icones` dessine.
        fn fichiers(icone: Icone) -> Option<[&'static [u8]; 3]> {
            Some(match icone {
                $($icone => [
                    include_bytes!(concat!("../../icones/trait/", $nom, "-16.png")),
                    include_bytes!(concat!("../../icones/trait/", $nom, "-20.png")),
                    include_bytes!(concat!("../../icones/trait/", $nom, "-24.png")),
                ],)+
                _ => return None,
            })
        }
    };
}

masques! {
    Icone::Selection => "selection",
    Icone::Fleche => "fleche",
    Icone::Ligne => "ligne",
    Icone::Rectangle => "rectangle",
    Icone::Ellipse => "ellipse",
    Icone::Crayon => "crayon",
    Icone::Surligneur => "surligneur",
    Icone::Texte => "texte",
    Icone::Phylactere => "bulle",
    Icone::Masque => "masque",
    Icone::Numero => "numero",
    Icone::Projecteur => "projecteur",
    Icone::Loupe => "loupe",
    Icone::Tampon => "tampon",
    Icone::Cadre => "cadre",
    Icone::Rogner => "rogner",
    Icone::MasquageAssiste => "masquage-assiste",
    Icone::Annuler => "annuler",
    Icone::Retablir => "retablir",
    Icone::Ouvrir => "ouvrir",
    Icone::Enregistrer => "enregistrer",
    Icone::Exporter => "exporter",
    Icone::Copier => "copier",
    Icone::CopierEtFermer => "copier-et-fermer",
    Icone::Supprimer => "supprimer",
    Icone::Theme => "theme",
    Icone::Tiroir => "tiroir",
    Icone::Epingle => "epingle",
    Icone::Fermer => "fermer",
    Icone::Viseur => "viseur",
    Icone::Fenetre => "fenetre",
    Icone::Ecran => "ecran",
    Icone::Image => "image",
    Icone::Images => "images",
    Icone::Dossier => "dossier",
    Icone::Archive => "archive",
    Icone::Regles => "regles",
    Icone::Grille => "grille",
    Icone::Aimant => "aimant",
    Icone::Coche => "coche",
    Icone::Alerte => "alerte",
    Icone::Chercher => "chercher",
    Icone::Reglages => "reglages",
    Icone::Gif => "gif",
    Icone::Video => "video",
    Icone::Son => "son",
    Icone::SonCoupe => "son-coupe",
    Icone::EnregistrerLEcran => "enregistrer-l-ecran",
    Icone::Arreter => "arreter",
    Icone::Lire => "lire",
    Icone::Moins => "moins",
    Icone::Plus => "plus",
    Icone::Aligner(0) => "aligner-0",
    Icone::Aligner(1) => "aligner-1",
    Icone::Aligner(2) => "aligner-2",
    Icone::Aligner(3) => "aligner-3",
    Icone::Aligner(4) => "aligner-4",
    Icone::Aligner(5) => "aligner-5",
    Icone::Repartir(0) => "repartir-0",
    Icone::Repartir(1) => "repartir-1",
    Icone::AlignementTexte(0) => "texte-a-gauche",
    Icone::AlignementTexte(1) => "texte-au-centre",
    Icone::AlignementTexte(2) => "texte-a-droite",
}

/// Si `icone` a ses masques.
pub fn existe(icone: Icone) -> bool {
    fichiers(icone).is_some()
}

/// La taille où se montre une icône à qui l'on donne `cote` points : la plus proche de celles qui
/// sont dessinées, si elle en est à deux points ; au-delà — un écran vide, une coche qui grandit
/// —, `cote` lui-même.
fn taille(cote: f32) -> (usize, f32) {
    let (rang, ecart) = TAILLES
        .iter()
        .map(|t| (t - cote).abs())
        .enumerate()
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .unwrap_or((0, 0.0));
    (rang, if ecart <= 2.0 { TAILLES[rang] } else { cote })
}

/// Montre `icone` au milieu de `cadre`, de `couleur`. Sans masque, ne montre rien et rend faux.
pub fn dessiner(peintre: &Painter, cadre: Rect, icone: Icone, couleur: Color32) -> bool {
    let Some(fichiers) = fichiers(icone) else {
        return false;
    };
    let ppp = peintre.ctx().pixels_per_point();
    let (rang, points) = taille(cadre.width());
    let pixels = (points * ppp).round().max(1.0);
    let texture = texture(peintre, icone, fichiers[rang], pixels as usize);
    let cote = pixels / ppp;
    let coin = cadre.center() - Vec2::splat(cote / 2.0);
    let coin = Pos2::new((coin.x * ppp).round() / ppp, (coin.y * ppp).round() / ppp);
    let tout = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let place = Rect::from_min_size(coin, Vec2::splat(cote));
    peintre.image(texture.id(), place, tout, couleur);
    true
}

fn texture(peintre: &Painter, icone: Icone, fichier: &[u8], pixels: usize) -> TextureHandle {
    let ctx = peintre.ctx();
    let nom = format!("icone-{icone:?}-{pixels}");
    let id = Id::unique(&nom);
    if let Some(texture) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return texture;
    }
    let texture = ctx.load_texture(nom, reduire(fichier, pixels), TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    texture
}

/// Le masque de `fichier`, ramené à `cote` pixels, en encre blanche : chaque pixel est la moyenne
/// exacte de ceux qu'il couvre.
fn reduire(fichier: &[u8], cote: usize) -> ColorImage {
    let lue = ccraft_coeur::decoder_png(fichier)
        .expect("un masque de app/icones, éprouvé par les tests")
        .image;
    let (largeur, octets) = (lue.largeur() as usize, lue.octets());
    let pas = largeur as f32 / cote as f32;
    // Ce que chaque pixel d'arrivée couvre de ceux de départ : leur rang, et leur part.
    let parts = |i: usize| {
        let (de, a) = (i as f32 * pas, (i + 1) as f32 * pas);
        (de.floor() as usize..(a.ceil() as usize).min(largeur))
            .map(move |k| (k, (a.min(k as f32 + 1.0) - de.max(k as f32)).max(0.0)))
    };
    let mut pixels = Vec::with_capacity(cote * cote);
    for y in 0..cote {
        for x in 0..cote {
            let (mut encre, mut poids) = (0.0, 0.0);
            for (v, pv) in parts(y) {
                for (u, pu) in parts(x) {
                    encre += pu * pv * f32::from(octets[(v * largeur + u) * 4]);
                    poids += pu * pv;
                }
            }
            let a = (encre / poids).round().clamp(0.0, 255.0) as u8;
            pixels.push(Color32::from_white_alpha(a));
        }
    }
    ColorImage::new([cote, cote], pixels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icones::tests::TOUTES;

    /// Chaque masque se lit, remplit son carré sans toucher ses coins, et garde, à 1×, des pixels
    /// presque pleins : ceux d'un trait calé sur les pixels. Une icône floue n'en aurait pas.
    #[test]
    fn chaque_masque_est_net_a_une_fois_sa_taille() {
        let mut echecs = Vec::new();
        for icone in TOUTES {
            let Some(fichiers) = fichiers(icone) else {
                continue;
            };
            for (fichier, taille) in fichiers.into_iter().zip(TAILLES) {
                let n = taille as usize;
                let image = reduire(fichier, n);
                let encre = |x: usize, y: usize| image.pixels[y * n + x].a();
                if [(0, 0), (n - 1, 0), (0, n - 1), (n - 1, n - 1)]
                    .iter()
                    .any(|&(x, y)| encre(x, y) > 40)
                {
                    echecs.push(format!("{icone:?} {n} : un coin n'est pas vide"));
                }
                let plein = image.pixels.iter().filter(|c| c.a() > 200).count();
                if plein < n / 4 {
                    echecs.push(format!("{icone:?} {n} : {plein} pixels pleins"));
                }
            }
        }
        assert!(echecs.is_empty(), "{}", echecs.join("\n"));
    }

    /// Une icône se montre à une taille dessinée, sur un pixel entier, même quand on lui donne un
    /// carré d'une autre taille ou posé entre deux pixels.
    #[test]
    fn une_icone_se_pose_sur_les_pixels() {
        for (cote, ppp, attendu) in [
            (24.0, 1.0, 24.0),
            (18.0, 1.0, 16.0),
            (22.08, 1.0, 24.0),
            (20.0, 1.25, 20.0),
            (44.0, 1.0, 44.0),
        ] {
            let ctx = eframe::egui::Context::default();
            ctx.set_pixels_per_point(ppp);
            let mut sortie = ctx.run_ui(Default::default(), |ui| {
                let cadre = Rect::from_min_size(Pos2::new(10.3, 7.7), Vec2::splat(cote));
                assert!(dessiner(ui.painter(), cadre, Icone::Copier, Color32::WHITE));
            });
            sortie.textures_delta.clear();
            let place = sortie
                .shapes
                .iter()
                .map(|f| f.shape.visual_bounding_rect())
                .next()
                .unwrap();
            assert!(
                (place.width() - attendu).abs() < 0.01,
                "{cote} à {ppp} : {place:?}"
            );
            for v in [place.left(), place.top(), place.right(), place.bottom()] {
                assert!(
                    (v * ppp - (v * ppp).round()).abs() < 0.01,
                    "{place:?} à {ppp}"
                );
            }
        }
    }
}
