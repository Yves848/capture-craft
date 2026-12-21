//! Accoler une capture à l'un des côtés d'une autre : plusieurs écrans d'une même démarche en
//! une seule image (issue #37, ADR 0036).
//!
//! L'assemblage fait **une nouvelle image d'origine**, les pixels des deux côte à côte, et le
//! document qui la désigne est un document ordinaire : le format ne change pas, et toute
//! version de l'outil qui lit le document le rend assemblé. Les annotations de chacune se
//! décalent avec elle, d'un nombre entier de pixels : un masque couvre, dans l'image
//! assemblée, exactement les pixels qu'il couvrait dans la sienne.
//!
//! La pièce se pose contre le côté choisi, centrée sur l'autre axe ; ce qui reste autour de la
//! plus étroite est transparent — le `fond` d'un cadre le remplit. La base garde son cadre et
//! sa provenance ; la pièce perd les siens : une image n'a qu'un cadre, et qu'une provenance.
//!
//! Le projecteur (issue #44, ADR 0037) voile tout ce qui est hors de ses zones : accolée telle
//! quelle, une capture qui en a un voilerait l'autre, et la marge. Chacune garde donc son voile
//! sur elle seule — voir [`eclairer`]. Un document n'a qu'un voile : celui de la pièce, s'il
//! diffère, prend celui de la base, comme son cadre.

use std::borrow::Cow;

use crate::cadre::PIXELS_MAX;
use crate::rendu::OrigineChargee;
use crate::{
    Annotation, Cote, Couleur, Document, Erreur, ImageRvba, Origine, PointPx, Rect, RectPx,
    Reperes, Silhouette, decouper, empreinte_sha256, encoder_png,
};

/// Ce qu'on accole : une image, et le document qui l'annote s'il y en a un.
#[derive(Clone, Copy, Debug)]
pub struct Piece<'a>(Source<'a>);

#[derive(Clone, Copy, Debug)]
enum Source<'a> {
    Image(&'a ImageRvba),
    Document(&'a Document, &'a OrigineChargee),
}

impl<'a> Piece<'a> {
    /// Une image quelconque, sans document : ses pixels, tels quels.
    pub fn image(image: &'a ImageRvba) -> Piece<'a> {
        Piece(Source::Image(image))
    }

    /// Une capture et son document : son image d'origine et ses annotations. Refusée si
    /// l'image chargée n'est pas celle que le document annote — ses masques tomberaient
    /// ailleurs que sur ce qu'ils cachent.
    pub fn document(document: &'a Document, origine: &'a OrigineChargee) -> Result<Self, Erreur> {
        origine.verifier_pour(document)?;
        // Lu d'un fichier, il l'est déjà ; construit en mémoire, peut-être pas. Un masque qui
        // ne couvre rien dans sa pièce couvrirait, décalé, une autre capture.
        document.valider()?;
        Ok(Piece(Source::Document(document, origine)))
    }
}

/// Ce qu'une capture apporte à un assemblage : les pixels de ce qui en reste, et ses
/// annotations, mesurées depuis le coin de ces pixels.
struct Apport<'a> {
    image: Cow<'a, ImageRvba>,
    annotations: Cow<'a, [Annotation]>,
    /// Les annotations sont entrées dans les pixels.
    aplaties: bool,
}

/// Ce que `document` apporte. Recadrée, sa capture s'accole telle qu'on la voit (ADR 0059) :
/// rien de ce qui est coupé ne passe dans l'assemblage.
///
/// Les annotations qui tiennent toutes dans ce qui reste s'y ramènent, et restent
/// modifiables. Qu'une seule en dépasse, et elles entrent dans les pixels : un masque à cheval
/// n'a pas d'écriture une fois son coin hors de l'image, une loupe perdrait le détail qu'elle
/// lisait, une flèche coupée reparaîtrait entière sur l'autre capture. Toutes, et pas elle
/// seule : elles se dessinent les unes sur les autres, dans leur ordre.
fn apport<'a>(document: &'a Document, origine: &'a OrigineChargee) -> Result<Apport<'a>, Erreur> {
    if document.illustration.is_some() || !document.cotes.is_empty() {
        return Ok(Apport {
            image: Cow::Owned(origine.aplatir(&Document {
                cadre: None,
                ..document.clone()
            })?),
            annotations: Cow::Borrowed(&[]),
            aplaties: true,
        });
    }
    let Some(zone) = document.rognage else {
        return Ok(Apport {
            image: Cow::Borrowed(origine.image()),
            annotations: Cow::Borrowed(&document.annotations),
            aplaties: false,
        });
    };
    let ramenees: Option<Vec<Annotation>> = document
        .annotations
        .iter()
        .map(|a| ramenee(a, zone))
        .collect();
    Ok(match ramenees {
        Some(annotations) => Apport {
            image: Cow::Owned(decouper(origine.image(), Some(zone))?),
            annotations: Cow::Owned(annotations),
            aplaties: false,
        },
        None => Apport {
            image: Cow::Owned(origine.aplatir(&Document {
                cadre: None,
                ..document.clone()
            })?),
            annotations: Cow::Borrowed(&[]),
            aplaties: true,
        },
    })
}

/// `annotation` mesurée depuis le coin de `zone`, si elle y tient tout entière, avec ce
/// qu'elle lit.
fn ramenee(annotation: &Annotation, zone: RectPx) -> Option<Annotation> {
    let tient = |r: Rect| {
        let (x0, y0) = (zone.x as f32, zone.y as f32);
        r.x >= x0
            && r.y >= y0
            && r.x + r.largeur <= x0 + zone.largeur as f32
            && r.y + r.hauteur <= y0 + zone.hauteur as f32
    };
    let lue = match annotation {
        Annotation::Loupe { zone: lue, .. } => tient(Rect {
            x: lue.x as f32,
            y: lue.y as f32,
            largeur: lue.largeur as f32,
            hauteur: lue.hauteur as f32,
        }),
        _ => true,
    };
    (lue && tient(annotation.boite()?))
        .then(|| annotation.decalee(-i64::from(zone.x), -i64::from(zone.y)))?
}

/// Deux images côte à côte, et où chacune est tombée.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accolement {
    pub image: ImageRvba,
    /// Le coin haut gauche de la base dans l'image assemblée.
    pub base: PointPx,
    /// Celui de la pièce.
    pub piece: PointPx,
}

/// Où se posent la base et la pièce, et la taille de l'image qu'elles font.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub largeur: u32,
    pub hauteur: u32,
    /// Le coin haut gauche de la base dans l'image assemblée.
    pub base: PointPx,
    /// Celui de la pièce.
    pub piece: PointPx,
}

