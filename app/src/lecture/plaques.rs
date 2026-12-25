//! Le libellé d'un bouton plein : du blanc sur une couleur, souvent derrière une icône. Un
//! moteur de lecture attend de l'encre sur du papier et passe à côté. Chaque bouton où il n'a
//! rien lu se relit donc à part, ramené à du noir sur du blanc.
use ccraft_coeur::{ImageRvba, LigneLue, MotLu, RectPx, illustration::non_lus};

/// Le blanc laissé autour de chaque bouton : collé au bord, un moteur perd les lettres.
const MARGE: u32 = 20;
/// La planche tient dans ce que le moteur lit d'un coup.
const COTE_MAX: u32 = 2000;

/// Une planche de boutons, et la place de chacun dans l'image de départ.
struct Planche {
    image: ImageRvba,
    /// Le haut du bouton dans la planche, et son cadre dans l'image.
    places: Vec<(u32, RectPx)>,
}

/// La couleur la plus présente, à seize nuances près : la moyenne de celles qui s'y rangent.
fn dominante(pixels: impl Iterator<Item = [u8; 4]>) -> Option<[u8; 3]> {
    let mut comptes = std::collections::BTreeMap::new();
    for p in pixels {
        let e: &mut (u32, [u32; 3]) = comptes
            .entry([p[0] / 16, p[1] / 16, p[2] / 16])
            .or_default();
        e.0 += 1;
        for (somme, v) in e.1.iter_mut().zip(p) {
            *somme += u32::from(v);
        }
    }
    let (n, sommes) = comptes.into_values().max_by_key(|c| c.0)?;
    Some(sommes.map(|v| (v / n) as u8))
}

fn ecart(a: [u8; 3], p: &[u8; 4]) -> u32 {
    a.iter()
        .zip(p)
        .map(|(a, b)| u32::from(a.abs_diff(*b)))
        .sum()
}

/// L'écart au fond du bouton, en gris : le fond devient blanc, ce qui s'en éloigne le plus, noir.
fn encrer(image: &ImageRvba, z: RectPx) -> Option<Vec<u8>> {
    let pixels: Vec<_> = (z.y..z.y + z.hauteur)
        .flat_map(|y| (z.x..z.x + z.largeur).map(move |x| (x, y)))
        .map(|(x, y)| image.pixel(x, y))
        .collect();
    let fond = dominante(pixels.iter().copied())?;
    let papier = autour(image, z, &pixels, fond);
    let encre = |(i, p): (usize, &[u8; 4])| if papier[i] { 0 } else { ecart(fond, p) };
    let plus_loin = pixels.iter().enumerate().map(encre).max()?;
    (plus_loin > 60).then(|| {
        (pixels.iter().enumerate())
            .map(|p| 255 - (encre(p) * 255 / plus_loin) as u8)
            .collect()
    })
}

