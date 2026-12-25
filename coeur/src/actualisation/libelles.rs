//! Un bouton renommé laisse derrière lui une consigne qui dit l'ancien nom. On compare les textes
//! lus avant et après : seuls comptent les libellés que l'étape désigne ou cite. Rien n'est
//! corrigé d'office, l'auteur décide.
use super::*;
use std::ops::Range;

/// Un libellé qui ne se lit plus. `nouveau` : ce qui se lit à sa place, s'il y a quelque chose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Renomme {
    pub ancien: String,
    pub nouveau: Option<String>,
}

/// Jusqu'où un numéro ou une pointe désigne le libellé d'à côté, en pixels.
const PORTEE: f32 = 28.;
/// Un cadre autour d'un tableau ne désigne pas chacune de ses cases.
const AU_PLUS: usize = 3;

struct Libelle {
    texte: String,
    cadre: [f32; 4],
}

fn lettres(s: &str) -> usize {
    s.chars().filter(|c| c.is_alphabetic()).count()
}

/// Les mots d'une ligne, coupés aux grands blancs : un titre de colonne et son voisin ne font
/// pas un libellé. Les signes seuls au bord sont des icônes.
fn libelles(lignes: &[LigneLue]) -> Vec<Libelle> {
    let mut v = vec![];
    for ligne in lignes {
        let mots: Vec<_> = if ligne.mots.is_empty() {
            vec![(ligne.texte.as_str(), ligne.cadre)]
        } else {
            (ligne.mots.iter())
                .map(|m| (m.texte.as_str(), m.cadre))
                .collect()
        };
        let mut debut = 0;
        for i in 1..=mots.len() {
            let coupe = i == mots.len() || {
                let ([x, _, l, h], b) = (mots[i - 1].1, mots[i].1);
                b[0] - x - l > 1.2 * h.max(b[3])
            };
            if !coupe {
                continue;
            }
            let signe =
                |m: &&(&str, [f32; 4])| m.0.chars().filter(|c| c.is_alphanumeric()).count() < 2;
            let mut suite = &mots[debut..i];
            debut = i;
            while suite.first().is_some_and(|m| signe(&m)) {
                suite = &suite[1..];
            }
            while suite.last().is_some_and(|m| signe(&m)) {
                suite = &suite[..suite.len() - 1];
            }
            let (Some(a), Some(b)) = (suite.first(), suite.last()) else {
                continue;
            };
            let haut = suite.iter().map(|m| m.1[1]).fold(f32::MAX, f32::min);
            let bas = suite.iter().map(|m| m.1[1] + m.1[3]).fold(0., f32::max);
            v.push(Libelle {
                texte: suite.iter().map(|m| m.0).collect::<Vec<_>>().join(" "),
                cadre: [a.1[0], haut, b.1[0] + b.1[2] - a.1[0], bas - haut],
            });
        }
    }
    v
}

fn entre(texte: &str, r: &Range<usize>) -> bool {
    !texte[..r.start]
        .chars()
        .next_back()
        .is_some_and(char::is_alphanumeric)
        && !texte[r.end..]
            .chars()
            .next()
            .is_some_and(char::is_alphanumeric)
}

/// Où `texte` cite `libelle`, en mots entiers. La casse peut changer.
pub fn citation(texte: &str, libelle: &str) -> Option<Range<usize>> {
    if libelle.is_empty() {
        return None;
    }
    texte.char_indices().find_map(|(debut, _)| {
        let mut cherche = libelle.chars().flat_map(char::to_lowercase);
        let mut fin = debut;
        for c in texte[debut..].chars() {
            for p in c.to_lowercase() {
                match cherche.next() {
                    Some(q) if p == q => {}
                    Some(_) => return None,
                    None => {
                        return Some(debut..fin).filter(|r| entre(texte, r));
                    }
                }
            }
            fin += c.len_utf8();
        }
        cherche
            .next()
            .is_none()
            .then_some(debut..fin)
            .filter(|r| entre(texte, r))
    })
}

/// Deux lectures du même mot diffèrent parfois d'un accent ou d'une virgule.
fn semblables(a: &str, b: &str) -> bool {
    let net = |s: &str| -> Vec<char> {
        (s.chars().flat_map(char::to_lowercase))
            .filter(|c| c.is_alphanumeric())
            .collect()
    };
    let (a, b) = (net(a), net(b));
    let mut ligne: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut coin = ligne[0];
        ligne[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cout = (coin + usize::from(ca != cb)).min(ligne[j].min(ligne[j + 1]) + 1);
            coin = std::mem::replace(&mut ligne[j + 1], cout);
        }
    }
    ligne[b.len()] * 5 <= a.len().max(b.len())
}