/// La place de chacune, d'après leurs seules tailles : la pièce contre le côté `cote` de la
/// base, centrée sur l'autre axe — au pixel près, le pixel de trop allant à droite ou en
/// bas. Refusé au-delà de ce que l'outil rend, avant qu'aucun pixel ne soit alloué.
pub fn placement(base: (u32, u32), piece: (u32, u32), cote: Cote) -> Result<Placement, Erreur> {
    let (bl, bh) = (u64::from(base.0), u64::from(base.1));
    let (pl, ph) = (u64::from(piece.0), u64::from(piece.1));
    let (largeur, hauteur) = match cote {
        Cote::Haut | Cote::Bas => (bl.max(pl), bh + ph),
        Cote::Gauche | Cote::Droite => (bl + pl, bh.max(ph)),
    };
    if largeur * hauteur > PIXELS_MAX {
        return Err(Erreur::Image(format!(
            "l'image assemblée ferait {largeur} × {hauteur} pixels : c'est plus que ce que \
             l'outil rend"
        )));
    }
    // 2^28 pixels au plus, et aucun côté nul : chaque côté tient dans un u32.
    let (largeur, hauteur) = (largeur as u32, hauteur as u32);
    let centre = |tout: u32, partie: u32| (tout - partie) / 2;
    let (base_en, piece_en) = match cote {
        Cote::Haut => (
            PointPx::new(centre(largeur, base.0), piece.1),
            PointPx::new(centre(largeur, piece.0), 0),
        ),
        Cote::Bas => (
            PointPx::new(centre(largeur, base.0), 0),
            PointPx::new(centre(largeur, piece.0), base.1),
        ),
        Cote::Gauche => (
            PointPx::new(piece.0, centre(hauteur, base.1)),
            PointPx::new(0, centre(hauteur, piece.1)),
        ),
        Cote::Droite => (
            PointPx::new(0, centre(hauteur, base.1)),
            PointPx::new(base.0, centre(hauteur, piece.1)),
        ),
    };
    Ok(Placement {
        largeur,
        hauteur,
        base: base_en,
        piece: piece_en,
    })
}

/// Pose `piece` contre le côté `cote` de `base`, à la place que dit [`placement`] ; le reste
/// est transparent. L'image assemblée garde la densité de la base : elle s'affiche à
/// l'échelle de la capture qu'on annote ; une pièce d'une autre densité garde ses pixels, et
/// paraît donc plus grande ou plus petite.
pub fn accoler(base: &ImageRvba, piece: &ImageRvba, cote: Cote) -> Result<Accolement, Erreur> {
    let place = placement(
        (base.largeur(), base.hauteur()),
        (piece.largeur(), piece.hauteur()),
        cote,
    )?;
    Ok(Accolement {
        image: poser(base, piece, &place)?,
        base: place.base,
        piece: place.piece,
    })
}

fn poser(base: &ImageRvba, piece: &ImageRvba, place: &Placement) -> Result<ImageRvba, Erreur> {
    let largeur = place.largeur as usize;
    let mut octets = vec![0u8; largeur * place.hauteur as usize * 4];
    for (image, en) in [(base, place.base), (piece, place.piece)] {
        let ligne = image.largeur() as usize * 4;
        for (y, source) in image.octets().chunks_exact(ligne).enumerate() {
            let debut = ((en.y as usize + y) * largeur + en.x as usize) * 4;
            octets[debut..debut + ligne].copy_from_slice(source);
        }
    }
    Ok(ImageRvba::new(place.largeur, place.hauteur, octets)?.avec_densite(base.densite()))
}

/// Un document assemblé, et l'image d'origine qu'il désigne : ses octets PNG à écrire, et
/// l'image déjà chargée, son empreinte vérifiée par construction.
#[derive(Clone, Debug)]
pub struct Assemblage {
    pub document: Document,
    pub png: Vec<u8>,
    pub origine: OrigineChargee,
    /// Où sont tombées la base et la pièce.
    pub base: PointPx,
    pub piece: PointPx,
    /// La pièce avait un cadre, que l'assemblage ne reprend pas.
    pub cadre_ecarte: bool,
    /// La pièce ne dit pas la même densité que la capture : elle garde ses pixels, et
    /// paraîtra plus grande ou plus petite qu'elle.
    pub densites_differentes: bool,
    /// La pièce avait un projecteur d'un autre voile que celui de la capture : il prend le
    /// sien, plus léger ou plus dense qu'avant.
    pub voile_change: bool,
    /// Les annotations d'une capture recadrée sont entrées dans l'image : l'une au moins
    /// dépassait de ce qui en reste (ADR 0059). Elles ne se modifient plus.
    pub annotations_aplaties: bool,
}

/// Le voile du premier projecteur de `annotations`, s'il y en a un.
fn voile_de(annotations: &[Annotation]) -> Option<Couleur> {
    annotations.iter().find_map(|a| match a {
        Annotation::Projecteur { voile, .. } => Some(*voile),
        _ => None,
    })
}

/// Les annotations de l'assemblage, la base puis la pièce, décalées — et, si l'une a un
/// projecteur, chacune voilée comme elle l'était seule. Rend aussi si le voile de la pièce a
/// changé.
///
/// Trois gestes, tous sans effet sur ce qui n'a pas de projecteur :
/// - **éclairer** : une zone rectangulaire, ajoutée à la fin, perce le voile sur chaque
///   capture qui n'en avait pas, et sur la marge transparente autour de la plus étroite ;
/// - **ordonner** : le voile se pose au premier projecteur, et voile ce qui vient avant. Ce que
///   la pièce posait avant le sien passe donc devant le reste de la base. Les deux captures
///   ne se recouvrent pas : changer l'ordre de leurs annotations ne change aucun pixel ;
/// - **unifier** : deux voiles différents ne font pas un document ; la pièce prend celui de
///   la base.
fn eclairer(
    mut base: Vec<Annotation>,
    mut piece: Vec<Annotation>,
    place: &Placement,
    tailles: [(u32, u32); 2],
    cote: Cote,
    premiers_visibles: [usize; 2],
) -> (Vec<Annotation>, bool) {
    let (voile_base, voile_piece) = (voile_de(&base), voile_de(&piece));
    let Some(voile) = voile_base.or(voile_piece) else {
        base.extend(piece);
        return (base, false);
    };
    let voile_change = voile_piece.is_some_and(|v| v != voile);
    for a in &mut piece {
        if let Annotation::Projecteur { voile: v, .. } = a {
            *v = voile;
        }
    }
    let [b, p] = premiers_visibles;
    let eclairees = [b < base.len(), p < piece.len()];
    if !eclairees[0] && !eclairees[1] {
        base.extend(piece);
        return (base, voile_change);
    }
    let suite_base = base.split_off(b);
    let suite_piece = piece.split_off(p);
    let mut tout = base;
    tout.extend(piece);
    tout.extend(suite_base);
    tout.extend(suite_piece);

    let rect = |x: u32, y: u32, largeur: u32, hauteur: u32| Rect {
        x: x as f32,
        y: y as f32,
        largeur: largeur as f32,
        hauteur: hauteur as f32,
    };
    let mut zones = Vec::new();
    let coins = [place.base, place.piece];
    for (i, (coin, (largeur, hauteur))) in coins.iter().zip(tailles).enumerate() {
        if !eclairees[i] {
            zones.push(rect(coin.x, coin.y, largeur, hauteur));
        }
        // La marge : ce qui, sur l'autre axe que celui de l'assemblage, borde cette capture.
        if matches!(cote, Cote::Gauche | Cote::Droite) {
            zones.push(rect(coin.x, 0, largeur, coin.y));
            let bas = coin.y + hauteur;
            zones.push(rect(coin.x, bas, largeur, place.hauteur - bas));
        } else {
            zones.push(rect(0, coin.y, coin.x, hauteur));
            let droite = coin.x + largeur;
            zones.push(rect(droite, coin.y, place.largeur - droite, hauteur));
        }
    }
    tout.extend(
        zones
            .into_iter()
            .filter(|z| z.largeur > 0.0 && z.hauteur > 0.0)
            .map(|zone| Annotation::Projecteur {
                zone,
                forme: Silhouette::Rectangle,
                voile,
            }),
    );
    (tout, voile_change)
}

