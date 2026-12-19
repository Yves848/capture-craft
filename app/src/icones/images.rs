//! Les icônes des boutons flottants — l'éditeur, la sélection et l'annotation sur l'écran :
//! de petits objets en volume (issue #87, ADR 0063).
//!
//! Ce sont des images, une par thème, dans `app/icones/` ; leur README dit d'où elles viennent
//! et comment les refaire. Chacune est réduite ici à la taille exacte, en pixels de l'écran,
//! où elle se montre : une texture réduite par la carte graphique serait floue ou crénelée à
//! 24 points. Au survol, l'icône se soulève un peu.

use eframe::egui::{
    Color32, ColorImage, Id, Painter, Pos2, Rect, TextureHandle, TextureOptions, Vec2,
};

use super::Icone;

/// Ce dont une icône grandit et monte, au bout du survol.
const ELAN: f32 = 0.08;
const ENVOL: f32 = 1.0;
/// Ce qui reste d'une icône éteinte : sans couleur, et en retrait.
const ETEINTE: f32 = 0.38;

macro_rules! images {
    ($($icone:ident => $nom:literal),+ $(,)?) => {
        /// Les images de `icone`, pour le thème clair et pour le sombre. `None` : un réglage —
        /// épaisseur, style, forme —, qui garde son dessin au trait.
        fn fichiers(icone: Icone) -> Option<[&'static [u8]; 2]> {
            Some(match icone {
                $(Icone::$icone => [
                    include_bytes!(concat!("../../icones/clair/", $nom, ".png")),
                    include_bytes!(concat!("../../icones/sombre/", $nom, ".png")),
                ],)+
                _ => return None,
            })
        }

        #[cfg(test)]
        const EN_IMAGE: &[Icone] = &[$(Icone::$icone),+];
    };
}

images! {
    Selection => "selection",
    Fleche => "fleche",
    Ligne => "ligne",
    Rectangle => "rectangle",
    Ellipse => "ellipse",
    Crayon => "crayon",
    Surligneur => "surligneur",
    Texte => "texte",
    Phylactere => "bulle",
    Masque => "masque",
    Numero => "numero",
    Projecteur => "projecteur",
    Loupe => "loupe",
    Tampon => "tampon",
    Cadre => "cadre",
    Rogner => "rogner",
    MasquageAssiste => "masquage-assiste",
    Annuler => "annuler",
    Retablir => "retablir",
    Ouvrir => "ouvrir",
    Enregistrer => "enregistrer",
    Exporter => "exporter",
    Copier => "copier",
    CopierEtFermer => "copier-et-fermer",
    Supprimer => "supprimer",
    Theme => "theme",
    Tiroir => "tiroir",
    Epingle => "epingle",
    Fermer => "fermer",
    Viseur => "viseur",
    Fenetre => "fenetre",
    Ecran => "ecran",
}

/// Si `icone` a son image.
pub fn existe(icone: Icone) -> bool {
    fichiers(icone).is_some()
}

/// Montre l'image de `icone` dans `cadre`, carré et calé sur les pixels. `t`, de 0 à 1, est
/// l'avancement du survol. Sans image, ne montre rien : demander d'abord [`existe`].
pub fn dessiner(peintre: &Painter, cadre: Rect, icone: Icone, sombre: bool, eteinte: bool, t: f32) {
    let t = t.clamp(0.0, 1.0);
    let ppp = peintre.ctx().pixels_per_point();
    let pixels = |points: f32| (points * ppp).round().max(1.0) as usize;
    // Au repos, la taille exacte ; dès le survol, celle du bout, que la carte réduit à peine.
    let cote = cadre.width();
    let taille = if t > 0.0 { cote * (1.0 + ELAN) } else { cote };
    let Some(texture) = texture(peintre, icone, sombre, eteinte, pixels(taille)) else {
        return;
    };
    let place = Rect::from_center_size(
        cadre.center() - Vec2::new(0.0, ENVOL * t),
        Vec2::splat(cote * (1.0 + ELAN * t)),
    );
    let tout = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    peintre.image(texture.id(), place, tout, Color32::WHITE);
}

fn texture(
    peintre: &Painter,
    icone: Icone,
    sombre: bool,
    eteinte: bool,
    pixels: usize,
) -> Option<TextureHandle> {
    let fichier = fichiers(icone)?[usize::from(sombre)];
    let ctx = peintre.ctx();
    let nom = format!("icone-{icone:?}-{sombre}-{eteinte}-{pixels}");
    let id = Id::unique(&nom);
    if let Some(texture) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(texture);
    }
    let image = reduire(fichier, pixels, eteinte);
    let texture = ctx.load_texture(nom, image, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
    Some(texture)
}