/// La distance de deux rectangles : nulle quand ils se touchent.
fn separation([x, y, l, h]: [f32; 4], [a, b, c, d]: [f32; 4]) -> f32 {
    let dx = (a - x - l).max(x - a - c).max(0.);
    let dy = (b - y - h).max(y - b - d).max(0.);
    dx.hypot(dy)
}

/// Les libellés que cette annotation désigne : ceux qu'elle entoure, sinon le plus proche.
fn vises(a: &Annotation, origine: (f32, f32), libelles: &[Libelle]) -> Vec<usize> {
    let depuis = |r: Rect| [r.x - origine.0, r.y - origine.1, r.largeur, r.hauteur];
    let entoure = match a {
        Annotation::Masque { .. } | Annotation::Crayon { .. } => return vec![],
        Annotation::Rectangle { zone, .. }
        | Annotation::Ellipse { zone, .. }
        | Annotation::Projecteur { zone, .. } => Some(depuis(*zone)),
        Annotation::Loupe { zone, .. } => Some([
            zone.x as f32 - origine.0,
            zone.y as f32 - origine.1,
            zone.largeur as f32,
            zone.hauteur as f32,
        ]),
        _ => None,
    };
    if let Some([x, y, l, h]) = entoure {
        let dedans: Vec<_> = (libelles.iter().enumerate())
            .filter(|(_, v)| {
                let [a, b, c, d] = v.cadre;
                (x..=x + l).contains(&(a + c / 2.)) && (y..=y + h).contains(&(b + d / 2.))
            })
            .map(|(i, _)| i)
            .collect();
        if !dedans.is_empty() {
            return if dedans.len() <= AU_PLUS {
                dedans
            } else {
                vec![]
            };
        }
    }
    let ici = match a {
        Annotation::Etape { .. } => a.boite().map(depuis),
        _ => cible(a).map(|p| [p.x - origine.0, p.y - origine.1, 0., 0.]),
    };
    let Some(ici) = ici else { return vec![] };
    (libelles.iter().enumerate())
        .map(|(i, v)| (i, separation(ici, v.cadre)))
        .filter(|(_, d)| *d <= PORTEE)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
        .into_iter()
        .collect()
}

