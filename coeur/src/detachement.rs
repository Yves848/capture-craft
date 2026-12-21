//! Détacher d'une capture ce qu'on en garde (issue #83, ADR 0060) : un document neuf, dont
//! l'image d'origine n'est que la zone gardée.
//!
//! Un document recadré garde son image d'origine entière : on retrouve ce qu'on a coupé
//! (ADR 0059). L'annotation sur l'écran figé demande l'inverse. Son image d'origine est
//! l'écran, avec tout ce qu'il montrait d'autre ; une fois la zone choisie, rien du reste ne
//! doit être écrit, ni se retrouver.
//!
//! Les annotations suivent. Celle qui déborde garde ses coordonnées, hors de l'image s'il le
//! faut : le bord la coupe. Un masque vit sur la grille des pixels, qui ne connaît pas les
//! négatifs : rectangulaire, il se coupe au bord. Celle qui est tout entière dehors s'en va.
//! Ce qui n'a pas d'écriture une fois coupé — une ellipse ou un lasso masqués à cheval sur le
//! haut ou la gauche, une loupe dont le détail est dehors — fait entrer toutes les
//! annotations dans l'image : elles se dessinent les unes sur les autres, dans leur ordre.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::rendu::OrigineChargee;
use crate::{
    Annotation, Document, Erreur, ImageRvba, Origine, PointPx, Rect, RectPx, ZoneMasque, decouper,
    empreinte_sha256,
};

/// Ce qu'on garde d'une capture, détaché du reste.
#[derive(Clone, Debug)]
pub struct Detachee {
    /// Son document, sans rognage : sa provenance, son cadre, ses annotations, mesurées
    /// depuis le coin de ce qu'on garde.
    pub document: Document,
    /// Son image d'origine : la zone gardée, et rien d'autre.
    pub origine: OrigineChargee,
    /// Les annotations sont entrées dans les pixels de l'image, et ne se modifient plus.
    pub aplaties: bool,
}

/// Les images en mémoire déjà nommées : chacune a son identité.
static EN_MEMOIRE: AtomicU64 = AtomicU64::new(0);

impl OrigineChargee {
    /// Une image qui n'a pas de fichier, et de quoi l'annoter : l'écran figé, ou ce qu'on en
    /// détache. Aucun octet de fichier, donc aucune empreinte à vérifier : son identité est à
    /// elle seule, et un document ne se rend que sur l'image avec laquelle il a été fait.
    ///
    /// Un document qui porte cette origine ne s'écrit pas : aucun fichier ne lui répond. Ce
    /// qui se range s'encode, et prend l'empreinte de ses octets.
    pub fn en_memoire(fichier: &str, image: Arc<ImageRvba>) -> (Origine, OrigineChargee) {
        let rang = EN_MEMOIRE.fetch_add(1, Ordering::Relaxed);
        let sha256 = empreinte_sha256(format!("capture-craft, image en mémoire {rang}").as_bytes());
        let origine = Origine {
            fichier: fichier.to_owned(),
            sha256: sha256.clone(),
            largeur: image.largeur(),
            hauteur: image.hauteur(),
        };
        (origine, OrigineChargee::assemblee(sha256, image))
    }

    /// Détache ce que `document` garde de cette image : la zone de son rognage, ou toute
    /// l'image s'il n'en a pas.
    pub fn detacher(&self, document: &Document) -> Result<Detachee, Erreur> {
        self.verifier_pour(document)?;
        document.valider()?;
        let zone = document.zone_gardee();
        let nom = &document.origine.fichier;
        let modifiables = document
            .annotations
            .iter()
            .enumerate()
            .filter_map(|(i, a)| coupee(a, zone).map(|v| v.map(|a| (i, a))))
            .collect::<Option<Vec<_>>>();
        if document.cotes.is_empty()
            && document.illustration.is_none()
            && let Some(annotations) = modifiables
        {
            let (origine, chargee) =
                OrigineChargee::en_memoire(nom, decouper(self.image(), Some(zone))?.into());
            let mut objets = crate::Objets::new();
            let annotations = annotations
                .into_iter()
                .enumerate()
                .map(|(rang, (i, a))| {
                    if let Some(o) = document.objets.get(&i) {
                        objets.insert(rang, o.clone());
                    }
                    a
                })
                .collect();
            let mut detache = Document {
                origine,
                annotations,
                objets,
                rognage: None,
                reperes: document.reperes_ramenes(PointPx::new(0, 0)),
                ..document.clone()
            };
            detache.nettoyer_objets();
            // Un lasso peut n'avoir plus un seul pixel dans la zone que son rectangle touche :
            // le document le refuserait, et il entre dans l'image comme le reste.
            if detache.valider().is_ok() {
                return Ok(Detachee {
                    document: detache,
                    origine: chargee,
                    aplaties: false,
                });
            }
        }
        // Sans son cadre, qui se pose sur l'image finie : il reste dans le document.
        let image = self.aplatir(&Document {
            cadre: None,
            ..document.clone()
        })?;
        let (origine, chargee) = OrigineChargee::en_memoire(nom, image.into());
        Ok(Detachee {
            document: Document {
                origine,
                annotations: Vec::new(),
                rognage: None,
                illustration: None,
                cotes: vec![],
                objets: Default::default(),
                reperes: document.reperes_ramenes(PointPx::new(0, 0)),
                ..document.clone()
            },
            origine: chargee,
            aplaties: true,
        })
    }
}