/// Ce qui, dans le cadre, est encore l'écran autour du bouton : la couleur du dehors, d'un seul
/// tenant depuis le bord, et le pixel mêlé qui la suit. Aussi blanc que les lettres, il les
/// encadrerait de quatre coins noirs, et le moteur ne lirait plus rien.
fn autour(image: &ImageRvba, z: RectPx, pixels: &[[u8; 4]], fond: [u8; 3]) -> Vec<bool> {
    let mut papier = vec![false; pixels.len()];
    let (gauche, haut) = (z.x.saturating_sub(1), z.y.saturating_sub(1));
    let droite = (z.x + z.largeur + 1).min(image.largeur());
    let bas = (z.y + z.hauteur + 1).min(image.hauteur());
    let dehors = (haut..bas)
        .flat_map(|y| (gauche..droite).map(move |x| (x, y)))
        .filter(|&(x, y)| {
            !(z.x..z.x + z.largeur).contains(&x) || !(z.y..z.y + z.hauteur).contains(&y)
        })
        .map(|(x, y)| image.pixel(x, y));
    let Some([r, v, b]) = dominante(dehors) else {
        return papier;
    };
    let dehors = [r, v, b];
    // Un mot posé sur la page a la page pour fond : rien à ôter.
    if ecart(fond, &[r, v, b, 255]) <= 60 {
        return papier;
    }
    let (l, h) = (z.largeur as usize, z.hauteur as usize);
    let bord = |i: &usize| {
        let (x, y) = (i % l, i / l);
        x == 0 || x == l - 1 || y == 0 || y == h - 1
    };
    let pareil = |i: usize| ecart(dehors, &pixels[i]) < ecart(fond, &pixels[i]);
    let mut a_voir: Vec<usize> = (0..pixels.len())
        .filter(bord)
        .filter(|&i| pareil(i))
        .collect();
    while let Some(i) = a_voir.pop() {
        if std::mem::replace(&mut papier[i], true) {
            continue;
        }
        let (x, y) = (i % l, i / l);
        for (la, voisin) in [
            (x > 0, i.wrapping_sub(1)),
            (x + 1 < l, i + 1),
            (y > 0, i.wrapping_sub(l)),
            (y + 1 < h, i + l),
        ] {
            if la && !papier[voisin] && pareil(voisin) {
                a_voir.push(voisin);
            }
        }
    }
    let net = papier.clone();
    for i in (0..net.len()).filter(|&i| net[i]) {
        let (x, y) = (i % l, i / l);
        for v in y.saturating_sub(1)..(y + 2).min(h) {
            for u in x.saturating_sub(1)..(x + 2).min(l) {
                papier[v * l + u] = true;
            }
        }
    }
    papier
}

fn planches(image: &ImageRvba, boutons: &[RectPx]) -> Vec<Planche> {
    let mut groupes: Vec<Vec<(u32, RectPx, Vec<u8>)>> = vec![];
    let mut haut = COTE_MAX;
    for z in boutons {
        if z.largeur.max(z.hauteur) + 2 * MARGE > COTE_MAX {
            continue;
        }
        let Some(gris) = encrer(image, *z) else {
            continue;
        };
        if haut + z.hauteur + MARGE > COTE_MAX {
            groupes.push(vec![]);
            haut = MARGE;
        }
        groupes.last_mut().unwrap().push((haut, *z, gris));
        haut += z.hauteur + MARGE;
    }
    (groupes.into_iter())
        .filter_map(|boutons| {
            let largeur = boutons.iter().map(|b| b.1.largeur).max()? + 2 * MARGE;
            let hauteur = boutons.last().map(|(y, z, _)| y + z.hauteur + MARGE)?;
            let mut octets = vec![255; largeur as usize * hauteur as usize * 4];
            for (y, z, gris) in &boutons {
                for (rang, ligne) in gris.chunks_exact(z.largeur as usize).enumerate() {
                    let debut = (*y as usize + rang) * largeur as usize + MARGE as usize;
                    for (i, v) in ligne.iter().enumerate() {
                        octets[(debut + i) * 4..][..3].fill(*v);
                    }
                }
            }
            let planche = ImageRvba::new(largeur, hauteur, octets).ok()?;
            Some(Planche {
                image: planche.avec_densite(image.densite()),
                places: boutons.into_iter().map(|(y, z, _)| (y, z)).collect(),
            })
        })
        .collect()
}

fn lettres(texte: &str) -> usize {
    texte.chars().filter(|c| c.is_alphanumeric()).count()
}