impl Document {
    /// Ce document, sa capture accolée de `piece` du côté `cote`. `origine` est l'image que
    /// désigne ce document. Le document rendu désigne l'image assemblée sous le même nom de
    /// fichier — à qui l'enregistre de le changer —, et porte les annotations de la base
    /// puis celles de la pièce, chacune décalée avec son image ; le cadre et la provenance
    /// sont ceux de la base.
    ///
    /// Refusé si l'image n'est pas celle du document, si l'image assemblée serait trop
    /// grande, ou si le document assemblé ne se rendrait pas — un cadre qui, autour d'elle,
    /// dépasserait ce que l'outil rend.
    pub fn accoler(
        &self,
        origine: &OrigineChargee,
        piece: Piece<'_>,
        cote: Cote,
    ) -> Result<Assemblage, Erreur> {
        origine.verifier_pour(self)?;
        let base = apport(self, origine)?;
        let autre = match &piece.0 {
            Source::Document(d, _) => Some(*d),
            _ => None,
        };
        let (venue, cadre_ecarte) = match piece.0 {
            Source::Image(image) => (
                Apport {
                    image: Cow::Borrowed(image),
                    annotations: Cow::Borrowed(&[]),
                    aplaties: false,
                },
                false,
            ),
            Source::Document(document, origine) => {
                (apport(document, origine)?, document.cadre.is_some())
            }
        };
        let taille = |a: &Apport| (a.image.largeur(), a.image.hauteur());
        let (taille_base, taille_piece) = (taille(&base), taille(&venue));
        let place = placement(taille_base, taille_piece, cote)?;
        // Le cadre de la base entoure l'assemblage : s'il dépasse alors ce que l'outil rend,
        // le refus vient avant d'allouer et d'encoder une image qui ne servirait pas.
        if let Some(cadre) = &self.cadre {
            cadre
                .valider(place.largeur, place.hauteur)
                .map_err(|raison| Erreur::DocumentInvalide(format!("cadre : {raison}")))?;
        }
        let accolement = Accolement {
            image: poser(&base.image, &venue.image, &place)?,
            base: place.base,
            piece: place.piece,
        };
        let decaler = |annotations: &[Annotation], en: PointPx, quoi: &str| {
            annotations
                .iter()
                .enumerate()
                .map(|(i, a)| {
                    a.decalee(en.x.into(), en.y.into()).ok_or_else(|| {
                        Erreur::DocumentInvalide(format!(
                            "annotation n° {} ({}) de {quoi} : décalée de ({}, {}), elle \
                             sortirait de la grille des pixels",
                            i + 1,
                            a.nom(),
                            en.x,
                            en.y
                        ))
                    })
                })
                .collect::<Result<Vec<_>, _>>()
        };
        // eclairer juxtapose les deux préfixes avant projecteur puis les deux
        // suffixes. Deux pièces peuvent avoir employé le même numéro de groupe.
        let debut = |a: &[Annotation], d: Option<&Document>| {
            a.iter()
                .enumerate()
                .position(|(i, v)| {
                    matches!(v, Annotation::Projecteur { .. })
                        && !d
                            .and_then(|doc| doc.objets.get(&i))
                            .is_some_and(|o| o.cache)
                })
                .unwrap_or(a.len())
        };
        let (b, p) = (
            debut(&base.annotations, Some(self)),
            debut(&venue.annotations, autre),
        );
        let mut objets = crate::Objets::new();
        let mut prochain = 0;
        for (doc, taille, est_base) in [
            (Some(self), base.annotations.len(), true),
            (autre, venue.annotations.len(), false),
        ] {
            let Some(doc) = doc else { continue };
            let mut ids = std::collections::BTreeMap::new();
            for (&i, o) in &doc.objets {
                if i >= taille {
                    continue;
                }
                let mut o = o.clone();
                o.groupe = o.groupe.map(|g| {
                    *ids.entry(g).or_insert_with(|| {
                        prochain += 1;
                        prochain
                    })
                });
                let rang = if est_base {
                    if i < b { i } else { i + p }
                } else if i < p {
                    i + b
                } else {
                    i + base.annotations.len()
                };
                objets.insert(rang, o);
            }
        }
        let (annotations, voile_change) = eclairer(
            decaler(&base.annotations, accolement.base, "la capture")?,
            decaler(&venue.annotations, accolement.piece, "la pièce")?,
            &place,
            [taille_base, taille_piece],
            cote,
            [b, p],
        );
        let png = encoder_png(&accolement.image)?;
        let document = Document {
            format: self.format.clone(),
            origine: Origine {
                fichier: self.origine.fichier.clone(),
                sha256: empreinte_sha256(&png),
                largeur: accolement.image.largeur(),
                hauteur: accolement.image.hauteur(),
            },
            provenance: self.provenance.clone(),
            annotations,
            objets,
            cadre: self.cadre.clone(),
            rognage: None,
            illustration: None,
            cotes: vec![],
            reperes: self.reperes_ramenes(accolement.base),
        };
        document.valider()?;
        let origine =
            OrigineChargee::assemblee(document.origine.sha256.clone(), accolement.image.into());
        Ok(Assemblage {
            document,
            png,
            origine,
            base: accolement.base,
            piece: accolement.piece,
            cadre_ecarte,
            densites_differentes: base.image.densite() != venue.image.densite(),
            voile_change,
            annotations_aplaties: base.aplaties || venue.aplaties,
        })
    }

