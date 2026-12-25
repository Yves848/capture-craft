//! La fenêtre du lecteur contre l'image du résultat. L'image porte ce que la notice y a ajouté :
//! un cadre, une ombre, des flèches, des numéros. On compare le contenu seul, sans rien tolérer
//! dans ce qui se compare. Quand on ne peut pas conclure, on dit pourquoi.
use super::*;
use crate::{
    capture::ciblee::{self, Empechement},
    fichiers, plateforme,
};
use ccraft_coeur::{
    Annotation, Bord, ImageRvba, RectPx,
    comparaison::dimensions,
    decoder_png, empreinte_sha256,
    guide::{Guide, langues::ImageLue, parcours::Parcours},
};

/// Pourquoi la vérification n'a pas de réponse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Raison {
    /// Aucune fenêtre à proposer. Le système refuse peut-être la capture : il le dit.
    SansFenetre,
    Fenetre(Empechement),
    /// L'image du résultat manque dans cette version du guide, ou n'est plus celle choisie.
    Reference,
    /// L'image du résultat est masquée là où la fenêtre se compare.
    Masque,
    /// La taille du contenu de référence, puis celle de la fenêtre.
    Taille([u32; 2], [u32; 2]),
    /// Les zones gardées ne laissent rien à comparer.
    Zone,
}
impl Raison {
    pub(super) fn dite(self) -> String {
        let t = &tr().lecture_guide;
        match self {
            Raison::SansFenetre => ciblee::refus().unwrap_or_else(|| t.sans_fenetre.into()),
            Raison::Fenetre(e) => t.empechements[e as usize].into(),
            Raison::Reference => t.sans_reference.into(),
            Raison::Masque => t.reference_masquee.into(),
            Raison::Taille(a, b) => (t.autre_taille)(a, b),
            Raison::Zone => t.rien_a_comparer.into(),
        }
    }
}

/// Aucun système n'arrondit davantage ses fenêtres, en points. Un cadre choisi par l'auteur le
/// peut : ce qu'il cache alors se compare quand même.
const RAYON_MAX: f32 = 28.;

/// Le contenu de l'image du résultat, sans ce que la notice y a ajouté.
pub(super) struct Contenu {
    pub image: ImageRvba,
    /// Où ce contenu commence dans l'image du guide, où se tracent les zones.
    pub coin: [u32; 2],
    /// Les pixels du contenu pour un de l'image du guide, que l'auteur peut réduire à 1×.
    pub facteur: f64,
    /// Le rayon des coins de son cadre, en pixels du contenu.
    pub rayon: f32,
    pub masquee: bool,
    /// L'image n'appartient qu'à une langue : les zones du parcours sont tracées sur une autre.
    pub propre: bool,
}

pub(super) fn contenu(dir: &Path, g: &Guide, lue: &ImageLue) -> Result<Contenu, Raison> {
    let etape = g.etapes.iter().find(|e| e.id == lue.dossier);
    // Une image propre à la langue a vu ses masques contrôlés avec sa traduction.
    if etape.is_some_and(|e| e.masque_a_controler()) {
        return Err(Raison::Masque);
    }
    let propre = etape.is_none();
    let dossier = dir.join(&lue.dossier);
    let absente = |_| Raison::Reference;
    let rendu = fs::read(dossier.join("rendu.png")).map_err(|_| Raison::Reference)?;
    let visible = decoder_png(&rendu).map_err(|_| Raison::Reference)?.image;
    if lue.capture.document.is_none() {
        if empreinte_sha256(&rendu) != lue.capture.rendu {
            return Err(Raison::Reference);
        }
        return Ok(Contenu {
            image: visible,
            coin: [0; 2],
            facteur: 1.,
            rayon: 0.,
            masquee: false,
            propre,
        });
    }
    let ouvert = fichiers::ouvrir(&dossier.join("capture.json")).map_err(absente)?;
    let mut doc = ouvert.document;
    if !lue.capture.verifier(Some(&doc), &ouvert.png, &rendu) {
        return Err(Raison::Reference);
    }
    let cadre = doc.cadre.take();
    doc.annotations.retain(Annotation::est_un_masque);
    doc.objets.clear();
    doc.cotes.clear();
    doc.illustration = None;
    let image = ccraft_coeur::OrigineChargee::charger(&doc.origine, &ouvert.png)
        .and_then(|o| o.aplatir(&doc))
        .map_err(|_| Raison::Reference)?;
    let [l, h] = dimensions(&image);
    let rayon = match cadre.as_ref().map(|c| &c.bord) {
        Some(Bord::Arrondi { rayon }) => *rayon as f32,
        _ => 0.,
    };
    let emprise = cadre.map_or_else(
        || ccraft_coeur::Emprise::sans_cadre(l, h),
        |c| c.emprise(l, h),
    );
    Ok(Contenu {
        image,
        coin: [emprise.x, emprise.y],
        facteur: f64::from(emprise.largeur) / f64::from(visible.largeur().max(1)),
        rayon,
        masquee: !doc.annotations.is_empty(),
        propre,
    })
}