/// L'icône d'un bouton se lit « | », « Y » ou « F ». Un signe seul au bord du libellé n'en fait
/// pas partie, sauf le « À » de « À propos » et un chiffre. Un mot auquel le moteur ne croit pas
/// n'est ni dans le bouton ni dans l'image : à 2×, une flèche se lit « Vv ».
fn sans_icone(mut mots: Vec<MotLu>) -> Vec<MotLu> {
    mots.retain(|m| m.confiance.is_none_or(|c| c >= 60));
    let etranger = |m: &MotLu| match lettres(&m.texte) {
        0 => true,
        1 => {
            !matches!(m.texte.as_str(), "À" | "A" | "à" | "a")
                && !m.texte.chars().all(char::is_numeric)
        }
        _ => false,
    };
    if mots.iter().all(etranger) {
        return vec![];
    }
    while mots.first().is_some_and(etranger) {
        mots.remove(0);
    }
    while mots.last().is_some_and(etranger) {
        mots.pop();
    }
    mots
}

/// Ce qui se lit dans une planche, remis à sa place dans l'image.
fn replacer(planche: &Planche, lignes: Vec<LigneLue>) -> Vec<LigneLue> {
    let mut lues = vec![];
    for ligne in lignes {
        let milieu = ligne.cadre[1] + ligne.cadre[3] / 2.;
        let Some((haut, z)) = (planche.places.iter())
            .find(|(y, z)| (*y as f32..(y + z.hauteur) as f32).contains(&milieu))
        else {
            continue;
        };
        let (dx, dy) = (z.x as f32 - MARGE as f32, z.y as f32 - *haut as f32);
        let mots = if ligne.mots.is_empty() {
            vec![MotLu {
                confiance: None,
                texte: ligne.texte,
                cadre: ligne.cadre,
            }]
        } else {
            ligne.mots
        };
        let mut mots = sans_icone(mots);
        for m in &mut mots {
            super::decaler(&mut m.cadre, dx, dy);
        }
        let (Some(a), Some(b)) = (mots.first(), mots.last()) else {
            continue;
        };
        let (x, y) = (
            a.cadre[0],
            mots.iter().map(|m| m.cadre[1]).fold(f32::MAX, f32::min),
        );
        let bas = mots
            .iter()
            .map(|m| m.cadre[1] + m.cadre[3])
            .fold(0., f32::max);
        lues.push(LigneLue {
            texte: (mots.iter().map(|m| m.texte.as_str()).collect::<Vec<_>>()).join(" "),
            cadre: [x, y, b.cadre[0] + b.cadre[2] - x, bas - y],
            mots,
        });
    }
    lues
}