    /// Les repères de la base, une fois ce qui reste de sa capture posé en `coin` : ceux qui
    /// tombent dans ce qui est coupé ne désignent plus rien. Ceux de la pièce n'y sont pas,
    /// comme son cadre.
    pub(crate) fn reperes_ramenes(&self, coin: PointPx) -> Option<Reperes> {
        let zone = self.zone_gardee();
        let ramener = |valeurs: &[f32], debut: u32, cote: u32, coin: u32| {
            valeurs
                .iter()
                .map(|v| v - debut as f32)
                .filter(|v| (0.0..=cote as f32).contains(v))
                .map(|v| v + coin as f32)
                .collect()
        };
        let reperes = self.reperes.as_ref().map(|r| Reperes {
            verticaux: ramener(&r.verticaux, zone.x, zone.largeur, coin.x),
            horizontaux: ramener(&r.horizontaux, zone.y, zone.hauteur, coin.y),
        });
        // Des repères vides ne s'écrivent pas.
        reperes.filter(|r| !r.est_vide())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Cadre, FORMAT, FormeEtape, GenreMasque, Graisse, Ombre, Point, Provenance, Rect, RectPx,
        Trace, ZoneMasque, aplatir,
    };

    const ROUGE: Couleur = Couleur::opaque(229, 72, 77);

    /// Une image dont chaque pixel diffère de ses voisins : un contenu qu'on reconnaît s'il
    /// transparaît.
    fn bruit(largeur: u32, hauteur: u32, sel: u32) -> ImageRvba {
        let mut octets = Vec::new();
        for i in 0..largeur * hauteur {
            let v = crate::alea::melanger(u64::from(i) << 32 | u64::from(sel));
            octets.extend_from_slice(&[v as u8, (v >> 8) as u8, (v >> 16) as u8, 255]);
        }
        ImageRvba::new(largeur, hauteur, octets).unwrap()
    }

    /// Un document pour `image`, et l'image chargée, comme les ouvre l'outil.
    fn capture(image: &ImageRvba, annotations: Vec<Annotation>) -> (Document, OrigineChargee) {
        let png = encoder_png(image).unwrap();
        let (mut document, _) = Document::nouveau("capture.png", &png).unwrap();
        document.annotations = annotations;
        document.valider().unwrap();
        let origine = OrigineChargee::charger(&document.origine, &png).unwrap();
        (document, origine)
    }

    fn masque(x: u32, y: u32, largeur: u32, hauteur: u32, motif: GenreMasque) -> Annotation {
        Annotation::Masque {
            zone: ZoneMasque::Rectangle(RectPx {
                x,
                y,
                largeur,
                hauteur,
            }),
            motif,
        }
    }

    /// De tout : un trait, une forme, un texte, une étape, et les trois masques, chacun dans
    /// son image — rien ne déborde.
    fn de_tout(largeur: u32, hauteur: u32, graine: u32) -> Vec<Annotation> {
        let (l, h) = (largeur as f32, hauteur as f32);
        vec![
            Annotation::Fleche {
                de: Point::new(12.0, 12.0),
                vers: Point::new(l - 10.0, h - 10.0),
                trace: Trace {
                    couleur: ROUGE,
                    epaisseur: 3.0,
                },
                milieu: Some(Point::new(l / 2.0 + 3.5, h / 2.0 - 6.25)),
                double: true,
                profil: Default::default(),
                ombre: false,
            },
            Annotation::Ellipse {
                zone: Rect {
                    x: 6.5,
                    y: 7.0,
                    largeur: l / 3.0,
                    hauteur: h / 4.0,
                },
                trace: Some(Trace {
                    couleur: Couleur::opaque(30, 120, 220),
                    epaisseur: 2.0,
                }),
                fond: None,
                rotation: 0.0,
                ombre: false,
            },
            masque(
                2,
                2,
                9,
                7,
                GenreMasque::Aplat {
                    couleur: Couleur::opaque(0, 0, 0),
                },
            ),
            masque(
                12,
                3,
                10,
                9,
                GenreMasque::Mosaique {
                    couleur: Couleur::opaque(90, 90, 90),
                    grain: 3,
                    graine,
                },
            ),
            masque(4, 14, 12, 8, GenreMasque::Pixelisation { grain: 4 }),
            Annotation::Texte {
                position: Point::new(3.0, h - 22.0),
                texte: "Étape".into(),
                taille: 12.0,
                couleur: ROUGE,
                graisse: Graisse::Grasse,
                contour: Some(Trace {
                    couleur: Couleur::opaque(255, 255, 255),
                    epaisseur: 2.0,
                }),
                fond: None,
                pointe: None,
                alignement: crate::Alignement::Gauche,
                forme: None,
                queue: None,
                bord: None,
                ombre: false,
                rotation: 0.0,
            },
            Annotation::Etape {
                numero: 2,
                centre: Point::new(l - 12.0, 12.0),
                taille: 14.0,
                forme: FormeEtape::Cercle,
                couleur: ROUGE,
                ombre: false,
            },
        ]
    }

    #[test]
    fn la_piece_se_pose_contre_son_cote_centree_sur_l_autre_axe() {
        let base = bruit(10, 6, 1);
        let piece = bruit(4, 3, 2);
        for (cote, taille, base_en, piece_en) in [
            (Cote::Bas, (10, 9), (0, 0), (3, 6)),
            (Cote::Haut, (10, 9), (0, 3), (3, 0)),
            (Cote::Droite, (14, 6), (0, 0), (10, 1)),
            (Cote::Gauche, (14, 6), (4, 0), (0, 1)),
        ] {
            let a = accoler(&base, &piece, cote).unwrap();
            assert_eq!((a.image.largeur(), a.image.hauteur()), taille, "{cote:?}");
            assert_eq!(a.base, PointPx::new(base_en.0, base_en.1), "{cote:?}");
            assert_eq!(a.piece, PointPx::new(piece_en.0, piece_en.1), "{cote:?}");
            // Chaque image, à l'octet, à sa place ; ailleurs, la transparence.
            for y in 0..a.image.hauteur() {
                for x in 0..a.image.largeur() {
                    let dans = |en: PointPx, image: &ImageRvba| {
                        (x >= en.x
                            && y >= en.y
                            && x < en.x + image.largeur()
                            && y < en.y + image.hauteur())
                        .then(|| image.pixel(x - en.x, y - en.y))
                    };
                    let attendu = dans(a.base, &base)
                        .or_else(|| dans(a.piece, &piece))
                        .unwrap_or([0, 0, 0, 0]);
                    assert_eq!(a.image.pixel(x, y), attendu, "{cote:?} ({x}, {y})");
                }
            }
        }
        // La plus étroite des deux est centrée, qu'elle soit la base ou la pièce ; le pixel
        // de trop va à droite.
        let a = accoler(&piece, &base, Cote::Bas).unwrap();
        assert_eq!((a.base, a.piece), (PointPx::new(3, 0), PointPx::new(0, 3)));
        let a = accoler(&bruit(5, 2, 3), &bruit(2, 2, 4), Cote::Haut).unwrap();
        assert_eq!(a.piece, PointPx::new(1, 0));
    }