/// Ce que devient `annotation` quand on ne garde que `zone`, mesurée depuis son coin : rien —
/// `None` — si elle est tout entière dehors, et `Some(None)` si elle n'a plus d'écriture.
fn coupee(annotation: &Annotation, zone: RectPx) -> Option<Option<Annotation>> {
    // Un projecteur voile ce qui est hors de lui : où qu'il soit, il se voit.
    let partout = matches!(annotation, Annotation::Projecteur { .. });
    if !partout && annotation.boite().is_some_and(|b| !se_touchent(b, zone)) {
        return None;
    }
    let decalee = |a: &Annotation| a.decalee(-i64::from(zone.x), -i64::from(zone.y));
    Some(match annotation {
        // Son détail se lit dans l'image : dehors, il n'y est plus.
        Annotation::Loupe { zone: lue, .. } if commune(*lue, zone) != Some(*lue) => None,
        Annotation::Masque {
            zone: ZoneMasque::Rectangle(masquee),
            motif,
        } => commune(*masquee, zone).and_then(|reste| {
            decalee(&Annotation::Masque {
                zone: ZoneMasque::Rectangle(reste),
                motif: *motif,
            })
        }),
        autre => decalee(autre),
    })
}

/// Ce que deux rectangles de pixels ont en commun.
fn commune(a: RectPx, b: RectPx) -> Option<RectPx> {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let droite =
        a.x.saturating_add(a.largeur)
            .min(b.x.saturating_add(b.largeur));
    let bas =
        a.y.saturating_add(a.hauteur)
            .min(b.y.saturating_add(b.hauteur));
    (x < droite && y < bas).then(|| RectPx {
        x,
        y,
        largeur: droite - x,
        hauteur: bas - y,
    })
}

