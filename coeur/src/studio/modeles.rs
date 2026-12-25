//! Les modèles qu'un projet garde pour lui : sous quel nom, et ce qu'on en voit sans rien
//! ouvrir (ADR 0082). Le disque est l'affaire de l'application.
use super::*;

/// Ce que porte une composition faite sans projet.
const SANS_PROJET: &str = "local";
/// Ce qu'un nom de projet garde de lisible devant son empreinte.
const LISIBLE: usize = 40;

/// Un nom de modèle, de catégorie ou de projet qui peut nommer un fichier sur les trois
/// systèmes. Un identifiant ne sort d'aucun dossier ; Windows réserve en plus `CON`, `NUL`,
/// `COM1`…
pub fn nom_rangeable(nom: &str) -> bool {
    identifiant(nom) && crate::bibliotheque::nom_de_projet(nom).is_some()
}

/// Le nom que porte dans le Studio un projet de la bibliothèque. `Acme` reste `Acme`. Un nom
/// que le format n'admet pas, `Client A`, garde ses lettres et prend l'empreinte du vrai nom :
/// sans elle, `Client A` et `Client-A` auraient les mêmes modèles, et tous les projets dont le
/// nom porte une espace ou un accent seraient « sans projet ».
pub fn projet_du_studio(bibliotheque: &str) -> String {
    if nom_rangeable(bibliotheque) && !bibliotheque.eq_ignore_ascii_case(SANS_PROJET) {
        return bibliotheque.to_owned();
    }
    let mut lisible = String::new();
    for c in bibliotheque.chars() {
        let mut simple = c.to_string();
        if !c.is_ascii() {
            simple = crate::classement::normaliser(&simple);
            if c.is_uppercase() {
                simple.make_ascii_uppercase();
            }
        }
        if !simple.is_empty() && simple.bytes().all(|c| c.is_ascii_alphanumeric()) {
            lisible.push_str(&simple);
        } else if !lisible.is_empty() && !lisible.ends_with('-') {
            lisible.push('-');
        }
    }
    if !lisible.starts_with(|c: char| c.is_ascii_alphabetic()) {
        lisible.insert_str(0, "p-");
    }
    lisible.truncate(LISIBLE);
    // La casse ne distingue pas deux projets : macOS et Windows n'en font qu'un dossier.
    let empreinte = empreinte_sha256(bibliotheque.to_lowercase().as_bytes());
    format!("{}-{}", lisible.trim_end_matches('-'), &empreinte[..8])
}

impl Composition {
    /// Une composition neuve pour `projet`, tirée d'un modèle : elle en retient le nom et la
    /// révision, et plus rien ne l'y relie ensuite.
    pub fn depuis_le_modele(&self, projet: &str) -> Projet {
        let mut p = self.modele();
        p.actuel.projet = projet.to_owned();
        p.actuel.nom = Projet::default().actuel.nom;
        p
    }
    /// Le premier visuel en petit : le fond de la charte, et une forme par emplacement. Aucun
    /// contenu n'est lu : ni capture, ni texte, ni adresse n'y entrent, même si la composition
    /// en porte encore.
    pub fn vignette(&self, max: [u32; 2]) -> Option<ImageRvba> {
        let k = self.cles().into_iter().next()?;
        let grand = self.formats.first()?;
        let c = &self.charte;
        let echelle = (max[0] as f32 / grand.largeur as f32)
            .min(max[1] as f32 / grand.hauteur as f32)
            .min(1.);
        // Le format n'admet rien sous 64 pixels : un bandeau très plat s'étire un peu.
        let cote = |v: u32| ((v as f32 * echelle).round() as u32).max(64);
        let (largeur, hauteur) = (cote(grand.largeur), cote(grand.hauteur));
        let mut formes = vec![];
        for (b, z) in self.places(&k).ok()? {
            // Les bords se réduisent chacun de leur côté : rien ne dépasse d'un arrondi.
            let bord = |v: u32, de: u32, a: u32| {
                let v = u64::from(v.min(de)) * u64::from(a) + u64::from(de / 2);
                (v / u64::from(de)) as u32
            };
            let x = bord(z.x, grand.largeur, largeur);
            let y = bord(z.y, grand.hauteur, hauteur);
            let z = RectPx {
                x,
                y,
                largeur: bord(z.x + z.largeur, grand.largeur, largeur) - x,
                hauteur: bord(z.y + z.hauteur, grand.hauteur, hauteur) - y,
            };
            if b.nature.texte() {
                // Une ligne au corps du texte, à la place où il viendra.
                let corps = b.corps.unwrap_or(if b.nature == Nature::Titre {
                    c.titre
                } else {
                    c.legende
                });
                let epaisseur = ((corps as f32 * echelle) as u32).max(4).min(z.hauteur);
                let ligne = RectPx {
                    y: z.y + (z.hauteur - epaisseur) / 2,
                    largeur: z.largeur / 4 * 3,
                    hauteur: epaisseur,
                    ..z
                };
                formes.push((ligne, b.teinte.unwrap_or(c.couleurs[2])));
            } else if b.nature == Nature::Forme {
                formes.push((z, b.teinte.unwrap_or(c.couleurs[4])));
            } else {
                // Un liseré, pour que deux images qui se recouvrent se distinguent.
                formes.push((z, c.couleurs[4]));
                if z.largeur > 6 && z.hauteur > 6 {
                    let dedans = RectPx {
                        x: z.x + 1,
                        y: z.y + 1,
                        largeur: z.largeur - 2,
                        hauteur: z.hauteur - 2,
                    };
                    formes.push((dedans, b.teinte.unwrap_or(c.couleurs[3])));
                }
            }
        }
        let mut s = Projet::default().actuel;
        s.charte = Charte {
            coins: (c.coins as f32 * echelle).round() as u32,
            logos: vec![],
            fond: match c.fond {
                Fond::Image(_) => Fond::Uni,
                fond => fond,
            },
            ..c.clone()
        };
        s.formats = vec![Format::nouveau(&grand.nom, largeur, hauteur)];
        let k = s.cles().remove(0);
        for (z, teinte) in formes {
            let id = s.ajouter(0, Nature::Forme, None);
            if let Some(b) = s.pages[0].blocs.last_mut() {
                b.teinte = Some(teinte);
            }
            s.corriger(&k, id).cadre = Some(z);
        }
        Some(s.rendre(&k, &Images::new()).ok()?.image)
    }
}