/// [`super::lire_les_mots`], et les libellés des boutons pleins qu'il a manqués.
pub fn lire_avec_les_boutons(
    image: &ImageRvba,
    langue: Option<&str>,
) -> Result<Vec<LigneLue>, String> {
    let mut lignes = super::lire_les_mots(image, langue)?;
    for planche in planches(image, &non_lus(image, &lignes)) {
        // La première lecture a réussi : ce qui échoue ici n'en retire rien.
        if let Ok(lues) = super::lire_les_mots(&planche.image, langue) {
            lignes.extend(replacer(&planche, lues));
        }
    }
    Ok(lignes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mot(texte: &str, x: f32, y: f32) -> MotLu {
        MotLu {
            confiance: None,
            texte: texte.into(),
            cadre: [x, y, 30., 12.],
        }
    }

    /// Deux boutons blanc sur bleu : la planche les rend en noir sur blanc, et ce qu'on y lit
    /// revient à sa place, sans les signes que donne l'icône.
    #[test]
    fn un_bouton_plein_se_relit_en_noir_sur_blanc_a_sa_place() {
        let (l, h) = (400_u32, 300_u32);
        let mut p = [250, 251, 253, 255].repeat((l * h) as usize);
        let boutons = [(200, 40), (60, 200)].map(|(x, y)| RectPx {
            x,
            y,
            largeur: 120,
            hauteur: 40,
        });
        for z in boutons {
            for y in z.y..z.y + z.hauteur {
                for x in z.x..z.x + z.largeur {
                    let encre = (z.x + 50..z.x + 90).contains(&x) && y == z.y + 20;
                    let c = if encre { [255; 3] } else { [37, 99, 235] };
                    p[((y * l + x) * 4) as usize..][..3].copy_from_slice(&c);
                }
            }
        }
        let image = ImageRvba::new(l, h, p).unwrap();
        let planches = planches(&image, &boutons);
        let [planche] = &planches[..] else {
            panic!("{}", planches.len())
        };
        assert_eq!(planche.image.pixel(0, 0), [255; 4]);
        assert_eq!(planche.image.pixel(MARGE + 2, MARGE + 2), [255; 4]);
        assert_eq!(planche.image.pixel(MARGE + 60, MARGE + 20), [0, 0, 0, 255]);

        // Le second bouton commence une marge sous le premier.
        let y = (2 * MARGE + 40 + 14) as f32;
        let ligne = LigneLue {
            texte: "| Y Exporter".into(),
            cadre: [26., y, 94., 12.],
            mots: vec![mot("|", 26., y), mot("Y", 36., y), mot("Exporter", 90., y)],
        };
        let lues = replacer(planche, vec![ligne]);
        assert_eq!(lues.len(), 1);
        assert_eq!(lues[0].texte, "Exporter");
        assert_eq!(lues[0].cadre, [130., 214., 30., 12.]);
    }

    /// Le papier autour d'un bouton arrondi est du blanc aussi loin du fond que ses lettres. Noirci
    /// avec elles, il encadre le libellé de quatre coins, et le moteur ne lit plus rien.
    #[test]
    fn le_papier_autour_du_bouton_n_est_pas_de_l_encre() {
        let (l, h) = (200_u32, 100_u32);
        // La silhouette déborde d'un pixel à droite et en bas du bouton.
        let z = RectPx {
            x: 40,
            y: 30,
            largeur: 121,
            hauteur: 41,
        };
        let bleu = |x: u32, y: u32| {
            let bord = |v: u32, cote: u32| {
                if v < 4 {
                    4 - v
                } else {
                    (v + 5).saturating_sub(cote)
                }
            };
            let dedans = x >= 40 && y >= 30 && x < 160 && y < 70;
            dedans && bord(x - 40, 120) + bord(y - 30, 40) < 5
        };
        let encre = |x: u32, y: u32| (90..130).contains(&x) && (48..52).contains(&y);
        let pixel = |x: u32, y: u32| match (bleu(x, y), encre(x, y)) {
            (true, false) => [37, 99, 235, 255],
            _ => [255; 4],
        };
        let octets = (0..h)
            .flat_map(|y| (0..l).flat_map(move |x| pixel(x, y)))
            .collect();
        let gris = encrer(&ImageRvba::new(l, h, octets).unwrap(), z).unwrap();
        for (i, v) in gris.into_iter().enumerate() {
            let (x, y) = (z.x + i as u32 % z.largeur, z.y + i as u32 / z.largeur);
            assert_eq!(v, if encre(x, y) { 0 } else { 255 }, "({x}, {y})");
        }
    }

    #[test]
    fn un_libelle_garde_ses_petits_mots() {
        let garde = |mots: &[&str]| {
            let mots = mots.iter().map(|t| mot(t, 0., 0.)).collect();
            (sans_icone(mots)
                .iter()
                .map(|m| m.texte.clone())
                .collect::<Vec<_>>())
            .join(" ")
        };
        assert_eq!(garde(&["F", "Télécharger"]), "Télécharger");
        assert_eq!(garde(&["À", "propos"]), "À propos");
        assert_eq!(garde(&["Page", "2"]), "Page 2");
        assert_eq!(garde(&["Copier", "y", "compris", "|"]), "Copier y compris");
        assert_eq!(garde(&["OK"]), "OK");
        assert_eq!(garde(&["|", "+"]), "");
        let mut fleche = mot("Vv", 0., 0.);
        fleche.confiance = Some(51);
        assert_eq!(sans_icone(vec![fleche.clone()]), []);
        let lus = sans_icone(vec![fleche, mot("Exporter", 0., 0.)]);
        assert_eq!(lus.len(), 1);
    }
}