    #[test]
    fn l_image_assemblee_garde_la_densite_de_la_base() {
        let retina = crate::Densite::depuis_ppp(144.0);
        let base = bruit(4, 4, 1).avec_densite(retina);
        let piece = bruit(4, 4, 2).avec_densite(crate::Densite::depuis_ppp(72.0));
        assert_eq!(
            accoler(&base, &piece, Cote::Bas).unwrap().image.densite(),
            retina
        );
        assert_eq!(
            accoler(&bruit(4, 4, 1), &piece, Cote::Bas)
                .unwrap()
                .image
                .densite(),
            None
        );
        // Le document assemblé le dit, pour que l'éditeur et `ccraft` le disent.
        let (doc, origine) = capture(&base, vec![]);
        let a = doc
            .accoler(&origine, Piece::image(&piece), Cote::Bas)
            .unwrap();
        assert!(a.densites_differentes);
        assert_eq!(a.origine.image().densite(), retina);
        let pareille = bruit(4, 4, 3).avec_densite(retina);
        let a = doc
            .accoler(&origine, Piece::image(&pareille), Cote::Bas)
            .unwrap();
        assert!(!a.densites_differentes);
    }

    #[test]
    fn une_image_assemblee_trop_grande_est_refusee_avant_d_etre_allouee() {
        // 16 384 × 16 384 pixels au plus, comme une image encadrée : la limite passe, un
        // pixel de plus non. `placement` ne lit que des tailles : rien n'est alloué.
        let place = placement((16_383, 16_384), (1, 16_384), Cote::Droite).unwrap();
        assert_eq!((place.largeur, place.hauteur), (16_384, 16_384));
        let erreur = placement((16_384, 16_384), (1, 1), Cote::Droite).unwrap_err();
        assert!(erreur.to_string().contains("16385 × 16384"), "{erreur}");
        // Des côtés qui débordent un u32 se comptent sans déborder.
        let erreur = placement((u32::MAX, 1), (u32::MAX, 1), Cote::Gauche).unwrap_err();
        assert!(matches!(erreur, Erreur::Image(_)), "{erreur}");
        // Et `accoler` passe par là : des images minces, une assemblée trop grande.
        let fil = |l, h| ImageRvba::new(l, h, vec![0; (l * h * 4) as usize]).unwrap();
        let erreur = accoler(&fil(16_384, 1), &fil(1, 16_384), Cote::Droite).unwrap_err();
        assert!(erreur.to_string().contains("16385 × 16384"), "{erreur}");
    }

    /// Une page de notice (issue #44) : une flèche posée avant le projecteur — donc voilée —,
    /// le projecteur, une loupe sur un détail qu'un aplat posé ensuite couvre, une bulle qui
    /// pointe. Rien ne déborde de l'image.
    ///
    /// Projecteur et loupe sont des rectangles : le bord anti-crénelé d'une ellipse dépend de
    /// sa position — tiny-skia calcule ses courbes en flottants —, et l'égalité au pixel près
    /// n'y tient pas. Vu le 2026-11-21 : décalée de 8 pixels, l'ellipse d'un projecteur
    /// rendait 6 pixels de son bord plus clairs de 1 à 35 niveaux.
    fn de_la_notice(largeur: u32, hauteur: u32, voile: Couleur) -> Vec<Annotation> {
        let (l, h) = (largeur as f32, hauteur as f32);
        vec![
            Annotation::Fleche {
                de: Point::new(4.0, h - 4.0),
                vers: Point::new(l / 2.0, h / 2.0),
                trace: Trace {
                    couleur: ROUGE,
                    epaisseur: 2.0,
                },
                milieu: None,
                double: false,
                profil: Default::default(),
                ombre: false,
            },
            Annotation::Projecteur {
                zone: Rect {
                    x: 5.5,
                    y: 4.0,
                    largeur: l / 2.0,
                    hauteur: h / 3.0,
                },
                forme: Silhouette::Rectangle,
                voile,
            },
            Annotation::Loupe {
                zone: RectPx {
                    x: 2,
                    y: 2,
                    largeur: 8,
                    hauteur: 6,
                },
                centre: Point::new(l - 14.0, h - 12.0),
                grossissement: 2,
                forme: Silhouette::Rectangle,
                trace: Trace {
                    couleur: Couleur::opaque(255, 255, 255),
                    epaisseur: 1.0,
                },
                lien: None,
            },
            masque(
                3,
                3,
                4,
                3,
                GenreMasque::Aplat {
                    couleur: Couleur::opaque(0, 0, 0),
                },
            ),
            Annotation::Texte {
                position: Point::new(l / 2.0 - 6.0, 8.0),
                texte: "Ici".into(),
                taille: 10.0,
                couleur: Couleur::opaque(255, 255, 255),
                graisse: Graisse::Grasse,
                contour: None,
                fond: Some(Couleur::opaque(0, 144, 255)),
                pointe: Some(Point::new(6.0, h - 6.0)),
                alignement: crate::Alignement::Gauche,
                forme: None,
                queue: None,
                bord: None,
                ombre: false,
                rotation: 0.0,
            },
        ]
    }

    const VOILE: Couleur = Couleur {
        r: 11,
        v: 13,
        b: 18,
        a: 156,
    };

    /// Le rendu du document assemblé, et celui des deux captures rendues chacune puis
    /// accolées.
    fn rendus(
        (doc_base, origine_base): &(Document, OrigineChargee),
        (doc_piece, origine_piece): &(Document, OrigineChargee),
        cote: Cote,
    ) -> (Assemblage, ImageRvba, ImageRvba) {
        let assemblage = doc_base
            .accoler(
                origine_base,
                Piece::document(doc_piece, origine_piece).unwrap(),
                cote,
            )
            .unwrap();
        let rendu = aplatir(&assemblage.document, &assemblage.png)
            .unwrap()
            .image;
        let attendu = accoler(
            &origine_base.aplatir(doc_base).unwrap(),
            &origine_piece.aplatir(doc_piece).unwrap(),
            cote,
        )
        .unwrap()
        .image;
        (assemblage, rendu, attendu)
    }