/// Les libellés de l'ancienne capture que l'étape désigne ou cite, et qui ne se lisent plus dans
/// la nouvelle. `cites` : la consigne et les textes posés sur l'image. `k` : l'échelle entre les
/// deux captures.
pub fn renommes(
    d: &Document,
    cites: &[&str],
    avant: &[LigneLue],
    apres: &[LigneLue],
    k: f32,
) -> Vec<Renomme> {
    let (anciens, nouveaux) = (libelles(avant), libelles(apres));
    let z = d.zone_gardee();
    let origine = (z.x as f32, z.y as f32);
    let mut retenus: Vec<Libelle> = vec![];
    for (i, l) in anciens.iter().enumerate() {
        if lettres(&l.texte) < 3 {
            continue;
        }
        let vise = (d.annotations.iter()).any(|a| vises(a, origine, &anciens).contains(&i));
        if vise || cites.iter().any(|t| citation(t, &l.texte).is_some()) {
            retenus.push(Libelle {
                texte: l.texte.clone(),
                cadre: l.cadre,
            });
        }
    }
    let mut v: Vec<Renomme> = vec![];
    for l in retenus {
        let present = nouveaux
            .iter()
            .any(|n| semblables(&n.texte, &l.texte) || citation(&n.texte, &l.texte).is_some());
        if present || v.iter().any(|r| r.ancien == l.texte) {
            continue;
        }
        let ici = l.cadre.map(|v| v * k);
        let nouveau = (nouveaux.iter())
            .filter(|n| {
                lettres(&n.texte) >= 2
                    && separation(ici, n.cadre) == 0.
                    && !anciens.iter().any(|a| semblables(&a.texte, &n.texte))
            })
            .map(|n| n.texte.clone())
            .next();
        v.push(Renomme {
            ancien: l.texte,
            nouveau,
        });
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lue(mots: &[(&str, f32)], y: f32) -> LigneLue {
        let mots: Vec<_> = (mots.iter())
            .map(|&(texte, x)| crate::MotLu {
                confiance: None,
                texte: texte.into(),
                cadre: [x, y, texte.chars().count() as f32 * 8., 14.],
            })
            .collect();
        LigneLue {
            texte: String::new(),
            cadre: mots[0].cadre,
            mots,
        }
    }
    fn page(bouton: &[(&str, f32)]) -> Vec<LigneLue> {
        vec![
            lue(&[("Factures", 20.)], 20.),
            lue(bouton, 104.),
            lue(
                &[("Numéro", 20.), ("Client", 200.), ("Montant", 400.)],
                160.,
            ),
            lue(&[("Atelier", 200.), ("Dubois", 262.)], 200.),
        ]
    }
    fn document(annotations: &[serde_json::Value]) -> Document {
        let png = crate::encoder_png(&ImageRvba::new(1, 1, vec![255; 4]).unwrap()).unwrap();
        let (mut d, _) = Document::nouveau("capture.png", &png).unwrap();
        (d.origine.largeur, d.origine.hauteur) = (1000, 560);
        for a in annotations {
            d.annotations
                .push(serde_json::from_value(a.clone()).unwrap());
        }
        d
    }
    fn cadre(x: f32, y: f32, l: f32, h: f32) -> serde_json::Value {
        serde_json::json!({ "type": "rectangle", "trace": { "couleur": "#e5484d", "epaisseur": 3.0 },
            "zone": { "x": x, "y": y, "largeur": l, "hauteur": h } })
    }
    fn change(ancien: &str, nouveau: Option<&str>) -> Renomme {
        Renomme {
            ancien: ancien.into(),
            nouveau: nouveau.map(Into::into),
        }
    }

    /// Le bouton cité par la consigne, ou seulement désigné par une annotation, change de nom.
    #[test]
    fn un_bouton_renomme_se_dit_avec_ses_deux_noms() {
        // La flèche du bouton se lit « Y ».
        let avant = page(&[("Y", 856.), ("Exporter", 879.)]);
        let apres = page(&[("¥", 830.), ("Télécharger", 850.)]);
        let attendu = [change("Exporter", Some("Télécharger"))];
        let nu = document(&[]);
        assert_eq!(
            renommes(&nu, &["Clique sur Exporter."], &avant, &apres, 1.),
            attendu
        );
        let numero = serde_json::json!({ "type": "etape", "numero": 3, "centre": [838.0, 90.0],
            "taille": 34.0, "forme": "cercle", "couleur": "#e5484d" });
        for a in [cadre(832., 80., 136., 60.), numero] {
            assert_eq!(renommes(&document(&[a]), &[], &avant, &apres, 1.), attendu);
        }
        // À 2×, la place suit l'échelle.
        let mut double = apres.clone();
        for m in double.iter_mut().flat_map(|l| &mut l.mots) {
            m.cadre = m.cadre.map(|v| v * 2.);
        }
        assert_eq!(
            renommes(&nu, &["exporter la liste"], &avant, &double, 2.),
            attendu
        );
        // Rien à sa place : il ne se lit plus, sans nouveau nom.
        let sans = [&avant[..1], &avant[2..]].concat();
        let perdu = [change("Exporter", None)];
        assert_eq!(
            renommes(&nu, &["Clique sur Exporter."], &avant, &sans, 1.),
            perdu
        );
    }

    /// Ni un bouton déplacé, ni une lecture un peu différente, ni les données d'un tableau, ni un
    /// libellé que l'étape ne montre pas.
    #[test]
    fn ce_qui_n_est_pas_un_nouveau_nom_se_tait() {
        let avant = page(&[("Exporter", 879.)]);
        let tait = |d: &Document, cites: &[&str], apres: &[LigneLue]| {
            assert_eq!(renommes(d, cites, &avant, apres, 1.), []);
        };
        let nu = document(&[]);
        let mut deplace = avant.clone();
        deplace[1].mots[0].cadre = [240., 520., 64., 14.];
        tait(&nu, &["Clique sur Exporter."], &deplace);
        tait(
            &nu,
            &["Clique sur Exporter."],
            &page(&[("Exporter,", 879.)]),
        );
        tait(
            &nu,
            &["Clique sur Exporter."],
            &page(&[("Exporter", 879.), ("CSV", 950.)]),
        );
        // Le mot « exportation » n'est pas une citation d'« Exporter ».
        tait(
            &nu,
            &["Lance l'exportation."],
            &page(&[("Télécharger", 850.)]),
        );
        // Un cadre autour du tableau : ses clients changent, son sens non.
        let mut donnees = avant.clone();
        donnees[3] = lue(&[("Garage", 200.), ("Lambert", 254.)], 200.);
        tait(
            &document(&[cadre(10., 150., 600., 80.)]),
            &["Lis la liste."],
            &donnees,
        );
    }

    #[test]
    fn une_citation_se_trouve_en_mots_entiers() {
        assert_eq!(
            citation("Clique sur « Exporter ».", "exporter"),
            Some(14..22)
        );
        assert_eq!(citation("ÉCRAN Été", "été"), Some(7..12));
        assert_eq!(citation("Réexporter", "exporter"), None);
        assert_eq!(citation("Exporter", "Exporter la liste"), None);
        assert_eq!(citation("texte", ""), None);
    }
}