fn se_touchent(boite: Rect, zone: RectPx) -> bool {
    let (x, y) = (zone.x as f32, zone.y as f32);
    boite.x < x + zone.largeur as f32
        && boite.y < y + zone.hauteur as f32
        && boite.x + boite.largeur > x
        && boite.y + boite.hauteur > y
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Cadre, Couleur, GenreMasque, Graisse, Point, Provenance, Reperes, Silhouette, Trace,
        encoder_png,
    };

    const ROUGE: Trace = Trace {
        couleur: Couleur::opaque(229, 72, 77),
        epaisseur: 3.0,
    };
    const ZONE: RectPx = RectPx {
        x: 40,
        y: 30,
        largeur: 60,
        hauteur: 50,
    };

    /// Un écran dont chaque pixel diffère de ses voisins : ce qui transparaît se reconnaît.
    fn ecran() -> ImageRvba {
        let mut octets = Vec::new();
        for i in 0..160u64 * 120 {
            let v = crate::alea::melanger(i << 32 | 7);
            octets.extend_from_slice(&[v as u8, (v >> 8) as u8, (v >> 16) as u8, 255]);
        }
        ImageRvba::new(160, 120, octets).unwrap()
    }

    /// L'écran figé, annoté, la zone pour rognage : ce que tient la session.
    fn session(annotations: Vec<Annotation>) -> (Document, OrigineChargee) {
        let (origine, chargee) = OrigineChargee::en_memoire("ecran.png", ecran().into());
        let (mut document, _) =
            Document::nouveau("ecran.png", &encoder_png(&ecran()).unwrap()).unwrap();
        document.origine = origine;
        document.annotations = annotations;
        document.rognage = Some(ZONE);
        document.valider().unwrap();
        (document, chargee)
    }

    fn rendre(d: &Detachee) -> ImageRvba {
        d.origine.aplatir(&d.document).unwrap()
    }

    fn fleche(de: (f32, f32), vers: (f32, f32)) -> Annotation {
        Annotation::Fleche {
            de: Point::new(de.0, de.1),
            vers: Point::new(vers.0, vers.1),
            trace: ROUGE,
            milieu: None,
            double: false,
            profil: Default::default(),
            ombre: false,
        }
    }

    fn rect(x: u32, y: u32, largeur: u32, hauteur: u32) -> RectPx {
        RectPx {
            x,
            y,
            largeur,
            hauteur,
        }
    }

    fn masque(zone: ZoneMasque) -> Annotation {
        Annotation::Masque {
            zone,
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        }
    }

    fn texte(x: f32, y: f32) -> Annotation {
        Annotation::Texte {
            position: Point::new(x, y),
            texte: "ici".into(),
            taille: 12.0,
            couleur: ROUGE.couleur,
            graisse: Graisse::Grasse,
            contour: None,
            fond: None,
            pointe: None,
            alignement: Default::default(),
            forme: None,
            queue: None,
            bord: None,
            ombre: false,
            rotation: 0.0,
        }
    }

    fn loupe(zone: RectPx) -> Annotation {
        Annotation::Loupe {
            zone,
            centre: Point::new(70.0, 55.0),
            grossissement: 2,
            forme: Silhouette::Ellipse,
            trace: ROUGE,
            lien: None,
        }
    }

    /// La garde de l'ADR 0060 : l'image d'origine du document détaché est la zone, au pixel
    /// près et à sa taille. Rien d'autre de l'écran n'y est, et le document ne dit plus d'où la
    /// zone vient.
    #[test]
    fn ce_qu_on_detache_ne_contient_que_la_zone() {
        let (document, chargee) = session(vec![fleche((50.0, 40.0), (90.0, 70.0))]);
        let d = chargee.detacher(&document).unwrap();
        assert!(*d.origine.image() == decouper(&ecran(), Some(ZONE)).unwrap());
        let o = &d.document.origine;
        assert_eq!((o.largeur, o.hauteur), (60, 50));
        assert_eq!(d.document.rognage, None);
        assert_eq!(
            d.document.annotations,
            [fleche((10.0, 10.0), (50.0, 40.0))],
            "mesurée depuis le coin de la zone"
        );
        assert!(!d.aplaties);
    }

    #[test]
    fn les_objets_detaches_gardent_leur_nom_et_leur_visibilite() {
        let (mut d, image) = session(vec![
            fleche((2., 2.), (8., 8.)),
            fleche((50., 40.), (90., 70.)),
        ]);
        for i in [0, 1] {
            d.objets.insert(
                i,
                crate::ObjetAnnotation {
                    groupe: Some(12),
                    cache: true,
                    nom: format!("Flèche {i}"),
                    ..Default::default()
                },
            );
        }
        let sortie = image.detacher(&d).unwrap();
        assert!(!sortie.aplaties);
        assert_eq!(sortie.document.annotations.len(), 1);
        assert_eq!(sortie.document.objets[&0].nom, "Flèche 1");
        assert_eq!(sortie.document.objets[&0].groupe, None);
        assert!(sortie.document.annotations_visibles().is_empty());
        assert!(rendre(&sortie) == image.aplatir(&d).unwrap());
    }

    /// Ce qu'on voit est ce qu'on garde : le document détaché se rend comme la session
    /// recadrée, un trait à cheval sur chaque bord compris.
    #[test]
    fn ce_qui_deborde_est_coupe_par_le_bord() {
        let (document, chargee) = session(vec![
            fleche((10.0, 45.0), (90.0, 60.0)),
            fleche((50.0, 40.0), (130.0, 100.0)),
            texte(34.0, 24.0),
        ]);
        let d = chargee.detacher(&document).unwrap();
        assert!(!d.aplaties);
        assert_eq!(d.document.annotations.len(), 3);
        assert!(rendre(&d) == chargee.aplatir(&document).unwrap());
        d.document.valider().unwrap();
    }

    /// Un masque rectangulaire à cheval sur le haut et la gauche se coupe : il couvre les
    /// mêmes pixels de la zone, et reste un masque qu'on peut reprendre.
    #[test]
    fn un_masque_rectangulaire_se_coupe_au_bord() {
        let (document, chargee) =
            session(vec![masque(ZoneMasque::Rectangle(rect(30, 20, 25, 22)))]);
        let d = chargee.detacher(&document).unwrap();
        assert!(!d.aplaties);
        assert_eq!(
            d.document.annotations,
            [masque(ZoneMasque::Rectangle(rect(0, 0, 15, 12)))]
        );
        assert!(rendre(&d) == chargee.aplatir(&document).unwrap());
    }

    /// Ce qui n'a pas d'écriture une fois coupé entre dans l'image, avec tout le reste : rien
    /// ne disparaît de ce qu'on voyait, et le masque tient.
    #[test]
    fn ce_qui_ne_s_ecrit_plus_entre_dans_l_image() {
        for (quoi, annotation) in [
            (
                "ellipse masquée à gauche",
                masque(ZoneMasque::Ellipse(rect(30, 40, 30, 20))),
            ),
            (
                "lasso masqué en haut",
                masque(ZoneMasque::Contour(vec![
                    PointPx::new(50, 10),
                    PointPx::new(80, 60),
                    PointPx::new(45, 60),
                ])),
            ),
            ("loupe qui lit dehors", loupe(rect(110, 80, 12, 12))),
        ] {
            let (mut document, chargee) =
                session(vec![fleche((50.0, 40.0), (90.0, 70.0)), annotation]);
            document.cadre = Some(Cadre {
                marge: 6,
                ..Cadre::default()
            });
            let d = chargee.detacher(&document).unwrap();
            assert!(d.aplaties, "{quoi}");
            assert!(d.document.annotations.is_empty(), "{quoi}");
            assert_eq!(d.document.cadre, document.cadre, "{quoi} : le cadre reste");
            assert!(rendre(&d) == chargee.aplatir(&document).unwrap(), "{quoi}");
        }
    }

    /// Une ellipse ou un lasso qui ne débordent qu'en bas ou à droite s'écrivent toujours, et
    /// une loupe qui lit dans la zone aussi.
    #[test]
    fn ce_qui_s_ecrit_encore_reste_modifiable() {
        let (document, chargee) = session(vec![
            masque(ZoneMasque::Ellipse(rect(85, 70, 30, 20))),
            loupe(rect(45, 35, 12, 12)),
        ]);
        let d = chargee.detacher(&document).unwrap();
        assert!(!d.aplaties);
        assert_eq!(d.document.annotations.len(), 2);
        assert!(rendre(&d) == chargee.aplatir(&document).unwrap());
    }

    /// Ce qu'on a écrit hors de la zone ne part pas, invisible, avec la capture. Un projecteur
    /// hors de la zone la voile encore : il reste.
    #[test]
    fn une_annotation_tout_entiere_dehors_s_en_va() {
        let projecteur = Annotation::Projecteur {
            zone: Rect {
                x: 110.0,
                y: 80.0,
                largeur: 20.0,
                hauteur: 20.0,
            },
            forme: Silhouette::Rectangle,
            voile: Couleur {
                a: 128,
                ..Couleur::opaque(0, 0, 0)
            },
        };
        let (document, chargee) = session(vec![
            texte(2.0, 2.0),
            masque(ZoneMasque::Ellipse(rect(2, 2, 20, 20))),
            loupe_dehors(),
            projecteur,
        ]);
        let d = chargee.detacher(&document).unwrap();
        assert!(!d.aplaties);
        assert!(
            matches!(
                d.document.annotations.as_slice(),
                [Annotation::Projecteur { .. }]
            ),
            "{:?}",
            d.document.annotations
        );
        assert!(rendre(&d) == chargee.aplatir(&document).unwrap());
    }

    fn loupe_dehors() -> Annotation {
        match loupe(rect(130, 10, 8, 8)) {
            Annotation::Loupe {
                zone,
                grossissement,
                forme,
                trace,
                lien,
                ..
            } => Annotation::Loupe {
                zone,
                centre: Point::new(134.0, 14.0),
                grossissement,
                forme,
                trace,
                lien,
            },
            autre => autre,
        }
    }

    /// La provenance et les repères suivent la zone ; sans rognage, toute l'image se détache.
    #[test]
    fn la_provenance_et_les_reperes_suivent() {
        let (mut document, chargee) = session(Vec::new());
        document.provenance = Some(Provenance {
            date: "2026-12-19T15:02:00+01:00".into(),
            application: Some("Notes".into()),
            fenetre: None,
        });
        document.reperes = Some(Reperes {
            verticaux: vec![10.0, 70.0],
            horizontaux: vec![110.0],
        });
        let d = chargee.detacher(&document).unwrap();
        assert_eq!(d.document.provenance, document.provenance);
        assert_eq!(
            d.document.reperes,
            Some(Reperes {
                verticaux: vec![30.0],
                horizontaux: Vec::new(),
            })
        );
        document.rognage = None;
        let entiere = chargee.detacher(&document).unwrap();
        assert!(*entiere.origine.image() == ecran());
    }

    /// Deux images en mémoire ont chacune leur identité, même pareilles : un document ne se
    /// rend pas sur l'image d'un autre.
    #[test]
    fn chaque_image_en_memoire_a_son_identite() {
        let (document, _) = session(Vec::new());
        let (_, autre) = OrigineChargee::en_memoire("ecran.png", ecran().into());
        assert!(matches!(
            autre.aplatir(&document),
            Err(Erreur::OrigineDifferente(_))
        ));
        assert!(matches!(
            autre.detacher(&document),
            Err(Erreur::OrigineDifferente(_))
        ));
    }
}