    /// Le voile d'un projecteur couvre tout ce qui est hors de ses zones : accolée telle
    /// quelle, la capture qui en a un voilerait l'autre, et la marge. Chacune garde son voile
    /// sur elle seule — qu'il soit à la capture, à la pièce ou aux deux —, la flèche posée
    /// avant le projecteur reste voilée, la loupe montre son détail et la bulle pointe où
    /// elle pointait.
    #[test]
    fn chaque_capture_garde_son_voile_une_fois_accolee() {
        let (base, piece) = (bruit(60, 40, 1), bruit(44, 52, 2));
        let cas = [
            (
                "la capture",
                de_la_notice(60, 40, VOILE),
                de_tout(44, 52, 8),
            ),
            ("la pièce", de_tout(60, 40, 7), de_la_notice(44, 52, VOILE)),
            (
                "les deux",
                de_la_notice(60, 40, VOILE),
                de_la_notice(44, 52, VOILE),
            ),
        ];
        for (qui, a_base, a_piece) in cas {
            let (base, piece) = (capture(&base, a_base), capture(&piece, a_piece));
            for cote in Cote::TOUS {
                let (assemblage, rendu, attendu) = rendus(&base, &piece, cote);
                assert!(rendu == attendu, "projecteur à {qui}, {cote:?}");
                assert!(!assemblage.voile_change);
            }
        }
    }

    #[test]
    fn deux_groupes_homonymes_et_les_projecteurs_caches_restent_independants() {
        let mut base = capture(&bruit(60, 40, 1), de_la_notice(60, 40, VOILE));
        let mut piece = capture(&bruit(44, 52, 2), de_la_notice(44, 52, VOILE));
        for (nom, doc) in [("base", &mut base.0), ("pièce", &mut piece.0)] {
            for i in [0, 4] {
                doc.objets.insert(
                    i,
                    crate::ObjetAnnotation {
                        nom: nom.to_owned(),
                        groupe: Some(1),
                        ..Default::default()
                    },
                );
            }
        }
        base.0.objets.entry(1).or_default().cache = true;
        for cache in [false, true] {
            piece.0.objets.entry(1).or_default().cache = cache;
            let (a, rendu, attendu) = rendus(&base, &piece, Cote::Droite);
            assert!(rendu == attendu);
            let d = a.document;
            let groupes = |nom: &str| {
                d.objets
                    .values()
                    .filter(|o| o.nom == nom)
                    .map(|o| o.groupe.unwrap())
                    .collect::<Vec<_>>()
            };
            assert_eq!(groupes("base"), [1, 1]);
            assert_eq!(groupes("pièce"), [2, 2]);
            for (&i, o) in &d.objets {
                if o.cache {
                    assert!(matches!(d.annotations[i], Annotation::Projecteur { .. }));
                }
            }
        }
    }

    /// Un document n'a qu'un voile : celui de la pièce prend celui de la capture, et
    /// l'assemblage le dit.
    #[test]
    fn la_piece_prend_le_voile_de_la_capture() {
        let leger = Couleur { a: 90, ..VOILE };
        let (base, piece) = (bruit(60, 40, 1), bruit(44, 52, 2));
        let base = capture(&base, de_la_notice(60, 40, VOILE));
        let piece_legere = capture(&piece, de_la_notice(44, 52, leger));
        let piece_dense = capture(&piece, de_la_notice(44, 52, VOILE));
        for cote in Cote::TOUS {
            let (assemblage, rendu, _) = rendus(&base, &piece_legere, cote);
            assert!(assemblage.voile_change);
            let (_, _, attendu) = rendus(&base, &piece_dense, cote);
            assert!(rendu == attendu, "{cote:?}");
        }
        let (pareille, _, _) = rendus(&base, &piece_dense, Cote::Droite);
        assert!(!pareille.voile_change);
    }

    /// La propriété qui tient l'assemblage : rendre le document assemblé donne, à l'octet,
    /// les deux captures rendues chacune et posées côte à côte. Rien ne s'y décale, pas un
    /// masque ne couvre un pixel de moins.
    #[test]
    fn le_document_assemble_rend_les_deux_captures_rendues_cote_a_cote() {
        let (base, piece) = (bruit(60, 40, 1), bruit(44, 52, 2));
        let (doc_base, origine_base) = capture(&base, de_tout(60, 40, 7));
        let (doc_piece, origine_piece) = capture(&piece, de_tout(44, 52, 8));
        for cote in Cote::TOUS {
            let assemblage = doc_base
                .accoler(
                    &origine_base,
                    Piece::document(&doc_piece, &origine_piece).unwrap(),
                    cote,
                )
                .unwrap();
            let rendu = aplatir(&assemblage.document, &assemblage.png)
                .unwrap()
                .image;
            let attendu = accoler(
                &origine_base.aplatir(&doc_base).unwrap(),
                &origine_piece.aplatir(&doc_piece).unwrap(),
                cote,
            )
            .unwrap()
            .image;
            assert_eq!(rendu, attendu, "{cote:?}");
            assert_eq!(assemblage.document.annotations.len(), 14);
            // L'image chargée est bien celle des octets à écrire.
            assert_eq!(
                assemblage.origine.image(),
                &crate::decoder_png(&assemblage.png).unwrap().image
            );
        }
    }

    /// Un aplat et une mosaïque détruisent ce qu'ils couvrent, et l'assemblage n'y change
    /// rien : deux pièces qui ne diffèrent que sous eux donnent la même image assemblée,
    /// une fois rendue.
    #[test]
    fn ce_que_couvre_un_aplat_ou_une_mosaique_reste_cache_une_fois_accole() {
        let masques = vec![
            masque(
                2,
                2,
                9,
                7,
                GenreMasque::Aplat {
                    couleur: Couleur::opaque(0, 0, 0),
                },
            ),
            masque(
                12,
                3,
                10,
                9,
                GenreMasque::Mosaique {
                    couleur: Couleur::opaque(90, 90, 90),
                    grain: 3,
                    graine: 5,
                },
            ),
        ];
        let secret = bruit(30, 20, 3);
        let mut autre = secret.octets().to_vec();
        for (x, y) in (2..11)
            .flat_map(|x| (2..9).map(move |y| (x, y)))
            .chain((12..22).flat_map(|x| (3..12).map(move |y| (x, y))))
        {
            let i = ((y * 30 + x) * 4) as usize;
            autre[i] ^= 0x5a;
            autre[i + 1] ^= 0xa5;
        }
        let autre = ImageRvba::new(30, 20, autre).unwrap();
        assert_ne!(secret, autre);
        let (doc_base, origine_base) = capture(&bruit(25, 25, 9), vec![]);
        let rendu = |piece: &ImageRvba, cote| {
            let (doc, origine) = capture(piece, masques.clone());
            let a = doc_base
                .accoler(
                    &origine_base,
                    Piece::document(&doc, &origine).unwrap(),
                    cote,
                )
                .unwrap();
            aplatir(&a.document, &a.png).unwrap().image
        };
        for cote in Cote::TOUS {
            assert_eq!(rendu(&secret, cote), rendu(&autre, cote), "{cote:?}");
        }
    }