/// L'image de `fichier`, ramenée à `cote` pixels : chaque pixel est la moyenne de ceux qu'il
/// couvre, pesés par leur opacité — sans quoi le bord prendrait la couleur du vide.
fn reduire(fichier: &[u8], cote: usize, eteinte: bool) -> ColorImage {
    let lue = ccraft_coeur::decoder_png(fichier)
        .expect("une image de app/icones, éprouvée par les tests")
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
            let mut somme = [0.0f32; 4];
            let mut poids = 0.0;
            for (v, pv) in parts(y) {
                for (u, pu) in parts(x) {
                    let o = &octets[(v * largeur + u) * 4..][..4];
                    let (p, a) = (pu * pv, o[3] as f32 / 255.0);
                    for c in 0..3 {
                        somme[c] += p * a * o[c] as f32;
                    }
                    somme[3] += p * a * 255.0;
                    poids += p;
                }
            }
            let mut c = somme.map(|s| s / poids);
            if eteinte {
                let gris = 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2];
                c = [gris, gris, gris, c[3]].map(|v| v * ETEINTE);
            }
            let [r, g, b, a] = c.map(|v| v.round().clamp(0.0, 255.0) as u8);
            pixels.push(Color32::from_rgba_premultiplied(r, g, b, a));
        }
    }
    ColorImage::new([cote, cote], pixels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apparence::{Jetons, Systeme};
    use crate::flottant::{Etat, teinte};

    fn vivacite(c: Color32) -> u8 {
        c.r().max(c.g()).max(c.b()) - c.r().min(c.g()).min(c.b())
    }

    /// Les images du jeu : carrées, de la même taille, vides à leurs coins, en couleurs, et
    /// qui remplissent leur carré sans en sortir.
    #[test]
    fn chaque_image_est_un_objet_en_couleurs_dans_son_carre() {
        let mut echecs = Vec::new();
        for &icone in EN_IMAGE {
            for (theme, fichier) in ["clair", "sombre"].iter().zip(fichiers(icone).unwrap()) {
                let lue = ccraft_coeur::decoder_png(fichier).unwrap().image;
                assert_eq!(
                    (lue.largeur(), lue.hauteur()),
                    (128, 128),
                    "{icone:?} {theme}"
                );
                let image = reduire(fichier, 48, false);
                let vu = |x: usize, y: usize| image.pixels[y * 48 + x].a() > 40;
                let coins = [(0, 0), (47, 0), (0, 47), (47, 47)];
                if coins.iter().any(|&(x, y)| vu(x, y)) {
                    echecs.push(format!("{icone:?} {theme} : un coin n'est pas vide"));
                }
                let etendue = |f: &dyn Fn(usize) -> bool| (0..48).filter(|&i| f(i)).count();
                let large = etendue(&|x| (0..48).any(|y| vu(x, y)));
                let haut = etendue(&|y| (0..48).any(|x| vu(x, y)));
                if large.max(haut) < 40 {
                    echecs.push(format!("{icone:?} {theme} : {large} × {haut} sur 48"));
                }
                let vifs = image.pixels.iter().filter(|c| vivacite(**c) > 60).count();
                if vifs < 40 && icone != Icone::Selection {
                    echecs.push(format!("{icone:?} {theme} : {vifs} pixels vifs"));
                }
            }
        }
        assert!(echecs.is_empty(), "{}", echecs.join("\n"));
    }

    /// Sur son bouton, au repos comme choisi, chaque icône se détache : les deux tiers de son
    /// contour, ou de sa surface — le curseur est cerné de blanc —, s'écartent nettement du fond. C'est ce que garantissent la variante sombre — un
    /// curseur graphite sur un bouton anthracite ne se verrait pas — et le filet autour du papier
    /// blanc sur un bouton blanc.
    #[test]
    fn chaque_image_se_detache_de_son_bouton_dans_les_deux_themes() {
        const N: usize = 48;
        let ecart = |a: Color32, b: Color32| {
            (0..3)
                .map(|c| a.to_array()[c].abs_diff(b.to_array()[c]))
                .max()
                .unwrap()
        };
        let mut echecs = Vec::new();
        for s in [Systeme::MacOs, Systeme::Windows, Systeme::Linux] {
            for (sombre, choisi) in [(false, false), (false, true), (true, false), (true, true)] {
                let etat = Etat {
                    choisi,
                    ..Etat::default()
                };
                let fond = teinte(&Jetons::releves(s, sombre), etat).fond;
                for &icone in EN_IMAGE {
                    let image = reduire(fichiers(icone).unwrap()[usize::from(sombre)], N, false);
                    let plein = |x: usize, y: usize| image.pixels[y * N + x].a() > 200;
                    let contour: Vec<_> = (1..N - 1)
                        .flat_map(|y| (1..N - 1).map(move |x| (x, y)))
                        .filter(|&(x, y)| {
                            let voisins = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
                            plein(x, y) && voisins.iter().any(|&(u, v)| !plein(u, v))
                        })
                        .map(|(x, y)| image.pixels[y * N + x])
                        .collect();
                    let surface: Vec<_> = image
                        .pixels
                        .iter()
                        .copied()
                        .filter(|c| c.a() > 200)
                        .collect();
                    let part = [contour, surface]
                        .iter()
                        .map(|p| {
                            let vus = p.iter().filter(|c| ecart(**c, fond) >= 50).count();
                            vus as f32 / p.len() as f32
                        })
                        .fold(0.0, f32::max);
                    if part < 0.66 {
                        echecs.push(format!(
                            "{s:?} sombre={sombre} choisi={choisi} {icone:?} : {part:.2}"
                        ));
                    }
                }
            }
        }
        assert!(echecs.is_empty(), "{}", echecs.join("\n"));
    }

    /// Éteinte, une icône n'a plus de couleur, et s'efface.
    #[test]
    fn une_icone_eteinte_n_a_plus_de_couleur() {
        for &icone in EN_IMAGE {
            for fichier in fichiers(icone).unwrap() {
                let image = reduire(fichier, 48, true);
                assert!(
                    image
                        .pixels
                        .iter()
                        .all(|c| vivacite(*c) == 0 && c.a() < 128)
                );
            }
        }
    }
}