/// Le coin arrondi d'une fenêtre laisse voir le bureau : ce pixel n'en fait pas partie. Le
/// lissage du bord compte pour un pixel de plus.
fn au_coin([x, y]: [u32; 2], [l, h]: [u32; 2], rayon: f32) -> bool {
    let vers_le_coin = |v: u32, cote: u32| rayon - (v.min(cote - 1 - v) as f32 + 0.5);
    let (a, b) = (vers_le_coin(x, l), vers_le_coin(y, h));
    a > 0. && b > 0. && a.hypot(b) > rayon - 1.5
}

/// Les pixels que la fenêtre perd à ses coins, chez l'auteur ou chez le lecteur.
pub(super) fn rayon_des_coins(r: &Contenu, echelle: f64) -> f32 {
    let k = echelle as f32;
    (plateforme::rayon_des_fenetres() * k).max(r.rayon.min(RAYON_MAX * k))
}

/// La fenêtre montre-t-elle le contenu de la référence ? Chaque pixel comparé est égal, ou la
/// réponse est non. Une zone tracée à la main peut commencer à `ecart` pixels du bord de la
/// fenêtre : ce qu'elle a en trop, ou en moins, ne se compare pas.
pub(super) fn montre(
    r: &Contenu,
    fenetre: &ImageRvba,
    p: &Parcours,
    ecart: u32,
    rayon: f32,
) -> Result<bool, Raison> {
    let (avant, apres) = (dimensions(&r.image), dimensions(fenetre));
    if (0..2).any(|i| avant[i].abs_diff(apres[i]) > 2 * ecart) {
        return Err(Raison::Taille(avant, apres));
    }
    // Du repère de l'image du guide à celui du contenu. Une zone à garder s'étend au pixel
    // entamé, une zone à ignorer s'y arrête : l'arrondi ne relâche rien.
    let ramener = |z: &RectPx, garder: bool| {
        let cote = |debut: u32, taille: u32, coin: u32, max: u32| {
            let a = f64::from(debut) * r.facteur - f64::from(coin);
            let b = (f64::from(debut) + f64::from(taille)) * r.facteur - f64::from(coin);
            let (a, b) = if garder {
                (a.floor(), b.ceil())
            } else {
                (a.ceil(), b.floor())
            };
            let borner = |v: f64| v.clamp(0., f64::from(max)) as u32;
            borner(a)..borner(b)
        };
        [
            cote(z.x, z.largeur, r.coin[0], avant[0]),
            cote(z.y, z.hauteur, r.coin[1], avant[1]),
        ]
    };
    // Sur l'image d'une autre langue, elles tomberaient à côté et cacheraient une différence :
    // tout s'y compare.
    let zones = (!r.propre).then_some(p);
    let ignorees: Vec<_> = (zones.iter().flat_map(|p| &p.ignorer))
        .map(|z| ramener(z, false))
        .collect();
    let stricte = zones
        .and_then(|p| p.zone.as_ref())
        .map(|z| ramener(z, true));
    if stricte.as_ref().is_some_and(|[x, y]| {
        x.is_empty()
            || y.is_empty()
            || ignorees.iter().any(|[a, b]| {
                a.start < x.end && x.start < a.end && b.start < y.end && y.start < b.end
            })
    }) {
        return Err(Raison::Zone);
    }
    let ignore = |x, y| {
        ignorees
            .iter()
            .any(|[a, b]| a.contains(&x) && b.contains(&y))
    };
    let ecart = ecart as i32;
    let mut places: Vec<_> = (-ecart..=ecart)
        .flat_map(|dy| (-ecart..=ecart).map(move |dx| (dx, dy)))
        .collect();
    places.sort_by_key(|(dx, dy)| dx.abs() + dy.abs());
    let mut comparable = false;
    'place: for (dx, dy) in places {
        let commune = |cote: usize, d: i32| {
            let fin = (i64::from(apres[cote]) - i64::from(d)).clamp(0, i64::from(avant[cote]));
            d.min(0).unsigned_abs()..fin as u32
        };
        let (xs, ys) = (commune(0, dx), commune(1, dy));
        // La fenêtre et la zone finissent au même bord, à l'écart permis près.
        if xs.len() as u32 + ecart as u32 * 2 < avant[0].max(apres[0])
            || ys.len() as u32 + ecart as u32 * 2 < avant[1].max(apres[1])
            || stricte.as_ref().is_some_and(|[x, y]| {
                x.start < xs.start || x.end > xs.end || y.start < ys.start || y.end > ys.end
            })
        {
            continue;
        }
        let mut compares = 0u64;
        for y in ys {
            for x in xs.clone() {
                let u = [(x as i32 + dx) as u32, (y as i32 + dy) as u32];
                if ignore(x, y) || au_coin(u, apres, rayon) {
                    continue;
                }
                if r.image.pixel(x, y) != fenetre.pixel(u[0], u[1]) {
                    comparable = true;
                    continue 'place;
                }
                compares += 1;
            }
        }
        if compares > 0 {
            return Ok(true);
        }
    }
    if !comparable {
        return Err(Raison::Zone);
    }
    if r.masquee {
        return Err(Raison::Masque);
    }
    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::super::numeros::tests::{Banc, etape};
    use super::*;
    use crate::{actualisation::Prise, cadres};
    use ccraft_coeur::{FormeEtape, Point};

    const RAYON: u32 = 12;

    /// Une fenêtre de l'essai : un fond, un titre, un bouton. `etat` change une ligne.
    fn fenetre(l: u32, h: u32, etat: u8) -> ImageRvba {
        let pixels = (0..h)
            .flat_map(|y| {
                (0..l).flat_map(move |x| match (x, y) {
                    (30..=180, 20..=34) if (x / 3 + y / 5) % 2 == 0 => [30, 30, 30, 255],
                    (30..=150, 90..=100) if (x / 4 + y / 3) % 2 == 0 => [etat, 40, 60, 255],
                    (500..=639, 90..=129) => [48, 98, 220, 255],
                    _ => [245, 246, 250, 255],
                })
            })
            .collect();
        ImageRvba::new(l, h, pixels).unwrap()
    }
    /// La même, telle que l'écran figé la donne : le bureau se voit aux coins arrondis, et une
    /// zone tracée à la main commence à `dx`, `dy` de son bord.
    fn figee(f: &ImageRvba, [dx, dy]: [i32; 2], [l, h]: [u32; 2]) -> ImageRvba {
        let taille = dimensions(f);
        let pixels = (0..h as i32)
            .flat_map(|y| (0..l as i32).map(move |x| [x + dx, y + dy]))
            .flat_map(|[u, v]| {
                let dedans = u >= 0 && v >= 0 && u < taille[0] as i32 && v < taille[1] as i32;
                let vers = |v: i32, cote: u32| {
                    let bord = v.min(cote as i32 - 1 - v) as f32 + 0.5;
                    (RAYON as f32 - bord).max(0.)
                };
                let coin = vers(u, taille[0]).hypot(vers(v, taille[1])) > RAYON as f32;
                if !dedans || coin {
                    [12, 90, 40, 255]
                } else {
                    f.pixel(u as u32, v as u32)
                }
            })
            .collect();
        ImageRvba::new(l, h, pixels).unwrap()
    }
    /// Une étape gardée dans le guide, et ce que la vérification en tire.
    fn gardee(nom: &str, prise: Prise) -> (Banc, Contenu) {
        let mut e = etape(1, &[]);
        e.variante = Some(prise);
        let b = Banc::nouveau(nom, vec![e]);
        let v = b.d.atelier.version.as_ref().unwrap();
        let r = contenu(&v.dossier, &v.guide, &ImageLue::de(&v.guide.etapes[0]))
            .unwrap_or_else(|raison| panic!("{raison:?}"));
        (b, r)
    }
    /// La capture d'une fenêtre, aux réglages d'origine : cadre arrondi, ombre, marge.
    fn capturee(f: &ImageRvba) -> Prise {
        let mut p = Prise::image(&figee(f, [0, 0], dimensions(f))).unwrap();
        p.document.cadre = Some(cadres::de_fenetre(RAYON as f32, 1.));
        p
    }
    fn vue(r: &Contenu, f: &ImageRvba, p: &Parcours) -> Result<bool, Raison> {
        montre(r, f, p, 2, r.rayon)
    }

    /// 114.7 : la fenêtre capturée normalement porte un cadre, une ombre et, dans une notice,
    /// un numéro. La fenêtre inchangée est reconnue ; un seul pixel de différence la refuse.
    #[test]
    fn une_fenetre_capturee_avec_son_cadre_se_reconnait() {
        let f = fenetre(700, 420, 0);
        let mut prise = capturee(&f);
        prise.document.annotations.push(Annotation::Etape {
            numero: 1,
            centre: Point::new(300., 200.),
            taille: 24.,
            forme: FormeEtape::Cercle,
            couleur: ccraft_coeur::Couleur::opaque(200, 0, 0),
            ombre: false,
        });
        let (b, r) = gardee("cadre", prise);
        let v = b.d.atelier.version.as_ref().unwrap();
        let visible = fs::read(v.dossier.join(&v.guide.etapes[0].id).join("rendu.png")).unwrap();
        assert_ne!(
            dimensions(&decoder_png(&visible).unwrap().image),
            [700, 420]
        );
        let p = Parcours::default();
        assert_eq!(vue(&r, &f, &p), Ok(true));
        assert_eq!(vue(&r, &fenetre(700, 420, 9), &p), Ok(false));
        // Redimensionnée : la raison donne les deux tailles, sans le cadre.
        assert_eq!(
            vue(&r, &fenetre(700, 440, 0), &p),
            Err(Raison::Taille([700, 420], [700, 440]))
        );
        // Une zone à ignorer se trace dans l'image du guide, cadre compris.
        let [x, y] = r.coin;
        assert!(x > 0 && y > 0);
        let ligne = RectPx {
            x: x + 30,
            y: y + 90,
            largeur: 121,
            hauteur: 11,
        };
        let ignorer = Parcours {
            ignorer: vec![ligne],
            ..Default::default()
        };
        assert_eq!(vue(&r, &fenetre(700, 420, 9), &ignorer), Ok(true));
        let conflit = Parcours {
            zone: Some(ligne),
            ..ignorer
        };
        assert_eq!(vue(&r, &f, &conflit), Err(Raison::Zone));
        let marge = Parcours {
            zone: Some(RectPx {
                x: 0,
                y: 0,
                largeur: 200,
                hauteur: 200,
            }),
            ..Default::default()
        };
        assert_eq!(vue(&r, &f, &marge), Ok(true), "la zone mord sur la fenêtre");
    }

    /// 114.7 : une zone tracée à la main tombe rarement sur le bord exact. Un ou deux pixels
    /// d'écart se rattrapent, pas trois, et rien de ce qui se compare ne se tolère.
    #[test]
    fn une_zone_tracee_a_un_ou_deux_pixels_pres_se_reconnait() {
        let f = fenetre(700, 420, 0);
        let p = Parcours::default();
        for (n, (coin, taille, attendu)) in [
            ([1, 0], [700, 420], Ok(true)),
            ([-1, 2], [701, 418], Ok(true)),
            ([2, 2], [696, 416], Ok(true)),
            ([3, 0], [697, 420], Ok(false)),
            (
                [0, 0],
                [690, 420],
                Err(Raison::Taille([690, 420], [700, 420])),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let prise = Prise::image(&figee(&f, coin, taille)).unwrap();
            let (_b, r) = gardee(&format!("zone-{n}"), prise);
            assert_eq!(montre(&r, &f, &p, 2, 12.), attendu, "{coin:?} {taille:?}");
            if attendu == Ok(true) {
                let autre = fenetre(700, 420, 9);
                assert_eq!(montre(&r, &autre, &p, 2, 12.), Ok(false), "{coin:?}");
            }
        }
    }

    /// Sous un masque, l'image du guide ne dit pas ce que montrait la fenêtre.
    #[test]
    fn un_masque_empeche_de_conclure_et_le_dit() {
        let f = fenetre(700, 420, 0);
        let mut prise = capturee(&f);
        prise.document.annotations.push(Annotation::Masque {
            zone: ccraft_coeur::ZoneMasque::Rectangle(RectPx {
                x: 28,
                y: 88,
                largeur: 125,
                hauteur: 14,
            }),
            motif: ccraft_coeur::GenreMasque::Pixelisation { grain: 6 },
        });
        let mut e = etape(1, &[]);
        e.variante = Some(prise);
        let b = Banc::nouveau("masque", vec![e]);
        let v = b.d.atelier.version.as_ref().unwrap();
        let mut g = v.guide.clone();
        let lue = ImageLue::de(&g.etapes[0]);
        assert!(matches!(contenu(&v.dossier, &g, &lue), Err(Raison::Masque)));
        g.etapes[0].verifier_masques();
        let r = contenu(&v.dossier, &g, &lue).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(vue(&r, &f, &Parcours::default()), Err(Raison::Masque));
        let [x, y] = r.coin;
        let p = Parcours {
            ignorer: vec![RectPx {
                x: x + 28,
                y: y + 88,
                largeur: 125,
                hauteur: 14,
            }],
            ..Default::default()
        };
        assert_eq!(vue(&r, &f, &p), Ok(true));
    }

    /// L'écran allemand se compare à l'image allemande. Une zone à ignorer tracée sur l'image de
    /// l'étape n'y cache rien : elle n'a pas été tracée là.
    #[test]
    fn l_image_d_une_langue_se_compare_sans_les_zones_d_une_autre() {
        let f = fenetre(700, 420, 0);
        let (b, _) = gardee("langue", capturee(&f));
        let v = b.d.atelier.version.as_ref().unwrap();
        let mut lue = ImageLue::de(&v.guide.etapes[0]);
        let commune = lue.dossier.clone();
        lue.dossier = format!("{commune}/de");
        for f in ["capture.json", "rendu.png", ".originaux/capture.png"] {
            let vers = v.dossier.join(&lue.dossier).join(f);
            fs::create_dir_all(vers.parent().unwrap()).unwrap();
            fs::copy(v.dossier.join(&commune).join(f), vers).unwrap();
        }
        let r = contenu(&v.dossier, &v.guide, &lue).unwrap_or_else(|e| panic!("{e:?}"));
        let ligne = RectPx {
            x: r.coin[0] + 30,
            y: r.coin[1] + 90,
            largeur: 121,
            hauteur: 11,
        };
        let p = Parcours {
            ignorer: vec![ligne],
            ..Default::default()
        };
        assert_eq!(vue(&r, &f, &p), Ok(true));
        assert_eq!(vue(&r, &fenetre(700, 420, 9), &p), Ok(false));
    }
}