    #[test]
    fn le_document_assemble_garde_le_cadre_et_la_provenance_de_la_base() {
        let cadre = Cadre {
            ombre: Some(Ombre {
                couleur: Couleur {
                    r: 0,
                    v: 0,
                    b: 0,
                    a: 80,
                },
                flou: 6,
                decalage: [1, 2],
            }),
            ..Cadre::default()
        };
        let (mut doc_base, origine_base) = capture(&bruit(20, 10, 1), vec![]);
        doc_base.cadre = Some(cadre.clone());
        doc_base.provenance = Some(Provenance {
            date: "2026-11-21T10:00:00+01:00".into(),
            application: Some("Safari".into()),
            fenetre: None,
        });
        let (mut doc_piece, origine_piece) = capture(&bruit(20, 10, 2), vec![]);
        doc_piece.cadre = Some(Cadre {
            marge: 4,
            ..Cadre::default()
        });
        let a = doc_base
            .accoler(
                &origine_base,
                Piece::document(&doc_piece, &origine_piece).unwrap(),
                Cote::Bas,
            )
            .unwrap();
        assert_eq!(a.document.cadre, Some(cadre));
        assert_eq!(a.document.provenance, doc_base.provenance);
        assert!(a.cadre_ecarte, "le cadre de la pièce est écarté, et dit");
        assert_eq!(a.document.origine.fichier, "capture.png");
        assert_eq!(a.document.origine.sha256, empreinte_sha256(&a.png));
        assert_eq!(
            (a.document.origine.largeur, a.document.origine.hauteur),
            (20, 20)
        );
        // Sans document, une image n'a pas de cadre à écarter.
        let image = bruit(3, 3, 4);
        let a = doc_base
            .accoler(&origine_base, Piece::image(&image), Cote::Gauche)
            .unwrap();
        assert!(!a.cadre_ecarte);
        // Un document assemblé est un document comme un autre : il se relit, dans la plus
        // ancienne version qui le contient.
        let relu = Document::lire(&a.document.ecrire()).unwrap();
        assert_eq!(relu, a.document);
        assert_eq!(relu.version(), 2, "le cadre de la base : version 2");
    }

    /// Les repères de la base suivent sa capture, décalée dans l'image assemblée ; ceux de la
    /// pièce sont écartés avec son cadre.
    #[test]
    fn les_reperes_de_la_base_suivent_sa_capture() {
        let (mut doc_base, origine_base) = capture(&bruit(20, 10, 1), vec![]);
        doc_base.reperes = Some(Reperes {
            verticaux: vec![0.0, 7.5],
            horizontaux: vec![10.0],
        });
        let (mut doc_piece, origine_piece) = capture(&bruit(30, 30, 2), vec![]);
        doc_piece.reperes = Some(Reperes {
            verticaux: vec![3.0],
            horizontaux: Vec::new(),
        });
        let a = doc_base
            .accoler(
                &origine_base,
                Piece::document(&doc_piece, &origine_piece).unwrap(),
                Cote::Gauche,
            )
            .unwrap();
        // La pièce, haute de 30, à gauche ; la base à sa droite, centrée en hauteur.
        assert_eq!(
            a.document.reperes,
            Some(Reperes {
                verticaux: vec![30.0, 37.5],
                horizontaux: vec![20.0],
            })
        );
        assert_eq!(Document::lire(&a.document.ecrire()).unwrap(), a.document);
    }

    /// Une capture plus grande que ce qu'on en garde : `annotations`, décalées de (`x`, `y`),
    /// et la zone de `largeur` × `hauteur` qui les contient.
    fn recadree(
        image: &ImageRvba,
        annotations: &[Annotation],
        zone: RectPx,
    ) -> (Document, OrigineChargee) {
        let decalees = annotations
            .iter()
            .map(|a| a.decalee(zone.x.into(), zone.y.into()).unwrap())
            .collect();
        let (mut doc, origine) = capture(image, decalees);
        doc.rognage = Some(zone);
        doc.valider().unwrap();
        (doc, origine)
    }

    const ZONE_DE_LA_BASE: RectPx = RectPx {
        x: 16,
        y: 12,
        largeur: 60,
        hauteur: 40,
    };
    const ZONE_DE_LA_PIECE: RectPx = RectPx {
        x: 8,
        y: 20,
        largeur: 44,
        hauteur: 52,
    };

    /// L'ADR 0059 : une capture recadrée s'accole telle qu'on la voit — rien de ce qui est
    /// coupé ne reparaît —, et ses annotations restent modifiables quand elles tiennent
    /// toutes dans ce qui reste.
    #[test]
    fn une_capture_recadree_s_accole_telle_qu_on_la_voit() {
        let base = recadree(&bruit(90, 70, 1), &de_tout(60, 40, 7), ZONE_DE_LA_BASE);
        let piece = recadree(&bruit(70, 80, 2), &de_tout(44, 52, 8), ZONE_DE_LA_PIECE);
        for cote in Cote::TOUS {
            let (assemblage, rendu, attendu) = rendus(&base, &piece, cote);
            assert!(rendu == attendu, "{cote:?}");
            assert_eq!(assemblage.document.rognage, None);
            assert_eq!(assemblage.document.annotations.len(), 14);
            assert!(!assemblage.annotations_aplaties);
        }
        // Le voile d'un projecteur s'arrête à ce qui reste de sa capture.
        let base = recadree(
            &bruit(90, 70, 1),
            &de_la_notice(60, 40, VOILE),
            ZONE_DE_LA_BASE,
        );
        for cote in Cote::TOUS {
            let (assemblage, rendu, attendu) = rendus(&base, &piece, cote);
            assert!(rendu == attendu, "projecteur, {cote:?}");
            assert!(!assemblage.annotations_aplaties);
        }
    }

    /// Une annotation qui dépasse de ce qui reste ne se décale pas : un masque à cheval
    /// n'aurait pas d'écriture, une loupe perdrait son détail, et une flèche coupée
    /// reparaîtrait entière sur l'autre capture. Elles entrent alors dans l'image, et
    /// l'assemblage le dit.
    #[test]
    fn des_annotations_qui_depassent_du_rognage_entrent_dans_l_image() {
        let a_cheval = masque(
            10,
            6,
            20,
            20,
            GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        );
        let detail_coupe = Annotation::Loupe {
            zone: RectPx {
                x: 1,
                y: 1,
                largeur: 8,
                hauteur: 6,
            },
            centre: Point::new(50.0, 34.0),
            grossissement: 2,
            forme: Silhouette::Rectangle,
            trace: Trace {
                couleur: ROUGE,
                epaisseur: 1.0,
            },
            lien: None,
        };
        let coupee = Annotation::Ligne {
            de: Point::new(30.0, 30.0),
            vers: Point::new(88.0, 30.0),
            trace: Trace {
                couleur: ROUGE,
                epaisseur: 3.0,
            },
            ombre: false,
        };
        let piece = recadree(&bruit(70, 80, 2), &de_tout(44, 52, 8), ZONE_DE_LA_PIECE);
        for (quoi, qui_depasse) in [
            ("masque", a_cheval),
            ("loupe", detail_coupe),
            ("ligne", coupee),
        ] {
            let mut base = capture(&bruit(90, 70, 1), vec![qui_depasse]);
            base.0.rognage = Some(ZONE_DE_LA_BASE);
            for cote in Cote::TOUS {
                let (a, rendu, attendu) = rendus(&base, &piece, cote);
                assert!(rendu == attendu, "{quoi}, {cote:?}");
                assert!(a.annotations_aplaties, "{quoi}");
                assert_eq!(a.document.annotations.len(), 7, "celles de la pièce");
                let (a, rendu, attendu) = rendus(&piece, &base, cote);
                assert!(rendu == attendu, "{quoi} à la pièce, {cote:?}");
                assert!(a.annotations_aplaties, "{quoi} à la pièce");
            }
        }
    }

    /// Les repères de la base suivent ce qui en reste ; ceux qui tombent dans ce qui est coupé
    /// ne désignent plus rien.
    #[test]
    fn les_reperes_d_une_base_recadree_suivent_ce_qui_reste() {
        let (mut doc, origine) = capture(&bruit(40, 30, 1), vec![]);
        doc.rognage = Some(RectPx {
            x: 10,
            y: 5,
            largeur: 20,
            hauteur: 20,
        });
        doc.reperes = Some(Reperes {
            verticaux: vec![4.0, 10.0, 22.5, 36.0],
            horizontaux: vec![2.0],
        });
        let piece = bruit(8, 20, 2);
        let a = doc
            .accoler(&origine, Piece::image(&piece), Cote::Gauche)
            .unwrap();
        assert_eq!(
            a.document.reperes,
            Some(Reperes {
                verticaux: vec![8.0, 20.5],
                horizontaux: vec![],
            })
        );
    }

    #[test]
    fn une_image_qui_n_est_pas_celle_du_document_est_refusee() {
        let (doc_base, _) = capture(&bruit(8, 8, 1), vec![]);
        let (doc_autre, origine_autre) = capture(&bruit(8, 8, 2), vec![]);
        let image = bruit(2, 2, 3);
        let erreur = doc_base
            .accoler(&origine_autre, Piece::image(&image), Cote::Bas)
            .unwrap_err();
        assert!(matches!(erreur, Erreur::OrigineDifferente(_)), "{erreur}");
        let erreur = Piece::document(&doc_base, &origine_autre).unwrap_err();
        assert!(matches!(erreur, Erreur::OrigineDifferente(_)), "{erreur}");
        assert!(Piece::document(&doc_autre, &origine_autre).is_ok());
    }

    /// Le cadre de la base entoure l'assemblage : trop grand autour de lui, il est refusé —
    /// avant que l'image de 16 384 × 16 384 pixels soit faite et encodée.
    #[test]
    fn un_cadre_trop_grand_autour_de_l_assemblage_est_refuse() {
        let fil = |l, h| ImageRvba::new(l, h, vec![0; (l * h * 4) as usize]).unwrap();
        let (mut doc, origine) = capture(&fil(16_383, 1), vec![]);
        doc.cadre = Some(Cadre {
            marge: 1,
            ..Cadre::default()
        });
        doc.valider().unwrap();
        let piece = fil(1, 16_384);
        let erreur = doc
            .accoler(&origine, Piece::image(&piece), Cote::Droite)
            .unwrap_err();
        assert!(erreur.to_string().contains("encadrée"), "{erreur}");
    }

    /// Une pièce dont un masque ne couvre rien dans sa propre image : décalé, il couvrirait
    /// la base. Elle est refusée, pas assemblée.
    #[test]
    fn une_piece_qui_ne_se_rend_pas_est_refusee() {
        let (mut doc_piece, origine_piece) = capture(&bruit(10, 10, 2), vec![]);
        doc_piece.annotations.push(masque(
            12,
            2,
            4,
            4,
            GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        ));
        let erreur = Piece::document(&doc_piece, &origine_piece).unwrap_err();
        assert!(erreur.to_string().contains("aucun pixel"), "{erreur}");
    }

    /// Un contour dont un sommet est au bout des entiers de la grille ne se décale pas : le
    /// ramener au bord changerait les pixels qu'il couvre. L'assemblage est refusé.
    #[test]
    fn un_masque_qui_sortirait_de_la_grille_refuse_l_assemblage() {
        let (doc_base, origine_base) = capture(&bruit(8, 8, 1), vec![]);
        let contour = Annotation::Masque {
            zone: ZoneMasque::Contour(vec![
                PointPx::new(0, 0),
                PointPx::new(u32::MAX, 0),
                PointPx::new(0, 6),
            ]),
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        };
        let (doc_piece, origine_piece) = capture(&bruit(6, 6, 2), vec![contour]);
        let piece = Piece::document(&doc_piece, &origine_piece).unwrap();
        // Posée à gauche, la pièce ne bouge pas : rien à décaler.
        assert!(doc_base.accoler(&origine_base, piece, Cote::Gauche).is_ok());
        let erreur = doc_base
            .accoler(&origine_base, piece, Cote::Droite)
            .unwrap_err();
        assert!(
            erreur.to_string().contains("sortirait de la grille"),
            "{erreur}"
        );
    }

    #[test]
    fn un_document_assemble_ne_porte_aucun_reste_du_format_interne() {
        let (doc, origine) = capture(&bruit(4, 4, 1), vec![]);
        let image = bruit(4, 4, 2);
        let a = doc
            .accoler(&origine, Piece::image(&image), Cote::Droite)
            .unwrap();
        assert_eq!(a.document.format, FORMAT);
        assert_eq!(a.document.version(), 1);
    }
}
