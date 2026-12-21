//! Le rendu : le seul dessin des annotations qui existe (ADR 0004).
//!
//! L'image d'origine est copiée une fois sur une toile, puis chaque annotation s'y dessine
//! dans l'ordre du document. Rien ne relit l'image d'origine après cette copie, sauf la
//! dernière passe — qui ne la relit que là où la toile ne s'en distingue pas. Une
//! pixelisation relit la toile sous sa zone, hors de ce que détruiront les masques suivants.

use std::sync::{Arc, Mutex};

use image::imageops::{self, FilterType};
use image::{ImageBuffer, Rgba};
use tiny_skia::{
    BlendMode, ColorU8, FillRule, FilterQuality, IntSize, LineCap, LineJoin, Paint, Path,
    PathBuilder, Pixmap, PixmapPaint, Stroke, Transform,
};

use crate::cadre::Entour;
use crate::filigrane::FiligranePret;
use crate::fleche::{self, POINTE_DEMI_LARGEUR, POINTE_LONGUEUR};
use crate::{
    Annotation, Avertissement, Cadre, Couleur, Document, Erreur, FormeDeBulle, ImageRvba, Origine,
    Point, ProfilDeFleche, Queue, Rect, Trace, bulle, decoder_png, decouper, etape, loupe, masque,
    ombre, projecteur, tampon, texte,
};

/// Ce que rend [`aplatir`] : l'image, et ce que la lecture de l'origine a laissé de côté.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Aplatie {
    pub image: ImageRvba,
    pub avertissements: Vec<Avertissement>,
}

/// Aplatit un document sur son image d'origine, donnée par les octets de son fichier PNG.
///
/// Avec [`aplatir_avec`], c'est la seule entrée publique du rendu, et elle ne se contourne
/// pas : l'empreinte est vérifiée avant tout dessin. On ne peut pas rendre un document sur
/// une image qui n'est pas la sienne en oubliant un contrôle — il n'y a pas d'autre chemin.
pub fn aplatir(document: &Document, origine_png: &[u8]) -> Result<Aplatie, Erreur> {
    aplatir_avec(document, origine_png, None)
}

/// Aplatit un document comme [`aplatir`], et pose `filigrane` sur la capture : par-dessus
/// les annotations, sous le cadre (ADR 0020).
pub fn aplatir_avec(
    document: &Document,
    origine_png: &[u8],
    filigrane: Option<&FiligranePret>,
) -> Result<Aplatie, Erreur> {
    document.valider()?;
    let origine = OrigineChargee::charger(&document.origine, origine_png)?;
    Ok(Aplatie {
        image: origine.aplatir_avec(document, filigrane)?,
        avertissements: origine.avertissements,
    })
}

/// Une image d'origine lue une fois, son empreinte vérifiée : ce que garde l'éditeur pour
/// rendre le document à chaque changement, sans relire ni redécoder son fichier.
///
/// Elle ne se construit qu'en vérifiant l'empreinte, et ne rend que les documents qui
/// portent cette empreinte : la promesse d'[`aplatir`] — aucun rendu sur une image qui n'est
/// pas celle du document — tient aussi par ce chemin.
#[derive(Clone, Debug)]
pub struct OrigineChargee {
    sha256: String,
    /// Partagée : un écran figé pèse des dizaines de mégaoctets.
    image: Arc<ImageRvba>,
    avertissements: Vec<Avertissement>,
    entour: Memoire,
}

/// Le dernier entour préparé pour cette image, le cadre dont il vient, et la taille de ce
/// qu'il entoure. Il ne dépend que d'eux — le cadre ne lit pas l'image —, et la taille
/// change avec le rognage.
#[derive(Default)]
struct Memoire(Mutex<Option<EntourConnu>>);

type EntourConnu = (Cadre, (u32, u32), Arc<Entour>);

impl Memoire {
    fn obtenir(&self, cadre: &Cadre, largeur: u32, hauteur: u32) -> Result<Arc<Entour>, Erreur> {
        let mut garde = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((connu, taille, entour)) = garde.as_ref()
            && connu == cadre
            && *taille == (largeur, hauteur)
        {
            return Ok(entour.clone());
        }
        let entour = Arc::new(Entour::preparer(cadre, largeur, hauteur)?);
        *garde = Some((cadre.clone(), (largeur, hauteur), entour.clone()));
        Ok(entour)
    }
}

impl Clone for Memoire {
    fn clone(&self) -> Self {
        Memoire::default()
    }
}

impl std::fmt::Debug for Memoire {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Memoire")
    }
}

impl OrigineChargee {
    /// Lit l'image d'origine que décrit `origine`, après avoir vérifié que ces octets sont
    /// bien ceux de son fichier.
    pub fn charger(origine: &Origine, octets_png: &[u8]) -> Result<Self, Erreur> {
        origine.verifier(octets_png)?;
        let lue = decoder_png(octets_png)?;
        Ok(OrigineChargee {
            sha256: origine.sha256.clone(),
            image: Arc::new(lue.image),
            avertissements: lue.avertissements,
            entour: Memoire::default(),
        })
    }

    /// L'image d'un assemblage, que le cœur vient d'encoder lui-même : ses octets ont
    /// l'empreinte `sha256` par construction, il n'y a rien à relire.
    pub(crate) fn assemblee(sha256: String, image: Arc<ImageRvba>) -> Self {
        OrigineChargee {
            sha256,
            image,
            avertissements: Vec::new(),
            entour: Memoire::default(),
        }
    }

    pub fn image(&self) -> &ImageRvba {
        &self.image
    }

    /// Refuse un document qui annote une autre image que celle-ci.
    pub(crate) fn verifier_pour(&self, document: &Document) -> Result<(), Erreur> {
        let o = &document.origine;
        if o.sha256 != self.sha256
            || (o.largeur, o.hauteur) != (self.image.largeur(), self.image.hauteur())
        {
            return Err(Erreur::OrigineDifferente(format!(
                "l'image chargée a l'empreinte {}, le document annote l'image d'empreinte {}",
                self.sha256, o.sha256
            )));
        }
        Ok(())
    }

    /// Ce que la lecture de l'image a laissé de côté.
    pub fn avertissements(&self) -> &[Avertissement] {
        &self.avertissements
    }

    /// Aplatit `document` sur cette image. Refuse un document qui en annote une autre.
    pub fn aplatir(&self, document: &Document) -> Result<ImageRvba, Erreur> {
        self.aplatir_avec(document, None)
    }

    /// Aplatit `document` sur cette image, `filigrane` posé sur la capture, sous le cadre.
    pub fn aplatir_avec(
        &self,
        document: &Document,
        filigrane: Option<&FiligranePret>,
    ) -> Result<ImageRvba, Erreur> {
        if document.origine.sha256 != self.sha256 {
            return Err(Erreur::OrigineDifferente(format!(
                "l'image chargée a l'empreinte {}, le document annote l'image d'empreinte {}",
                self.sha256, document.origine.sha256
            )));
        }
        rendre_avec(
            document,
            &self.image,
            |cadre, largeur, hauteur| self.entour.obtenir(cadre, largeur, hauteur),
            filigrane,
        )
    }
}

pub(crate) fn rendre(document: &Document, origine: &ImageRvba) -> Result<ImageRvba, Erreur> {
    rendre_avec(
        document,
        origine,
        |cadre, largeur, hauteur| Entour::preparer(cadre, largeur, hauteur).map(Arc::new),
        None,
    )
}

/// Compose une vue temporaire en mémoire, sans fabriquer de fichier origine.
/// Les occultations du direct ont déjà détruit les pixels sensibles.
pub fn annoter_direct(image: &ImageRvba, annotations: &[Annotation]) -> Result<ImageRvba, Erreur> {
    for a in annotations {
        a.valider(image.largeur(), image.hauteur())
            .map_err(Erreur::DocumentInvalide)?;
    }
    let mut toile = vers_toile(image)?;
    peindre_annotations(&mut toile, annotations)?;
    depuis_toile(&toile, image)
}

fn peindre_annotations(toile: &mut Pixmap, annotations: &[Annotation]) -> Result<(), Erreur> {
    // La même toile, sans le voile des projecteurs : celle que lisent les loupes qui le
    // suivent, pour que le détail qu'elles agrandissent reste net — une loupe met en avant,
    // comme un projecteur. Tenue seulement quand une loupe suit le premier projecteur. Tout
    // ce qui suit le voile s'y dessine aussi, masques compris : ce qu'un masque y détruit,
    // une loupe ne le lit pas davantage.
    let mut sans_voile: Option<Pixmap> = None;
    for (i, annotation) in annotations.iter().enumerate() {
        let en_dire = |raison: String| {
            Erreur::DocumentInvalide(format!(
                "annotation n° {} ({}) : {raison}",
                i + 1,
                annotation.nom()
            ))
        };
        let projecteur = matches!(annotation, Annotation::Projecteur { .. });
        if projecteur
            && sans_voile.is_none()
            && annotations[i..]
                .iter()
                .any(|a| matches!(a, Annotation::Loupe { .. }))
        {
            sans_voile = Some(toile.clone());
        }
        dessiner(toile, sans_voile.as_ref(), annotations, i).map_err(en_dire)?;
        if let Some(sans_voile) = &mut sans_voile
            && !projecteur
        {
            dessiner(sans_voile, None, annotations, i).map_err(en_dire)?;
        }
    }
    Ok(())
}

/// Le rendu, l'entour du cadre venant de `entour` : préparé à chaque fois, ou gardé d'un
/// rendu à l'autre.
fn rendre_avec(
    document: &Document,
    origine: &ImageRvba,
    entour: impl FnOnce(&Cadre, u32, u32) -> Result<Arc<Entour>, Erreur>,
    filigrane: Option<&FiligranePret>,
) -> Result<ImageRvba, Erreur> {
    document.valider()?;
    let (largeur, hauteur) = (origine.largeur(), origine.hauteur());
    if (largeur, hauteur) != (document.origine.largeur, document.origine.hauteur) {
        return Err(Erreur::OrigineDifferente(format!(
            "image de {largeur} × {hauteur}, le document annote une image de {} × {}",
            document.origine.largeur, document.origine.hauteur
        )));
    }

    let mut toile = vers_toile(origine)?;
    if let Some(illustration) = &document.illustration {
        illustration.peindre(&mut toile, document);
    }
    for cote in &document.cotes {
        let traits = cote.annotations(document.zone_gardee());
        for i in 0..traits.len() {
            dessiner(&mut toile, None, &traits, i).map_err(Erreur::DocumentInvalide)?;
        }
    }
    peindre_annotations(&mut toile, document.annotations_visibles().as_ref())?;
    let annotee = depuis_toile(&toile, origine)?;
    // Le rognage découpe l'image annotée et masquée : ce qu'une loupe ou une pixelisation
    // lisait hors de ce qui reste, elle l'a lu. Le filigrane et le cadre viennent après, sur
    // ce qu'on partage : le premier ne part pas avec un coin coupé, le second se refait autour
    // de ce qui reste (ADR 0059).
    let annotee = match document.rognage {
        Some(zone) => decouper(&annotee, Some(zone))?,
        None => annotee,
    };
    // Le filigrane marque la capture, pas son cadre : posé avant lui, il se mesure sur elle
    // et le bord le découpe avec elle — rien de lui ne flotte dans une marge transparente
    // ni au-delà d'une déchirure (ADR 0020).
    let annotee = match filigrane {
        Some(filigrane) => filigrane.poser(&annotee)?,
        None => annotee,
    };
    // Le cadre vient en dernier, sur l'image annotée et masquée : il ne voit jamais ce
    // qu'un masque couvre.
    let rendue = match &document.cadre {
        Some(cadre) => entour(cadre, annotee.largeur(), annotee.hauteur())?.poser(&annotee)?,
        None => annotee,
    };
    // La densité de l'origine passe à l'image rendue, cadre compris : elle s'affiche à la
    // même échelle que la capture (ADR 0028).
    Ok(rendue.avec_densite(origine.densite()))
}

fn premultiplie(p: &[u8; 4]) -> tiny_skia::PremultipliedColorU8 {
    ColorU8::from_rgba(p[0], p[1], p[2], p[3]).premultiply()
}

/// Copie une image sur une toile du moteur de dessin. La toile est prémultipliée : c'est la
/// convention du moteur.
pub(crate) fn vers_toile(image: &ImageRvba) -> Result<Pixmap, Erreur> {
    let (largeur, hauteur) = (image.largeur(), image.hauteur());
    let mut octets = Vec::with_capacity(image.octets().len());
    for pixel in image.octets().as_chunks::<4>().0 {
        let p = premultiplie(pixel);
        octets.extend_from_slice(&[p.red(), p.green(), p.blue(), p.alpha()]);
    }
    let taille = IntSize::from_wh(largeur, hauteur)
        .ok_or_else(|| Erreur::Image(format!("image de {largeur} × {hauteur} : trop grande")))?;
    Pixmap::from_vec(octets, taille)
        .ok_or_else(|| Erreur::Image(format!("image de {largeur} × {hauteur} : trop grande")))
}

/// Réduit une image à `largeur` × `hauteur` pixels, prémultipliée, en toile du moteur : ce
/// qu'il faut à une image qui se pose bien plus petite qu'elle n'est — le logo d'un filigrane,
/// un tampon. Réduite en une passe par le moteur, elle crènelerait : un filtre bicubique ne
/// lit que seize pixels autour de chaque point. `None` pour une taille nulle.
pub(crate) fn reduire_en_toile(image: &ImageRvba, largeur: u32, hauteur: u32) -> Option<Pixmap> {
    let premultipliee =
        ImageBuffer::<Rgba<u8>, _>::from_fn(image.largeur(), image.hauteur(), |x, y| {
            let [r, v, b, a] = image.pixel(x, y);
            let p = |c: u8| ((u16::from(c) * u16::from(a) + 127) / 255) as u8;
            Rgba([p(r), p(v), p(b), a])
        });
    let reduite = imageops::resize(&premultipliee, largeur, hauteur, FilterType::Triangle);
    let mut octets = reduite.into_raw();
    // Le filtre peut arrondir une composante au-dessus de son opacité : une couleur
    // prémultipliée ne le peut pas.
    for pixel in octets.as_chunks_mut::<4>().0 {
        let a = pixel[3];
        for c in &mut pixel[..3] {
            *c = (*c).min(a);
        }
    }
    Pixmap::from_vec(octets, IntSize::from_wh(largeur, hauteur)?)
}

/// Revient d'une toile à des pixels non prémultipliés. Un pixel que rien n'a touché reprend
/// ses octets d'`origine`, exactement : sans cela, l'aller-retour arrondirait les pixels
/// translucides et effacerait la couleur des pixels transparents, et un document sans
/// annotation ne rendrait pas son image. Sous un masque, la toile est opaque : elle ne vaut
/// l'origine prémultipliée que si l'origine a déjà, à l'octet, la couleur du masque.
pub(crate) fn depuis_toile(toile: &Pixmap, origine: &ImageRvba) -> Result<ImageRvba, Erreur> {
    let mut sortie = Vec::with_capacity(origine.octets().len());
    for (rendu, source) in toile
        .pixels()
        .iter()
        .zip(origine.octets().as_chunks::<4>().0)
    {
        if *rendu == premultiplie(source) {
            sortie.extend_from_slice(source);
        } else {
            let c = rendu.demultiply();
            sortie.extend_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
        }
    }
    Ok(
        ImageRvba::new(origine.largeur(), origine.hauteur(), sortie)?
            .avec_densite(origine.densite()),
    )
}

fn peinture(couleur: Couleur) -> Paint<'static> {
    let mut peinture = Paint::default();
    peinture.set_color_rgba8(couleur.r, couleur.v, couleur.b, couleur.a);
    peinture.anti_alias = true;
    peinture
}

fn trait_de(trace: Trace, bout: LineCap, angle: LineJoin) -> Stroke {
    Stroke {
        width: trace.epaisseur,
        line_cap: bout,
        line_join: angle,
        ..Stroke::default()
    }
}

fn tracer(toile: &mut Pixmap, chemin: &Path, trace: Trace, bout: LineCap, angle: LineJoin) {
    toile.stroke_path(
        chemin,
        &peinture(trace.couleur),
        &trait_de(trace, bout, angle),
        Transform::identity(),
        None,
    );
}

fn remplir(toile: &mut Pixmap, chemin: &Path, couleur: Couleur) {
    toile.fill_path(
        chemin,
        &peinture(couleur),
        FillRule::Winding,
        Transform::identity(),
        None,
    );
}

fn ligne_brisee(points: &[Point]) -> Option<Path> {
    let mut chemin = PathBuilder::new();
    let (premier, suite) = points.split_first()?;
    chemin.move_to(premier.x, premier.y);
    for p in suite {
        chemin.line_to(p.x, p.y);
    }
    chemin.finish()
}

fn rectangle(zone: Rect) -> Option<tiny_skia::Rect> {
    tiny_skia::Rect::from_xywh(zone.x, zone.y, zone.largeur, zone.hauteur)
}

/// Dessine une annotation, que suivent dans le document les annotations `suivantes`. Une
/// forme que le moteur ne sait pas construire — dégénérée au point de n'avoir pas de contour
/// — ne dessine rien ; la validation du document écarte celles qui auraient dû dessiner
/// quelque chose. Seuls le texte et l'étape numérotée peuvent échouer ici : leur police est
/// lue au moment du dessin.
/// Dessine l'annotation `i` sur la toile. `sans_voile` : la toile sans le voile des
/// projecteurs, que lit une loupe ; sans elle, la loupe lit la toile même.
fn dessiner(
    toile: &mut Pixmap,
    sans_voile: Option<&Pixmap>,
    annotations: &[Annotation],
    i: usize,
) -> Result<(), String> {
    let (annotation, suivantes) = (&annotations[i], &annotations[i + 1..]);
    // L'ombre d'abord, sous ce qu'elle porte (ADR 0046) ; celle d'une bulle se pose avec elle.
    if let Some(geometrie) = ombre::geometrie(annotation)
        && let Some(boite) = annotation.boite()
    {
        ombre::poser(toile, annotation, boite, geometrie, |calque, seule| {
            dessiner(calque, None, std::slice::from_ref(seule), 0)
        })?;
    }
    match annotation {
        Annotation::Ligne {
            de, vers, trace, ..
        } => {
            if let Some(chemin) = ligne_brisee(&[*de, *vers]) {
                tracer(toile, &chemin, *trace, LineCap::Round, LineJoin::Round);
            }
        }
        Annotation::Fleche {
            de,
            vers,
            trace,
            milieu: None,
            double: false,
            profil: ProfilDeFleche::Classique,
            ..
        } => fleche(toile, *de, *vers, *trace),
        Annotation::Fleche {
            de,
            vers,
            trace,
            milieu,
            double,
            profil,
            ..
        } => fleche_stylee(toile, *de, *vers, *trace, *milieu, *double, *profil),
        Annotation::Rectangle {
            zone,
            trace,
            fond,
            rotation,
            ..
        } => {
            if let Some(chemin) = rectangle(*zone)
                .map(PathBuilder::from_rect)
                .and_then(|c| tourner(c, *rotation, zone.centre()))
            {
                forme(toile, &chemin, *trace, *fond);
            }
        }
        Annotation::Ellipse {
            zone,
            trace,
            fond,
            rotation,
            ..
        } => {
            if let Some(chemin) = rectangle(*zone)
                .and_then(PathBuilder::from_oval)
                .and_then(|c| tourner(c, *rotation, zone.centre()))
            {
                forme(toile, &chemin, *trace, *fond);
            }
        }
        Annotation::Crayon { points, trace, .. } => {
            if let Some(chemin) = ligne_brisee(points) {
                tracer(toile, &chemin, *trace, LineCap::Round, LineJoin::Round);
            }
        }
        Annotation::Surligneur { points, trace } => {
            if let Some(chemin) = ligne_brisee(points) {
                // Multiplier plutôt que recouvrir : le blanc prend la teinte, le noir reste
                // noir. Le trait est tracé d'un seul tenant, donc un surlignage qui repasse
                // sur lui-même ne fonce pas.
                let mut peinture = peinture(trace.couleur);
                peinture.blend_mode = BlendMode::Multiply;
                let trait_plat = trait_de(*trace, LineCap::Butt, LineJoin::Round);
                toile.stroke_path(&chemin, &peinture, &trait_plat, Transform::identity(), None);
            }
        }
        Annotation::Masque { zone, motif } => {
            // Ce que détruiront les masques posés ensuite, une pixelisation ne le lit pas :
            // sans quoi ses pavés en garderaient la moyenne, à côté de l'aplat qui le cache.
            let detruites_ensuite: Vec<_> = suivantes
                .iter()
                .filter_map(|a| match a {
                    Annotation::Masque { zone, motif } if motif.detruit() => Some(zone),
                    _ => None,
                })
                .collect();
            let (largeur, hauteur) = (toile.width(), toile.height());
            masque::poser(
                toile.data_mut(),
                largeur,
                hauteur,
                zone,
                *motif,
                &detruites_ensuite,
            );
        }
        Annotation::Texte {
            position,
            texte: contenu,
            taille,
            couleur,
            graisse,
            contour,
            fond,
            pointe,
            alignement,
            forme: forme_de_bulle,
            queue,
            bord,
            ombre,
            rotation,
        } => {
            let mise = texte::mettre_en_page(contenu, *graisse)?;
            let dimensions = mise.dimensions(*taille);
            // Tout se construit droit, puis tourne autour du centre des lignes ; la pointe,
            // qui désigne un point de l'image, est ramenée dans ce repère.
            let centre = Point::new(
                position.x + dimensions.0 / 2.0,
                position.y + dimensions.1 / 2.0,
            );
            if let Some(chemin) = mise
                .chemin_aligne(*position, *taille, *alignement)?
                .and_then(|c| tourner(c, *rotation, centre))
            {
                if let Some(couleur_du_fond) = fond {
                    let (zone, rayon) = texte::fond(*position, dimensions, *taille);
                    let pointe = pointe.map(|p| p.tourne(centre, -*rotation));
                    if let Some(dessin) = bulle::phylactere(
                        zone,
                        rayon,
                        forme_de_bulle.unwrap_or(FormeDeBulle::Arrondie),
                        queue.unwrap_or(Queue::Pointe),
                        pointe,
                        *taille,
                    ) {
                        phylactere(
                            toile,
                            dessin,
                            *couleur_du_fond,
                            *bord,
                            *ombre,
                            *taille,
                            (*rotation, centre),
                        );
                    }
                }
                if let Some(trace) = contour {
                    // Tracé de part et d'autre du bord des lettres, puis recouvert à
                    // l'intérieur par leur remplissage : il en dépasse `epaisseur` pixels.
                    let lisere = Trace {
                        epaisseur: trace.epaisseur * 2.0,
                        ..*trace
                    };
                    tracer(toile, &chemin, lisere, LineCap::Round, LineJoin::Round);
                }
                remplir(toile, &chemin, *couleur);
            }
        }
        Annotation::Etape {
            numero,
            centre,
            taille,
            forme,
            couleur,
            ..
        } => {
            let pastille = etape::pastille(*centre, *numero, *taille, *forme)?;
            remplir(toile, &pastille.fond, *couleur);
            remplir(toile, &pastille.chiffres, couleur.encre_lisible());
        }
        // Le voile se pose une fois, à la place du premier projecteur, percé de tous.
        Annotation::Projecteur { .. } => {
            let premier = !annotations[..i]
                .iter()
                .any(|a| matches!(a, Annotation::Projecteur { .. }));
            if premier {
                projecteur::voiler(toile, annotations);
            }
        }
        Annotation::Loupe {
            zone,
            centre,
            grossissement,
            forme,
            trace,
            lien,
        } => {
            let detruites_ensuite: Vec<_> = suivantes
                .iter()
                .filter_map(|a| match a {
                    Annotation::Masque { zone, motif } if motif.detruit() => Some((zone, *motif)),
                    _ => None,
                })
                .collect();
            loupe::poser(
                toile,
                sans_voile,
                *zone,
                *centre,
                *grossissement,
                *forme,
                *trace,
                *lien,
                &detruites_ensuite,
            );
        }
        Annotation::Tampon {
            zone,
            dessin,
            opacite,
            rotation,
            ..
        } => tampon::poser(toile, *zone, dessin, *rotation, *opacite)?,
    }
    Ok(())
}

/// Le chemin tourné de `degres` autour de `centre` ; tel quel sans rotation, au point près.
fn tourner(chemin: Path, degres: f32, centre: Point) -> Option<Path> {
    if degres == 0.0 {
        return Some(chemin);
    }
    chemin.transform(Transform::from_rotate_at(degres, centre.x, centre.y))
}

/// L'opacité de l'ombre d'une bulle, sur 255 : un peu moins que celle d'une lentille, qui
/// est plus grande.
const OMBRE_DE_BULLE: u8 = 0x40;

/// Pose une bulle (ADR 0040) : son ombre, son bord, puis son fond — fond et queue d'un
/// tenant : une bulle translucide ne fonce pas là où ils se recouvrent. Le bord passe tout
/// entier à l'extérieur du fond. Une queue en trait se trace de la couleur du bord, ou à
/// défaut de celle du fond.
///
/// Ce qui doit s'unir sans foncer et ne se remplit pas d'un seul chemin — un trait et un
/// fond, un bord et son trait — se dessine opaque sur un calque, puis s'y pose avec son
/// opacité, comme une flèche courbe. Le fond seul se remplit directement : la bulle de la
/// version 4 garde ses octets.
fn phylactere(
    toile: &mut Pixmap,
    dessin: bulle::Phylactere,
    fond: Couleur,
    bord: Option<Trace>,
    ombre: bool,
    taille: f32,
    (degres, centre): (f32, Point),
) {
    let Some(plein) = tourner(dessin.plein, degres, centre) else {
        return;
    };
    let ligne = dessin.trait_.and_then(|(a, b)| {
        let (a, b) = (a.tourne(centre, degres), b.tourne(centre, degres));
        let chemin = ligne_brisee(&[a, b])?;
        let epaisseur = bord.map_or(dixieme_de_taille(taille), |t| t.epaisseur);
        Some((chemin, epaisseur))
    });
    let trait_de_ligne = |epaisseur: f32| Stroke {
        width: epaisseur,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Stroke::default()
    };
    if ombre {
        let flou = (taille * 0.3).clamp(2.0, 40.0) as u32;
        let chute = (flou / 3).max(1);
        let mut silhouette = PathBuilder::new();
        silhouette.push_path(&plein);
        if let Some((chemin, epaisseur)) = &ligne
            && let Some(epais) = chemin.stroke(&trait_de_ligne(*epaisseur), 1.0)
        {
            silhouette.push_path(&epais);
        }
        if let Some(silhouette) = silhouette.finish() {
            let b = silhouette.bounds();
            let bornes = Rect {
                x: b.x(),
                y: b.y(),
                largeur: b.width(),
                hauteur: b.height(),
            };
            loupe::poser_l_ombre(toile, &silhouette, bornes, flou, chute, OMBRE_DE_BULLE);
        }
    }
    // Le calque de ce qui s'unit : à la mesure du plein, du trait et du bord.
    let calque = |toile: &Pixmap| -> Option<(Pixmap, f32, f32)> {
        let mut b = plein.bounds();
        if let Some((chemin, _)) = &ligne {
            b = b.join(&chemin.bounds())?;
        }
        let marge = bord.map_or(0.0, |t| t.epaisseur) + ligne.as_ref().map_or(0.0, |l| l.1) + 2.0;
        let x0 = (b.x() - marge).floor().max(0.0);
        let y0 = (b.y() - marge).floor().max(0.0);
        let x1 = (b.right() + marge).ceil().min(toile.width() as f32);
        let y1 = (b.bottom() + marge).ceil().min(toile.height() as f32);
        if !(x1 > x0 && y1 > y0) {
            return None;
        }
        Some((Pixmap::new((x1 - x0) as u32, (y1 - y0) as u32)?, x0, y0))
    };
    let poser = |toile: &mut Pixmap, calque: &Pixmap, x0: f32, y0: f32, alpha: u8| {
        toile.draw_pixmap(
            x0 as i32,
            y0 as i32,
            calque.as_ref(),
            &PixmapPaint {
                opacity: f32::from(alpha) / 255.0,
                blend_mode: BlendMode::SourceOver,
                quality: FilterQuality::Nearest,
            },
            Transform::identity(),
            None,
        );
    };
    let opaque = |c: Couleur| Couleur { a: 255, ..c };
    if let Some(bord) = bord
        && let Some((mut c, x0, y0)) = calque(toile)
    {
        let ici = Transform::from_translate(-x0, -y0);
        c.stroke_path(
            &plein,
            &peinture(opaque(bord.couleur)),
            &trait_de_ligne(bord.epaisseur * 2.0),
            ici,
            None,
        );
        if let Some((chemin, epaisseur)) = &ligne {
            c.stroke_path(
                chemin,
                &peinture(opaque(bord.couleur)),
                &trait_de_ligne(*epaisseur),
                ici,
                None,
            );
        }
        // L'intérieur du fond effacé : le bord n'y passe pas, même sous un fond translucide.
        let mut gomme = Paint::default();
        gomme.set_color_rgba8(0, 0, 0, 0);
        gomme.anti_alias = true;
        gomme.blend_mode = BlendMode::Source;
        c.fill_path(&plein, &gomme, FillRule::Winding, ici, None);
        poser(toile, &c, x0, y0, bord.couleur.a);
    }
    match &ligne {
        // Le trait, de la couleur du fond, s'unit à lui.
        Some((chemin, epaisseur)) if bord.is_none() => {
            if let Some((mut c, x0, y0)) = calque(toile) {
                let ici = Transform::from_translate(-x0, -y0);
                c.fill_path(
                    &plein,
                    &peinture(opaque(fond)),
                    FillRule::Winding,
                    ici,
                    None,
                );
                c.stroke_path(
                    chemin,
                    &peinture(opaque(fond)),
                    &trait_de_ligne(*epaisseur),
                    ici,
                    None,
                );
                poser(toile, &c, x0, y0, fond.a);
            }
        }
        _ => remplir(toile, &plein, fond),
    }
}

/// L'épaisseur d'une queue en trait sans bord : un dixième de la taille, d'au moins un pixel.
fn dixieme_de_taille(taille: f32) -> f32 {
    (taille * 0.1).max(1.0)
}

fn forme(toile: &mut Pixmap, chemin: &Path, trace: Option<Trace>, fond: Option<Couleur>) {
    if let Some(couleur) = fond {
        remplir(toile, chemin, couleur);
    }
    if let Some(trace) = trace {
        tracer(toile, chemin, trace, LineCap::Butt, LineJoin::Miter);
    }
}

/// Une flèche : un fût qui s'arrête à la base de la pointe, et une pointe pleine dont le
/// sommet est exactement en `vers`. Un fût mené jusqu'au sommet dépasserait de la pointe et
/// l'émousserait de toute son épaisseur.
///
/// Plus courte que sa pointe, la flèche n'a pas de fût, et sa pointe se réduit à sa
/// longueur : une flèche ne dessine jamais derrière son point de départ.
fn fleche(toile: &mut Pixmap, de: Point, vers: Point, trace: Trace) {
    let (dx, dy) = (vers.x - de.x, vers.y - de.y);
    let longueur = (dx * dx + dy * dy).sqrt();
    if longueur.is_nan() || longueur <= 0.0 {
        return;
    }
    let (ux, uy) = (dx / longueur, dy / longueur);
    let reduction = (longueur / (POINTE_LONGUEUR * trace.epaisseur)).min(1.0);
    let pointe = POINTE_LONGUEUR * trace.epaisseur * reduction;
    let demi = POINTE_DEMI_LARGEUR * trace.epaisseur * reduction;
    let base = Point::new(vers.x - ux * pointe, vers.y - uy * pointe);

    if longueur > pointe
        && let Some(chemin) = ligne_brisee(&[de, base])
    {
        tracer(toile, &chemin, trace, LineCap::Butt, LineJoin::Round);
    }

    let mut triangle = PathBuilder::new();
    triangle.move_to(vers.x, vers.y);
    triangle.line_to(base.x - uy * demi, base.y + ux * demi);
    triangle.line_to(base.x + uy * demi, base.y - ux * demi);
    triangle.close();
    if let Some(chemin) = triangle.finish() {
        remplir(toile, &chemin, trace.couleur);
    }
}

/// Une flèche courbe, à double pointe (ADR 0034) ou d'un autre profil que le classique
/// (issues #74 et #75, ADR 0055). Son fût et ses pointes se dessinent opaques sur un calque à
/// part, puis s'y posent avec l'opacité de leur couleur : là où le fût passe sous sa pointe,
/// une couleur translucide ne fonce pas.
fn fleche_stylee(
    toile: &mut Pixmap,
    de: Point,
    vers: Point,
    trace: Trace,
    milieu: Option<Point>,
    double: bool,
    profil: ProfilDeFleche,
) {
    let Some(forme) = fleche::forme(de, vers, milieu, double, profil, trace.epaisseur) else {
        return;
    };
    // L'emprise du dessin, en pixels entiers, dans la toile : un morceau de courbe tient dans
    // le triangle de ses bouts et de son contrôle.
    let mut points: Vec<Point> = forme
        .pointes
        .iter()
        .flat_map(|p| [p.sommet, p.gauche, p.droite])
        .collect();
    if let Some((a, c, b)) = forme.fut {
        points.extend([a, c, b]);
    }
    let marge = trace.epaisseur + 2.0;
    let borne = |f: fn(f32, f32) -> f32, depart: f32, axe: fn(&Point) -> f32| {
        points.iter().map(axe).fold(depart, f)
    };
    let x0 = (borne(f32::min, f32::INFINITY, |p| p.x) - marge)
        .floor()
        .max(0.0);
    let y0 = (borne(f32::min, f32::INFINITY, |p| p.y) - marge)
        .floor()
        .max(0.0);
    let x1 = (borne(f32::max, f32::NEG_INFINITY, |p| p.x) + marge)
        .ceil()
        .min(toile.width() as f32);
    let y1 = (borne(f32::max, f32::NEG_INFINITY, |p| p.y) + marge)
        .ceil()
        .min(toile.height() as f32);
    // Faux aussi pour un nombre qui n'en est pas un.
    if !(x1 > x0 && y1 > y0) {
        return;
    }
    let Some(mut calque) = Pixmap::new((x1 - x0) as u32, (y1 - y0) as u32) else {
        return;
    };
    let ici = |p: Point| Point::new(p.x - x0, p.y - y0);
    let opaque = Trace {
        couleur: Couleur {
            a: 255,
            ..trace.couleur
        },
        ..trace
    };
    if let Some((a, c, b)) = forme.fut {
        let (a, c, b) = (ici(a), ici(c), ici(b));
        if matches!(profil, ProfilDeFleche::Effile | ProfilDeFleche::Elegant) {
            let contour = fleche::fut_effile(a, c, b, double, profil, trace.epaisseur);
            if let Some(chemin) = ligne_brisee(&contour) {
                remplir(&mut calque, &chemin, opaque.couleur);
            }
        } else {
            let mut chemin = PathBuilder::new();
            chemin.move_to(a.x, a.y);
            if milieu.is_some() {
                chemin.quad_to(c.x, c.y, b.x, b.y);
            } else {
                chemin.line_to(b.x, b.y);
            }
            if let Some(chemin) = chemin.finish() {
                tracer(&mut calque, &chemin, opaque, LineCap::Butt, LineJoin::Round);
            }
        }
    }
    for pointe in &forme.pointes {
        let (s, g, d) = (ici(pointe.sommet), ici(pointe.gauche), ici(pointe.droite));
        if profil == ProfilDeFleche::Chevron {
            let contour = fleche::contour_du_chevron(&fleche::Pointe {
                sommet: s,
                gauche: g,
                droite: d,
            });
            let mut tete = PathBuilder::new();
            tete.move_to(contour[0].x, contour[0].y);
            for p in &contour[1..] {
                tete.line_to(p.x, p.y);
            }
            tete.close();
            if let Some(chemin) = tete.finish() {
                remplir(&mut calque, &chemin, opaque.couleur);
            }
            continue;
        }
        let mut tete = PathBuilder::new();
        tete.move_to(s.x, s.y);
        tete.line_to(g.x, g.y);
        if profil == ProfilDeFleche::Ouvert {
            // Les ailes se rejoignent près du sommet. Le fût passe sous cette jonction.
            tete.line_to(
                s.x + 0.2 * (g.x + d.x - 2.0 * s.x),
                s.y + 0.2 * (g.y + d.y - 2.0 * s.y),
            );
        }
        if profil == ProfilDeFleche::Elegant {
            // Les ailes se recourbent en arrière : la base se creuse jusqu'à l'encoche, sur
            // l'axe, où le fût la rejoint.
            let k = fleche::ENCOCHE_ELEGANTE / 2.0;
            tete.line_to(
                s.x + k * (g.x + d.x - 2.0 * s.x),
                s.y + k * (g.y + d.y - 2.0 * s.y),
            );
        }
        tete.line_to(d.x, d.y);
        tete.close();
        if let Some(chemin) = tete.finish() {
            remplir(&mut calque, &chemin, opaque.couleur);
        }
    }
    toile.draw_pixmap(
        x0 as i32,
        y0 as i32,
        calque.as_ref(),
        &PixmapPaint {
            opacity: f32::from(trace.couleur.a) / 255.0,
            blend_mode: BlendMode::SourceOver,
            quality: FilterQuality::Nearest,
        },
        Transform::identity(),
        None,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Bord, FORMAT, Filigrane, FormeEtape, GenreMasque, Graisse, Origine, RectPx, Silhouette,
        ZoneMasque, empreinte_sha256, encoder_png, ombre,
    };

    const BLANC: [u8; 4] = [255, 255, 255, 255];
    const ROUGE: Couleur = Couleur::opaque(255, 0, 0);

    fn unie(largeur: u32, hauteur: u32, pixel: [u8; 4]) -> ImageRvba {
        ImageRvba::new(largeur, hauteur, pixel.repeat((largeur * hauteur) as usize)).unwrap()
    }

    /// Une image dont chaque pixel diffère de ses voisins, opaque : un « contenu » qu'on
    /// reconnaît s'il transparaît.
    fn bruit(largeur: u32, hauteur: u32, sel: u32) -> ImageRvba {
        let mut octets = Vec::new();
        for i in 0..largeur * hauteur {
            let v = crate::alea::melanger(u64::from(i) << 32 | u64::from(sel));
            octets.extend_from_slice(&[v as u8, (v >> 8) as u8, (v >> 16) as u8, 255]);
        }
        ImageRvba::new(largeur, hauteur, octets).unwrap()
    }

    fn document(image: &ImageRvba, annotations: Vec<Annotation>) -> Document {
        Document {
            format: FORMAT.into(),
            origine: Origine {
                fichier: "origine.png".into(),
                sha256: "0".repeat(64),
                largeur: image.largeur(),
                hauteur: image.hauteur(),
            },
            provenance: None,
            annotations,
            cadre: None,
            rognage: None,
            illustration: None,
            cotes: vec![],
            objets: Default::default(),
            reperes: None,
        }
    }

    fn rendu(image: &ImageRvba, annotations: Vec<Annotation>) -> ImageRvba {
        rendre(&document(image, annotations), image).unwrap()
    }

    fn trace(couleur: Couleur, epaisseur: f32) -> Trace {
        Trace { couleur, epaisseur }
    }

    const COUPEE: RectPx = RectPx {
        x: 14,
        y: 9,
        largeur: 30,
        hauteur: 22,
    };

    /// Ce qui lit l'image loin de ce qu'il dessine : une pixelisation à cheval sur le bord, un
    /// projecteur, une loupe dont le détail est coupé.
    fn qui_lisent_l_image() -> Vec<Annotation> {
        vec![
            Annotation::Masque {
                zone: ZoneMasque::Rectangle(RectPx {
                    x: 8,
                    y: 4,
                    largeur: 18,
                    hauteur: 13,
                }),
                motif: GenreMasque::Pixelisation { grain: 5 },
            },
            Annotation::Projecteur {
                zone: Rect {
                    x: 20.0,
                    y: 12.0,
                    largeur: 30.0,
                    hauteur: 12.0,
                },
                forme: Silhouette::Rectangle,
                voile: Couleur {
                    r: 11,
                    v: 13,
                    b: 18,
                    a: 156,
                },
            },
            Annotation::Loupe {
                zone: RectPx {
                    x: 1,
                    y: 1,
                    largeur: 7,
                    hauteur: 6,
                },
                centre: Point::new(30.0, 22.0),
                grossissement: 2,
                forme: Silhouette::Rectangle,
                trace: trace(ROUGE, 1.0),
                lien: None,
            },
        ]
    }

    /// L'ADR 0059 : le rognage découpe l'image annotée et masquée. Recadrer ne change aucun
    /// pixel de ce qui reste.
    #[test]
    fn rogner_garde_les_pixels_de_l_image_annotee() {
        let image = bruit(60, 40, 3).avec_densite(crate::Densite::depuis_ppp(144.0));
        let entier = document(&image, qui_lisent_l_image());
        let rogne = Document {
            rognage: Some(COUPEE),
            ..entier.clone()
        };
        let attendu = crate::decouper(&rendre(&entier, &image).unwrap(), Some(COUPEE)).unwrap();
        let sortie = rendre(&rogne, &image).unwrap();
        assert_eq!((sortie.largeur(), sortie.hauteur()), (30, 22));
        assert!(sortie == attendu, "des pixels ont changé");
        assert_eq!(sortie.densite(), image.densite());
    }

    /// Le cadre se refait autour de ce qui reste : il n'est pas coupé avec la capture. Une
    /// image gardée ouverte ne ressert pas l'entour d'une autre taille.
    #[test]
    fn le_cadre_entoure_ce_qui_reste_et_suit_le_rognage() {
        let image = bruit(60, 40, 4);
        let cadre = Cadre {
            bord: Bord::Arrondi { rayon: 4 },
            marge: 6,
            fond: Some(Couleur::opaque(250, 250, 250)),
            ..Cadre::default()
        };
        let png = crate::encoder_png(&image).unwrap();
        let (mut doc, _) = Document::nouveau("origine.png", &png).unwrap();
        doc.cadre = Some(cadre.clone());
        let origine = OrigineChargee::charger(&doc.origine, &png).unwrap();
        for zone in [
            None,
            Some(COUPEE),
            Some(RectPx {
                largeur: 12,
                ..COUPEE
            }),
            None,
        ] {
            doc.rognage = zone;
            let sortie = origine.aplatir(&doc).unwrap();
            let reste = crate::decouper(&image, zone).unwrap();
            let attendu = Entour::preparer(&cadre, reste.largeur(), reste.hauteur())
                .unwrap()
                .poser(&reste)
                .unwrap();
            assert!(sortie == attendu, "{zone:?}");
        }
    }

    /// Le filigrane marque ce qu'on partage : posé avant le rognage, il partirait avec le coin
    /// coupé.
    #[test]
    fn le_filigrane_se_pose_sur_ce_qui_reste() {
        let image = unie(160, 120, [240, 240, 240, 255]);
        let zone = RectPx {
            x: 10,
            y: 10,
            largeur: 80,
            hauteur: 60,
        };
        let filigrane = Filigrane {
            texte: "Essai".into(),
            ..Filigrane::default()
        }
        .preparer()
        .unwrap();
        let mut doc = document(&image, vec![]);
        doc.rognage = Some(zone);
        let sortie = rendre_avec(&doc, &image, |_, _, _| unreachable!(), Some(&filigrane)).unwrap();
        let attendu = filigrane
            .poser(&crate::decouper(&image, Some(zone)).unwrap())
            .unwrap();
        assert!(sortie == attendu);
        assert!(
            sortie != crate::decouper(&image, Some(zone)).unwrap(),
            "le filigrane ne se voit pas"
        );
    }

    fn pixel_de(c: Couleur) -> [u8; 4] {
        [c.r, c.v, c.b, c.a]
    }

    fn proche(a: [u8; 4], b: [u8; 4], tolerance: i32) -> bool {
        a.iter()
            .zip(b)
            .all(|(x, y)| (i32::from(*x) - i32::from(y)).abs() <= tolerance)
    }

    // --- Ce que le rendu ne doit pas toucher ---------------------------------------------

    #[test]
    fn sans_annotation_l_image_sort_a_l_octet_pres() {
        // Opaques, translucides, et transparents de couleur non nulle : les deux derniers
        // ne survivent pas à un aller-retour prémultiplié naïf.
        let mut octets = Vec::new();
        for i in 0..64u32 {
            octets.extend_from_slice(&[(i * 4) as u8, 200, (255 - i) as u8, (i * 4) as u8]);
        }
        octets[3] = 0; // transparent, couleur (0, 200, 255)
        octets[7] = 1; // presque transparent, couleur (4, 200, 254)
        let image = ImageRvba::new(8, 8, octets).unwrap();
        assert_eq!(rendu(&image, vec![]), image);
    }

    #[test]
    fn hors_d_une_annotation_l_image_sort_a_l_octet_pres() {
        let image = bruit(40, 30, 1);
        let sortie = rendu(
            &image,
            vec![Annotation::Rectangle {
                zone: Rect {
                    x: 10.0,
                    y: 10.0,
                    largeur: 10.0,
                    hauteur: 10.0,
                },
                trace: None,
                fond: Some(ROUGE),
                rotation: 0.0,
                ombre: false,
            }],
        );
        for y in 0..30 {
            for x in 0..40 {
                let dedans = (10..20).contains(&x) && (10..20).contains(&y);
                let attendu = if dedans {
                    pixel_de(ROUGE)
                } else {
                    image.pixel(x, y)
                };
                assert_eq!(sortie.pixel(x, y), attendu, "pixel ({x}, {y})");
            }
        }
    }

    /// Tourné d'un quart de tour autour de son centre, un rectangle de 20 × 10 couvre les
    /// pixels d'un rectangle de 10 × 20 au même centre ; un demi-tour ne change rien.
    #[test]
    fn un_rectangle_tourne_autour_de_son_centre() {
        let image = unie(40, 40, [255; 4]);
        let rectangle = |zone: Rect, rotation| Annotation::Rectangle {
            zone,
            trace: None,
            fond: Some(ROUGE),
            rotation,
            ombre: false,
        };
        let large = Rect {
            x: 10.0,
            y: 15.0,
            largeur: 20.0,
            hauteur: 10.0,
        };
        let haut = Rect {
            x: 15.0,
            y: 10.0,
            largeur: 10.0,
            hauteur: 20.0,
        };
        let droit = rendu(&image, vec![rectangle(haut, 0.0)]);
        for rotation in [90.0, -90.0, 270.0] {
            let tourne = rendu(&image, vec![rectangle(large, rotation)]);
            for y in 0..40 {
                for x in 0..40 {
                    assert!(
                        proche(tourne.pixel(x, y), droit.pixel(x, y), 2),
                        "{rotation} : ({x}, {y})"
                    );
                }
            }
        }
        assert_eq!(
            rendu(&image, vec![rectangle(large, 180.0)]),
            rendu(&image, vec![rectangle(large, 0.0)])
        );
        // Un huitième de tour, dans le sens horaire à l'écran : le grand axe descend vers la
        // droite. Le coin haut gauche de la zone reste peint, le coin haut droit ne l'est
        // plus, et le rectangle déborde de sa zone en bas à droite.
        let biais = rendu(&image, vec![rectangle(large, 45.0)]);
        assert_eq!(biais.pixel(20, 20), pixel_de(ROUGE));
        assert_eq!(
            biais.pixel(11, 16),
            pixel_de(ROUGE),
            "coin haut gauche, dedans"
        );
        assert_eq!(biais.pixel(28, 16), [255; 4], "coin haut droit, dehors");
        assert_eq!(
            biais.pixel(25, 26),
            pixel_de(ROUGE),
            "hors de la zone, dedans"
        );
    }

    #[test]
    fn une_origine_chargee_ne_rend_que_les_documents_de_son_image() {
        let png_a = encoder_png(&bruit(20, 10, 1)).unwrap();
        let png_b = encoder_png(&bruit(20, 10, 2)).unwrap();
        let (mut doc_a, _) = Document::nouveau("a.png", &png_a).unwrap();
        let (doc_b, _) = Document::nouveau("b.png", &png_b).unwrap();
        doc_a.annotations.push(Annotation::Ligne {
            de: Point::new(1.0, 1.0),
            vers: Point::new(15.0, 8.0),
            trace: trace(ROUGE, 2.0),
            ombre: false,
        });

        // Charger refuse des octets qui ne sont pas ceux du document.
        assert!(matches!(
            OrigineChargee::charger(&doc_a.origine, &png_b),
            Err(Erreur::OrigineDifferente(_))
        ));
        // Une fois chargée, l'image rend son document comme `aplatir`…
        let a = OrigineChargee::charger(&doc_a.origine, &png_a).unwrap();
        assert_eq!(
            a.aplatir(&doc_a).unwrap(),
            aplatir(&doc_a, &png_a).unwrap().image
        );
        // …et refuse celui d'une autre image, de même taille.
        assert!(matches!(
            a.aplatir(&doc_b),
            Err(Erreur::OrigineDifferente(_))
        ));
    }

    /// L'éditeur garde l'entour du cadre d'un rendu à l'autre : il doit rendre ce que rend
    /// `aplatir`, et le refaire dès que le cadre change — un entour périmé montrerait un
    /// cadre et en exporterait un autre.
    #[test]
    fn une_origine_chargee_rend_le_cadre_d_aplatir_et_suit_ses_changements() {
        let png = encoder_png(&bruit(30, 20, 3)).unwrap();
        let (mut doc, _) = Document::nouveau("a.png", &png).unwrap();
        let chargee = OrigineChargee::charger(&doc.origine, &png).unwrap();
        let cadres = [
            crate::Cadre {
                marge: 3,
                fond: Some(ROUGE),
                ..crate::Cadre::default()
            },
            crate::Cadre {
                marge: 5,
                fond: Some(ROUGE),
                ..crate::Cadre::default()
            },
            crate::Cadre {
                bord: crate::Bord::Arrondi { rayon: 4 },
                marge: 5,
                fond: Some(ROUGE),
                ..crate::Cadre::default()
            },
        ];
        for cadre in cadres.iter().chain(cadres.iter().rev()) {
            doc.cadre = Some(cadre.clone());
            assert_eq!(
                chargee.aplatir(&doc).unwrap(),
                aplatir(&doc, &png).unwrap().image,
                "{cadre:?}"
            );
        }
        doc.cadre = None;
        assert_eq!(chargee.aplatir(&doc).unwrap(), bruit(30, 20, 3));
    }

    /// Le filigrane marque la capture, pas son cadre (ADR 0020) : un pixel que la capture ne
    /// fait pas varier — la marge transparente, l'ombre, le creux d'une déchirure — ne varie
    /// pas non plus avec le filigrane. Posé sur l'image encadrée, une mosaïque flotterait
    /// au-delà des dents, dans le vide autour de la capture.
    #[test]
    fn le_filigrane_se_pose_sur_la_capture_sous_son_cadre() {
        let cadre = crate::Cadre {
            bord: crate::Bord::Dechire {
                cotes: crate::Cote::TOUS.to_vec(),
                profondeur: 6,
                pas: 10,
                graine: 7,
            },
            ombre: Some(crate::Ombre {
                couleur: Couleur {
                    r: 0,
                    v: 0,
                    b: 0,
                    a: 0x50,
                },
                flou: 4,
                decalage: [1, 2],
            }),
            marge: 12,
            ..crate::Cadre::default()
        };
        let rendre = |pixel: [u8; 4], filigrane: Option<&FiligranePret>| {
            let png = encoder_png(&unie(120, 80, pixel)).unwrap();
            let (mut doc, _) = Document::nouveau("a.png", &png).unwrap();
            doc.cadre = Some(cadre.clone());
            aplatir_avec(&doc, &png, filigrane).unwrap().image
        };
        let filigrane = crate::Filigrane {
            texte: "Confidentiel".into(),
            couleur: Couleur::opaque(255, 255, 255),
            lisere: None,
            opacite: 100,
            hauteur: crate::Hauteur::Fixe { pixels: 14.0 },
            angle: 30.0,
            disposition: crate::Disposition::Mosaique { ecart: 0.0 },
            ..crate::Filigrane::default()
        }
        .preparer()
        .unwrap();
        let noire = rendre([0, 0, 0, 255], None);
        let blanche = rendre(BLANC, None);
        let marquee = rendre([0, 0, 0, 255], Some(&filigrane));
        assert_eq!(
            (marquee.largeur(), marquee.hauteur()),
            (noire.largeur(), noire.hauteur())
        );
        let mut touches = 0;
        for y in 0..noire.hauteur() {
            for x in 0..noire.largeur() {
                let (avant, apres) = (noire.pixel(x, y), marquee.pixel(x, y));
                if avant == apres {
                    continue;
                }
                touches += 1;
                assert_ne!(
                    avant,
                    blanche.pixel(x, y),
                    "({x}, {y}) : le filigrane touche un pixel que la capture ne touche pas"
                );
            }
        }
        assert!(touches > 500, "{touches} pixels marqués");
    }

    /// La densité de l'original passe à l'image rendue, quel que soit le chemin : des
    /// annotations, un filigrane, un cadre qui agrandit l'image. Perdue en route, l'image
    /// rendue s'afficherait deux fois trop grande, sans que rien ne le montre (ADR 0028).
    #[test]
    fn la_densite_de_l_original_passe_a_l_image_rendue() {
        let retina = crate::Densite::depuis_ppp(144.0);
        let filigrane = crate::Filigrane {
            texte: "Confidentiel".into(),
            ..crate::Filigrane::default()
        }
        .preparer()
        .unwrap();
        for densite in [retina, None] {
            let png = encoder_png(&bruit(40, 30, 4).avec_densite(densite)).unwrap();
            let (mut doc, _) = Document::nouveau("a.png", &png).unwrap();
            doc.annotations.push(Annotation::Ligne {
                de: Point::new(1.0, 1.0),
                vers: Point::new(30.0, 20.0),
                trace: trace(ROUGE, 2.0),
                ombre: false,
            });
            assert_eq!(aplatir(&doc, &png).unwrap().image.densite(), densite);
            assert_eq!(
                aplatir_avec(&doc, &png, Some(&filigrane))
                    .unwrap()
                    .image
                    .densite(),
                densite
            );
            doc.cadre = Some(crate::Cadre {
                marge: 6,
                fond: Some(ROUGE),
                ..crate::Cadre::default()
            });
            let encadree = aplatir_avec(&doc, &png, Some(&filigrane)).unwrap().image;
            assert_eq!(encadree.largeur(), 52);
            assert_eq!(encadree.densite(), densite);
            // Le filigrane seul, sur une image sans document.
            let image = bruit(40, 30, 5).avec_densite(densite);
            assert_eq!(filigrane.poser(&image).unwrap().densite(), densite);
        }
    }

    #[test]
    fn refuse_une_image_qui_n_a_pas_la_taille_du_document() {
        let doc = document(&unie(20, 10, BLANC), vec![]);
        assert!(matches!(
            rendre(&doc, &unie(10, 20, BLANC)),
            Err(Erreur::OrigineDifferente(_))
        ));
    }

    #[test]
    fn refuse_de_rendre_un_document_invalide() {
        let image = unie(20, 10, BLANC);
        let hors = Annotation::Masque {
            zone: ZoneMasque::Rectangle(RectPx {
                x: 20,
                y: 0,
                largeur: 5,
                hauteur: 5,
            }),
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        };
        assert!(matches!(
            rendre(&document(&image, vec![hors]), &image),
            Err(Erreur::DocumentInvalide(_))
        ));
    }

    // --- Les masques ---------------------------------------------------------------------

    fn aplat(x: u32, y: u32, largeur: u32, hauteur: u32) -> Annotation {
        Annotation::Masque {
            zone: ZoneMasque::Rectangle(RectPx {
                x,
                y,
                largeur,
                hauteur,
            }),
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(10, 20, 30),
            },
        }
    }

    fn mosaique(x: u32, y: u32, largeur: u32, hauteur: u32, graine: u32) -> Annotation {
        Annotation::Masque {
            zone: ZoneMasque::Rectangle(RectPx {
                x,
                y,
                largeur,
                hauteur,
            }),
            motif: GenreMasque::Mosaique {
                couleur: Couleur::opaque(128, 128, 128),
                grain: 4,
                graine,
            },
        }
    }

    #[test]
    fn un_aplat_couvre_sa_zone_exactement() {
        let image = bruit(30, 20, 2);
        let sortie = rendu(&image, vec![aplat(5, 4, 12, 7)]);
        for y in 0..20 {
            for x in 0..30 {
                let dedans = (5..17).contains(&x) && (4..11).contains(&y);
                let attendu = if dedans {
                    [10, 20, 30, 255]
                } else {
                    image.pixel(x, y)
                };
                assert_eq!(sortie.pixel(x, y), attendu, "pixel ({x}, {y})");
            }
        }
    }

    #[test]
    fn un_masque_qui_deborde_couvre_ce_qui_est_dans_l_image() {
        let image = bruit(30, 20, 3);
        let sortie = rendu(&image, vec![aplat(25, 15, 100, 100)]);
        assert_eq!(sortie.pixel(24, 15), image.pixel(24, 15));
        assert_eq!(sortie.pixel(25, 14), image.pixel(25, 14));
        assert_eq!(sortie.pixel(25, 15), [10, 20, 30, 255]);
        assert_eq!(sortie.pixel(29, 19), [10, 20, 30, 255]);
    }

    fn masque(zone: ZoneMasque, motif: GenreMasque) -> Annotation {
        Annotation::Masque { zone, motif }
    }

    fn rect_px(x: u32, y: u32, largeur: u32, hauteur: u32) -> RectPx {
        RectPx {
            x,
            y,
            largeur,
            hauteur,
        }
    }

    fn contour(points: &[[u32; 2]]) -> ZoneMasque {
        ZoneMasque::Contour(points.iter().map(|&p| p.into()).collect())
    }

    fn pixelisation(zone: ZoneMasque, grain: u32) -> Annotation {
        masque(zone, GenreMasque::Pixelisation { grain })
    }

    /// Les pixels que couvrent les masques qui détruisent — aplats et mosaïques.
    fn sous_un_masque_qui_detruit(
        annotations: &[Annotation],
        largeur: u32,
        hauteur: u32,
    ) -> Vec<bool> {
        let mut couverts = vec![false; (largeur * hauteur) as usize];
        for a in annotations {
            if let Annotation::Masque { zone, motif } = a
                && motif.detruit()
            {
                masque::segments(zone, largeur, hauteur, |y, x0, x1| {
                    for x in x0..x1 {
                        couverts[(y * largeur + x) as usize] = true;
                    }
                });
            }
        }
        couverts
    }

    /// La garde du masque (spécification, § 5.3 ; ADR 0022). Deux images qui ne diffèrent
    /// que sous les aplats et les mosaïques doivent donner la même image aplatie, à l'octet :
    /// rien de ce qu'ils couvrent n'a pesé — quelle que soit leur forme, et même quand une
    /// pixelisation, qui lit ce qu'elle couvre, est posée sous eux ou sur eux.
    #[test]
    fn ce_qui_est_sous_un_masque_n_influence_pas_l_image_aplatie() {
        let masques = vec![
            // Posée avant l'aplat, et à cheval sur lui : ses pavés du bord couvrent des
            // pixels que l'aplat cachera, et d'autres qui resteront visibles.
            pixelisation(ZoneMasque::Rectangle(rect_px(0, 0, 22, 14)), 5),
            aplat(3, 2, 12, 8),
            masque(
                ZoneMasque::Ellipse(rect_px(20, 12, 30, 30)),
                GenreMasque::Mosaique {
                    couleur: Couleur::opaque(128, 128, 128),
                    grain: 4,
                    graine: 7,
                },
            ),
            // Posée après la mosaïque : elle lit la mosaïque, pas ce qu'elle cache.
            pixelisation(contour(&[[18, 10], [38, 14], [30, 28], [16, 24]]), 4),
            // Une autre, avant un contour d'aplat qui la croise.
            pixelisation(ZoneMasque::Ellipse(rect_px(0, 14, 20, 16)), 6),
            masque(
                contour(&[[2, 16], [14, 18], [6, 29], [16, 27], [1, 22]]),
                GenreMasque::Aplat {
                    couleur: Couleur::opaque(200, 10, 90),
                },
            ),
        ];
        let sous_un_masque = sous_un_masque_qui_detruit(&masques, 40, 30);
        let (une, mut autre) = (bruit(40, 30, 4), bruit(40, 30, 4).octets().to_vec());
        let secret = bruit(40, 30, 5);
        for y in 0..30u32 {
            for x in 0..40u32 {
                if sous_un_masque[(y * 40 + x) as usize] {
                    let i = ((y * 40 + x) * 4) as usize;
                    autre[i..i + 4].copy_from_slice(&secret.pixel(x, y));
                    // Translucide ici, transparent là : l'opacité de ce qui est couvert ne
                    // doit pas davantage transparaître que sa couleur.
                    autre[i + 3] = (x * 7 + y) as u8;
                }
            }
        }
        let autre = ImageRvba::new(40, 30, autre).unwrap();
        assert_ne!(une, autre);

        let (a, b) = (rendu(&une, masques.clone()), rendu(&autre, masques));
        assert_eq!(a, b);
    }

    /// L'inverse, dit franchement : une pixelisation n'est pas un masque qui détruit. Ce
    /// qu'elle couvre se retrouve dans ses pavés.
    #[test]
    fn une_pixelisation_lit_ce_qu_elle_couvre() {
        let zone = ZoneMasque::Rectangle(rect_px(4, 4, 16, 12));
        let (une, autre) = (bruit(30, 20, 6), bruit(30, 20, 7));
        assert_ne!(
            rendu(&une, vec![pixelisation(zone.clone(), 4)]),
            rendu(&autre, vec![pixelisation(zone, 4)])
        );
    }

    #[test]
    fn une_pixelisation_donne_a_chaque_pave_la_moyenne_de_ce_qu_il_couvre() {
        let image = bruit(30, 20, 8);
        let (x0, y0, grain) = (3u32, 2u32, 4u32);
        let sortie = rendu(
            &image,
            vec![pixelisation(
                ZoneMasque::Rectangle(rect_px(x0, y0, 14, 9)),
                grain,
            )],
        );
        for y in 0..20 {
            for x in 0..30 {
                let dedans = (x0..x0 + 14).contains(&x) && (y0..y0 + 9).contains(&y);
                if !dedans {
                    assert_eq!(sortie.pixel(x, y), image.pixel(x, y), "pixel ({x}, {y})");
                    continue;
                }
                // Le pavé, compté depuis le coin de la zone, et coupé par son bord.
                let (px, py) = (x0 + (x - x0) / grain * grain, y0 + (y - y0) / grain * grain);
                let (fx, fy) = ((px + grain).min(x0 + 14), (py + grain).min(y0 + 9));
                let mut somme = [0u32; 3];
                for yy in py..fy {
                    for xx in px..fx {
                        for (s, c) in somme.iter_mut().zip(image.pixel(xx, yy)) {
                            *s += u32::from(c);
                        }
                    }
                }
                let n = (fx - px) * (fy - py);
                let attendu = somme.map(|s| ((s + n / 2) / n) as u8);
                assert_eq!(
                    sortie.pixel(x, y),
                    [attendu[0], attendu[1], attendu[2], 255],
                    "pixel ({x}, {y})"
                );
            }
        }
    }

    /// La moyenne se fait sur des couleurs prémultipliées : un pixel transparent ne teinte
    /// pas le pavé de noir, il le rend à moitié transparent.
    #[test]
    fn une_pixelisation_moyenne_les_couleurs_et_leur_opacite() {
        let mut octets = Vec::new();
        for x in 0..2 {
            octets.extend_from_slice(if x == 0 {
                &[255, 0, 0, 255]
            } else {
                &[0, 0, 0, 0]
            });
        }
        let image = ImageRvba::new(2, 1, octets).unwrap();
        let sortie = rendu(
            &image,
            vec![pixelisation(ZoneMasque::Rectangle(rect_px(0, 0, 2, 1)), 4)],
        );
        assert_eq!(sortie.pixel(0, 0), [255, 0, 0, 128]);
        assert_eq!(sortie.pixel(1, 0), [255, 0, 0, 128]);
    }

    #[test]
    fn une_pixelisation_posee_sur_un_aplat_ne_montre_que_l_aplat() {
        let image = bruit(30, 20, 9);
        let sortie = rendu(
            &image,
            vec![
                aplat(4, 4, 12, 8),
                pixelisation(ZoneMasque::Rectangle(rect_px(4, 4, 12, 8)), 4),
            ],
        );
        for y in 4..12 {
            for x in 4..16 {
                assert_eq!(sortie.pixel(x, y), [10, 20, 30, 255], "pixel ({x}, {y})");
            }
        }
    }

    /// Une ellipse ou un contour couvre exactement les pixels de sa zone : l'aplat, la
    /// mosaïque et la pixelisation y écrivent, et nulle part ailleurs.
    #[test]
    fn un_masque_en_ellipse_ou_en_contour_ne_touche_que_sa_zone() {
        let image = bruit(40, 30, 10);
        for zone in [
            ZoneMasque::Ellipse(rect_px(5, 3, 27, 19)),
            contour(&[[2, 2], [30, 6], [12, 12], [36, 27], [4, 25]]),
        ] {
            for motif in [
                GenreMasque::Aplat {
                    couleur: Couleur::opaque(10, 20, 30),
                },
                GenreMasque::Mosaique {
                    couleur: Couleur::opaque(128, 128, 128),
                    grain: 3,
                    graine: 2,
                },
                GenreMasque::Pixelisation { grain: 5 },
            ] {
                let annotation = masque(zone.clone(), motif);
                let couverts = sous_un_masque_qui_detruit(
                    &[masque(
                        zone.clone(),
                        GenreMasque::Aplat {
                            couleur: Couleur::opaque(0, 0, 0),
                        },
                    )],
                    40,
                    30,
                );
                let sortie = rendu(&image, vec![annotation]);
                for y in 0..30 {
                    for x in 0..40 {
                        let dedans = couverts[(y * 40 + x) as usize];
                        if !dedans {
                            assert_eq!(
                                sortie.pixel(x, y),
                                image.pixel(x, y),
                                "{zone:?} {motif:?} : pixel ({x}, {y}) hors de la zone"
                            );
                        } else if motif.detruit() {
                            assert_ne!(
                                sortie.pixel(x, y),
                                image.pixel(x, y),
                                "{zone:?} {motif:?} : pixel ({x}, {y}) laissé"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn une_mosaique_est_opaque_pavee_et_ne_tient_qu_a_sa_graine() {
        let image = unie(40, 30, [0, 0, 0, 0]);
        let sortie = rendu(&image, vec![mosaique(8, 8, 16, 12, 7)]);
        let mut teintes = std::collections::BTreeSet::new();
        for y in 8..20 {
            for x in 8..24 {
                let p = sortie.pixel(x, y);
                assert_eq!(p[3], 255, "pixel ({x}, {y}) translucide");
                // Un pavé de 4 pixels de côté, compté depuis le coin de la zone.
                assert_eq!(
                    p,
                    sortie.pixel(8 + (x - 8) / 4 * 4, 8 + (y - 8) / 4 * 4),
                    "pixel ({x}, {y})"
                );
                teintes.insert(p);
            }
        }
        assert!(
            teintes.len() >= 6,
            "12 pavés et seulement {} teintes",
            teintes.len()
        );
        assert_eq!(sortie.pixel(7, 8), [0, 0, 0, 0]);
        assert_eq!(sortie.pixel(24, 8), [0, 0, 0, 0]);

        assert_eq!(sortie, rendu(&image, vec![mosaique(8, 8, 16, 12, 7)]));
        assert_ne!(sortie, rendu(&image, vec![mosaique(8, 8, 16, 12, 8)]));
    }

    #[test]
    fn le_motif_d_une_mosaique_suit_sa_zone() {
        let image = unie(40, 30, BLANC);
        let (ici, la) = (
            rendu(&image, vec![mosaique(4, 4, 16, 12, 7)]),
            rendu(&image, vec![mosaique(9, 7, 16, 12, 7)]),
        );
        for y in 0..12 {
            for x in 0..16 {
                assert_eq!(
                    ici.pixel(4 + x, 4 + y),
                    la.pixel(9 + x, 7 + y),
                    "décalage ({x}, {y})"
                );
            }
        }
    }

    #[test]
    fn l_ordre_des_annotations_est_celui_du_dessin() {
        let image = unie(30, 20, BLANC);
        let carre = Annotation::Rectangle {
            zone: Rect {
                x: 5.0,
                y: 5.0,
                largeur: 10.0,
                hauteur: 10.0,
            },
            trace: None,
            fond: Some(ROUGE),
            rotation: 0.0,
            ombre: false,
        };
        let dessus = rendu(&image, vec![aplat(0, 0, 30, 20), carre.clone()]);
        assert_eq!(dessus.pixel(10, 10), pixel_de(ROUGE));
        let dessous = rendu(&image, vec![carre, aplat(0, 0, 30, 20)]);
        assert_eq!(dessous.pixel(10, 10), [10, 20, 30, 255]);
    }

    // --- Les formes ----------------------------------------------------------------------

    #[test]
    fn une_ligne_a_l_epaisseur_de_son_trait() {
        let image = unie(60, 40, BLANC);
        let sortie = rendu(
            &image,
            vec![Annotation::Ligne {
                de: Point::new(10.0, 20.0),
                vers: Point::new(50.0, 20.0),
                trace: trace(ROUGE, 4.0),
                ombre: false,
            }],
        );
        for y in 18..22 {
            assert_eq!(sortie.pixel(30, y), pixel_de(ROUGE), "rangée {y}");
        }
        assert_eq!(sortie.pixel(30, 17), BLANC);
        assert_eq!(sortie.pixel(30, 22), BLANC);
        assert_eq!(sortie.pixel(5, 20), BLANC);
        assert_eq!(sortie.pixel(55, 20), BLANC);
    }

    #[test]
    fn une_fleche_a_sa_pointe_en_vers_et_son_fut_s_arrete_avant() {
        let image = unie(80, 40, BLANC);
        let fleche = |de: Point, vers: Point| {
            rendu(
                &image,
                vec![Annotation::Fleche {
                    de,
                    vers,
                    trace: trace(ROUGE, 4.0),
                    milieu: None,
                    double: false,
                    profil: Default::default(),
                    ombre: false,
                }],
            )
        };
        let droite = fleche(Point::new(10.0, 20.0), Point::new(60.0, 20.0));
        // Le fût : 4 pixels d'épaisseur, pas davantage.
        assert_eq!(droite.pixel(30, 19), pixel_de(ROUGE));
        assert_eq!(droite.pixel(30, 14), BLANC);
        // La pointe : 16 pixels de long, 8 de demi-largeur à sa base, en x = 44.
        assert_eq!(droite.pixel(45, 14), pixel_de(ROUGE));
        assert_eq!(droite.pixel(45, 25), pixel_de(ROUGE));
        assert_eq!(droite.pixel(50, 20), pixel_de(ROUGE));
        assert_eq!(droite.pixel(43, 14), BLANC);
        // Rien au-delà du sommet, et le fût ne dépasse pas des flancs près du sommet.
        assert_eq!(droite.pixel(61, 20), BLANC);
        assert_ne!(droite.pixel(57, 18), pixel_de(ROUGE));

        // La même, retournée : la pointe change de bout.
        let gauche = fleche(Point::new(60.0, 20.0), Point::new(10.0, 20.0));
        assert_eq!(gauche.pixel(24, 14), pixel_de(ROUGE));
        assert_eq!(gauche.pixel(45, 14), BLANC);
        assert_eq!(gauche.pixel(8, 20), BLANC);
    }

    #[test]
    fn une_fleche_plus_courte_que_sa_pointe_ne_deborde_pas_de_son_depart() {
        let image = unie(60, 40, BLANC);
        let sortie = rendu(
            &image,
            vec![Annotation::Fleche {
                de: Point::new(30.0, 20.0),
                vers: Point::new(36.0, 20.0),
                trace: trace(ROUGE, 4.0),
                milieu: None,
                double: false,
                profil: Default::default(),
                ombre: false,
            }],
        );
        // Une pointe de 16 pixels aurait sa base en x = 20, 10 pixels derrière le départ.
        // Réduite à la longueur de la flèche, elle va de x = 30 à x = 36.
        assert_eq!(sortie.pixel(31, 20), pixel_de(ROUGE));
        assert_eq!(sortie.pixel(28, 20), BLANC);
        assert_eq!(sortie.pixel(37, 20), BLANC);
        // Et elle garde la forme d'une pointe : plus large à sa base qu'à son sommet.
        assert_eq!(sortie.pixel(30, 21), pixel_de(ROUGE));
        assert_eq!(sortie.pixel(35, 22), BLANC);
    }

    // --- Les styles de la flèche et du texte (issue #43, ADR 0034) -----------------------

    fn fleche_de(
        de: Point,
        vers: Point,
        milieu: Option<Point>,
        double: bool,
        c: Couleur,
    ) -> Annotation {
        Annotation::Fleche {
            de,
            vers,
            trace: trace(c, 4.0),
            milieu,
            double,
            profil: Default::default(),
            ombre: false,
        }
    }

    #[test]
    fn le_fut_effile_s_elargit_et_la_pointe_ouverte_laisse_voir_le_fond() {
        let image = unie(100, 60, BLANC);
        let dessiner = |profil| {
            let mut fleche = fleche_de(
                Point::new(10.0, 30.0),
                Point::new(90.0, 30.0),
                None,
                false,
                ROUGE,
            );
            if let Annotation::Fleche { profil: p, .. } = &mut fleche {
                *p = profil;
            }
            rendu(&image, vec![fleche])
        };
        let classique = dessiner(ProfilDeFleche::Classique);
        let effilee = dessiner(ProfilDeFleche::Effile);
        assert_eq!(effilee.pixel(14, 28), BLANC);
        assert_eq!(classique.pixel(14, 28), pixel_de(ROUGE));
        assert_eq!(effilee.pixel(70, 27), pixel_de(ROUGE));
        assert_eq!(classique.pixel(70, 27), BLANC);
        let ouverte = dessiner(ProfilDeFleche::Ouvert);
        assert_eq!(ouverte.pixel(75, 26), BLANC);
        assert_eq!(classique.pixel(75, 26), pixel_de(ROUGE));
        assert_eq!(ouverte.pixel(81, 26), pixel_de(ROUGE));
        assert_eq!(ouverte.pixel(78, 30), pixel_de(ROUGE));
    }

    #[test]
    fn la_pointe_elegante_se_creuse_et_le_chevron_reste_ouvert() {
        let image = unie(100, 60, BLANC);
        let dessiner = |profil| {
            let mut fleche = fleche_de(
                Point::new(10.0, 30.0),
                Point::new(90.0, 30.0),
                None,
                false,
                ROUGE,
            );
            if let Annotation::Fleche { profil: p, .. } = &mut fleche {
                *p = profil;
            }
            rendu(&image, vec![fleche])
        };
        let classique = dessiner(ProfilDeFleche::Classique);
        // L'élégante : sa base se creuse jusqu'à l'encoche, ses ailes restent pleines, et son
        // fût s'amincit jusqu'à presque rien.
        let elegante = dessiner(ProfilDeFleche::Elegant);
        assert_eq!(elegante.pixel(75, 33), BLANC);
        assert_eq!(classique.pixel(75, 33), pixel_de(ROUGE));
        assert_eq!(elegante.pixel(77, 34), pixel_de(ROUGE));
        assert_eq!(elegante.pixel(14, 28), BLANC);
        assert_eq!(elegante.pixel(70, 30), pixel_de(ROUGE));
        // Le chevron : le fond paraît entre ses branches, pleines, et rien ne dépasse son
        // sommet ; son fût garde l'épaisseur du trait.
        let chevron = dessiner(ProfilDeFleche::Chevron);
        assert_eq!(chevron.pixel(79, 33), BLANC);
        assert_eq!(classique.pixel(79, 33), pixel_de(ROUGE));
        assert_eq!(chevron.pixel(82, 34), pixel_de(ROUGE));
        assert_eq!(chevron.pixel(87, 30), pixel_de(ROUGE));
        assert_eq!(chevron.pixel(90, 30), BLANC);
        assert_eq!(chevron.pixel(60, 30), pixel_de(ROUGE));
        assert_eq!(chevron.pixel(60, 33), BLANC);
    }

    /// Une version figée fige le dessin de ce qu'elle a introduit (ADR 0046, ADR 0055) : les
    /// profils de la version 8, droits, courbes et à double pointe, opaques et translucides,
    /// gardent leurs octets quand d'autres profils s'ajoutent.
    #[test]
    fn les_profils_de_la_version_8_gardent_leurs_octets() {
        let image = unie(330, 200, BLANC);
        let translucide = Couleur {
            a: 160,
            ..Couleur::opaque(0, 90, 255)
        };
        let mut annotations = Vec::new();
        for (ligne, profil) in [
            ProfilDeFleche::Classique,
            ProfilDeFleche::Effile,
            ProfilDeFleche::Ouvert,
        ]
        .into_iter()
        .enumerate()
        {
            let y = 40.0 + 60.0 * ligne as f32;
            for (colonne, (milieu, double)) in [(false, false), (true, false), (true, true)]
                .into_iter()
                .enumerate()
            {
                let x = 10.0 + 108.0 * colonne as f32;
                let couleur = if colonne == 1 { translucide } else { ROUGE };
                annotations.push(Annotation::Fleche {
                    de: Point::new(x + 96.0, y),
                    vers: Point::new(x, y),
                    trace: trace(couleur, 5.0),
                    milieu: milieu.then(|| Point::new(x + 48.0, y - 25.0)),
                    double,
                    profil,
                    ombre: false,
                });
            }
        }
        let sortie = rendu(&image, annotations);
        assert_eq!(
            empreinte_sha256(sortie.octets()),
            "abbff655dac2d76e5facfe60d1d9ee08a9532f398cfc67916474e20bba57c61b",
            "le dessin d'un profil de flèche de la version 8 a changé"
        );
    }

    #[test]
    fn une_fleche_courbe_passe_par_son_milieu_et_pas_par_sa_corde() {
        let image = unie(100, 60, BLANC);
        let sortie = rendu(
            &image,
            vec![fleche_de(
                Point::new(10.0, 45.0),
                Point::new(90.0, 45.0),
                Some(Point::new(50.0, 15.0)),
                false,
                ROUGE,
            )],
        );
        assert_eq!(sortie.pixel(50, 15), pixel_de(ROUGE));
        assert_eq!(sortie.pixel(50, 45), BLANC);
        // Sa pointe arrive par le haut, le long de la tangente : la corde, à gauche du
        // sommet, reste blanche.
        assert_eq!(sortie.pixel(80, 45), BLANC);
        assert_eq!(sortie.pixel(91, 46), BLANC);
    }

    #[test]
    fn une_double_pointe_se_dessine_aux_deux_bouts() {
        let image = unie(100, 60, BLANC);
        let fleche = |double| {
            rendu(
                &image,
                vec![fleche_de(
                    Point::new(10.0, 30.0),
                    Point::new(90.0, 30.0),
                    None,
                    double,
                    ROUGE,
                )],
            )
        };
        // À 12 pixels du départ, une pointe de 16 a 6 pixels de demi-largeur ; le fût, 2.
        assert_eq!(fleche(true).pixel(22, 25), pixel_de(ROUGE));
        assert_eq!(fleche(false).pixel(22, 25), BLANC);
        // Rien derrière le départ.
        assert_eq!(fleche(true).pixel(8, 30), BLANC);
        // La pointe de `vers` reste celle d'une flèche simple.
        assert_eq!(fleche(true).pixel(78, 25), fleche(false).pixel(78, 25));
    }

    /// Le fût d'une courbe passe sous sa pointe : posés l'un sur l'autre, un rouge à moitié
    /// transparent y foncerait. Ils se posent d'un seul tenant.
    #[test]
    fn une_fleche_courbe_translucide_ne_fonce_pas_sous_sa_pointe() {
        let image = unie(200, 80, BLANC);
        let translucide = Couleur { a: 128, ..ROUGE };
        let sortie = rendu(
            &image,
            vec![fleche_de(
                Point::new(10.0, 50.0),
                Point::new(190.0, 50.0),
                Some(Point::new(100.0, 40.0)),
                true,
                translucide,
            )],
        );
        let fut = sortie.pixel(100, 40);
        assert_ne!(fut, BLANC);
        // À 12 pixels du sommet, sur la courbe : sous la pointe et sous le fût.
        assert_eq!(sortie.pixel(178, 47), fut);
        assert_eq!(sortie.pixel(21, 47), fut);
    }

    #[test]
    fn un_texte_sur_fond_pose_un_fond_arrondi_sous_ses_lettres() {
        let image = unie(120, 60, BLANC);
        let bleu = Couleur::opaque(0, 0, 255);
        let texte = |fond| {
            rendu(
                &image,
                vec![Annotation::Texte {
                    position: Point::new(20.0, 20.0),
                    texte: "Ok".into(),
                    taille: 20.0,
                    couleur: Couleur::opaque(255, 255, 255),
                    graisse: Graisse::Grasse,
                    contour: None,
                    fond,
                    pointe: None,
                    alignement: crate::Alignement::Gauche,
                    forme: None,
                    queue: None,
                    bord: None,
                    ombre: false,
                    rotation: 0.0,
                }],
            )
        };
        let encadre = texte(Some(bleu));
        // La marge : 0,35 cadratin à gauche, 0,15 en haut — le fond commence en (13, 17).
        assert_eq!(encadre.pixel(14, 30), pixel_de(bleu));
        assert_eq!(encadre.pixel(12, 30), BLANC);
        assert_eq!(encadre.pixel(30, 17), pixel_de(bleu));
        assert_eq!(encadre.pixel(30, 15), BLANC);
        // Le coin, arrondi de 5 pixels, ne se peint pas.
        assert_eq!(encadre.pixel(13, 17), BLANC);
        // Les lettres sont dessus, de leur couleur : du blanc sur le bleu.
        let lettres = (17..45)
            .flat_map(|y| (20..60).map(move |x| (x, y)))
            .filter(|&(x, y)| encadre.pixel(x, y) == BLANC)
            .count();
        assert!(lettres > 20, "{lettres}");
        // Sans fond, rien autour des lettres.
        assert_eq!(texte(None).pixel(14, 30), BLANC);
    }

    #[test]
    fn un_rectangle_a_son_contour_a_cheval_sur_sa_zone_et_son_fond_dedans() {
        let image = unie(60, 40, BLANC);
        let zone = Rect {
            x: 10.0,
            y: 10.0,
            largeur: 40.0,
            hauteur: 20.0,
        };
        let vert = Couleur::opaque(0, 128, 0);
        let contour = rendu(
            &image,
            vec![Annotation::Rectangle {
                zone,
                trace: Some(trace(ROUGE, 4.0)),
                fond: None,
                rotation: 0.0,
                ombre: false,
            }],
        );
        assert_eq!(contour.pixel(7, 20), BLANC);
        assert_eq!(contour.pixel(8, 20), pixel_de(ROUGE));
        assert_eq!(contour.pixel(11, 20), pixel_de(ROUGE));
        assert_eq!(contour.pixel(12, 20), BLANC);
        assert_eq!(contour.pixel(30, 20), BLANC);
        assert_eq!(contour.pixel(30, 29), pixel_de(ROUGE));
        assert_eq!(contour.pixel(8, 8), pixel_de(ROUGE));

        let plein = rendu(
            &image,
            vec![Annotation::Rectangle {
                zone,
                trace: Some(trace(ROUGE, 4.0)),
                fond: Some(vert),
                rotation: 0.0,
                ombre: false,
            }],
        );
        assert_eq!(plein.pixel(30, 20), pixel_de(vert));
        assert_eq!(plein.pixel(11, 20), pixel_de(ROUGE));
        assert_eq!(plein.pixel(7, 20), BLANC);
    }

    #[test]
    fn une_ellipse_est_inscrite_dans_sa_zone() {
        let image = unie(60, 40, BLANC);
        let zone = Rect {
            x: 10.0,
            y: 10.0,
            largeur: 40.0,
            hauteur: 20.0,
        };
        let contour = rendu(
            &image,
            vec![Annotation::Ellipse {
                zone,
                trace: Some(trace(ROUGE, 2.0)),
                fond: None,
                rotation: 0.0,
                ombre: false,
            }],
        );
        assert!(
            proche(contour.pixel(30, 10), pixel_de(ROUGE), 12),
            "{:?}",
            contour.pixel(30, 10)
        );
        assert!(
            proche(contour.pixel(10, 20), pixel_de(ROUGE), 12),
            "{:?}",
            contour.pixel(10, 20)
        );
        assert_eq!(contour.pixel(30, 20), BLANC);
        // Les coins de la zone sont hors de l'ellipse : c'est ce qui la distingue d'un rectangle.
        assert_eq!(contour.pixel(11, 11), BLANC);
        assert_eq!(contour.pixel(48, 28), BLANC);

        let pleine = rendu(
            &image,
            vec![Annotation::Ellipse {
                zone,
                trace: None,
                fond: Some(ROUGE),
                rotation: 0.0,
                ombre: false,
            }],
        );
        assert_eq!(pleine.pixel(30, 20), pixel_de(ROUGE));
        assert_eq!(pleine.pixel(11, 11), BLANC);
    }

    #[test]
    fn un_crayon_passe_par_tous_ses_points() {
        let image = unie(60, 40, BLANC);
        let sortie = rendu(
            &image,
            vec![Annotation::Crayon {
                points: vec![
                    Point::new(10.0, 10.0),
                    Point::new(30.0, 10.0),
                    Point::new(30.0, 30.0),
                ],
                trace: trace(ROUGE, 4.0),
                ombre: false,
            }],
        );
        assert_eq!(sortie.pixel(20, 9), pixel_de(ROUGE));
        assert_eq!(sortie.pixel(20, 10), pixel_de(ROUGE));
        assert_eq!(sortie.pixel(29, 20), pixel_de(ROUGE));
        assert_eq!(sortie.pixel(30, 20), pixel_de(ROUGE));
        assert_eq!(sortie.pixel(20, 20), BLANC);
        assert_eq!(sortie.pixel(40, 10), BLANC);
    }

    #[test]
    fn un_surligneur_teinte_le_clair_et_laisse_le_sombre() {
        // Une page blanche, une lettre noire.
        let mut octets = BLANC.repeat(60 * 40);
        for x in 28..32usize {
            let i = (20 * 60 + x) * 4;
            octets[i..i + 4].copy_from_slice(&[0, 0, 0, 255]);
        }
        let image = ImageRvba::new(60, 40, octets).unwrap();
        let sortie = rendu(
            &image,
            vec![Annotation::Surligneur {
                points: vec![Point::new(10.0, 20.0), Point::new(50.0, 20.0)],
                trace: trace(Couleur::opaque(255, 255, 0), 10.0),
            }],
        );
        assert_eq!(sortie.pixel(20, 20), [255, 255, 0, 255]);
        assert_eq!(sortie.pixel(30, 20), [0, 0, 0, 255]);
        assert_eq!(sortie.pixel(20, 14), BLANC);
        // Un surligneur est plat à ses bouts : il ne déborde pas de ses extrémités.
        assert_eq!(sortie.pixel(9, 20), BLANC);
    }

    #[test]
    fn une_couleur_translucide_se_mele_a_ce_qu_elle_couvre() {
        let image = unie(30, 20, BLANC);
        let sortie = rendu(
            &image,
            vec![Annotation::Rectangle {
                zone: Rect {
                    x: 5.0,
                    y: 5.0,
                    largeur: 10.0,
                    hauteur: 10.0,
                },
                trace: None,
                fond: Some(Couleur {
                    r: 255,
                    v: 0,
                    b: 0,
                    a: 128,
                }),
                rotation: 0.0,
                ombre: false,
            }],
        );
        assert!(
            proche(sortie.pixel(10, 10), [255, 127, 127, 255], 2),
            "{:?}",
            sortie.pixel(10, 10)
        );
    }

    // --- Le texte ------------------------------------------------------------------------

    fn texte(contenu: &str, x: f32, y: f32, taille: f32, graisse: Graisse) -> Annotation {
        Annotation::Texte {
            position: Point::new(x, y),
            texte: contenu.into(),
            taille,
            couleur: ROUGE,
            graisse,
            contour: None,
            fond: None,
            pointe: None,
            alignement: crate::Alignement::Gauche,
            forme: None,
            queue: None,
            bord: None,
            ombre: false,
            rotation: 0.0,
        }
    }

    fn compter(image: &ImageRvba, pixel: [u8; 4]) -> usize {
        image
            .octets()
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| **p == pixel)
            .count()
    }

    #[test]
    fn un_texte_s_ecrit_dans_sa_couleur_et_dans_sa_boite() {
        let image = unie(200, 80, BLANC);
        let sortie = rendu(
            &image,
            vec![texte("Hé, 12 €", 20.0, 10.0, 32.0, Graisse::Normale)],
        );
        let (largeur, hauteur) = texte::mettre_en_page("Hé, 12 €", Graisse::Normale)
            .unwrap()
            .dimensions(32.0);
        assert!(
            compter(&sortie, pixel_de(ROUGE)) > 200,
            "presque rien d'écrit"
        );
        for y in 0..80 {
            for x in 0..200 {
                let dans_la_boite = (19..=21 + largeur as u32).contains(&x)
                    && (9..=11 + hauteur as u32).contains(&y);
                if !dans_la_boite {
                    assert_eq!(sortie.pixel(x, y), BLANC, "pixel ({x}, {y}) hors du texte");
                }
            }
        }
    }

    #[test]
    fn la_seconde_ligne_s_ecrit_sous_la_premiere() {
        let image = unie(120, 100, BLANC);
        let une = rendu(&image, vec![texte("H", 10.0, 10.0, 30.0, Graisse::Normale)]);
        let deux = rendu(
            &image,
            vec![texte("\nH", 10.0, 10.0, 30.0, Graisse::Normale)],
        );
        let premiere_ligne_rouge =
            |i: &ImageRvba| (0..100).find(|&y| (0..120).any(|x| i.pixel(x, y) == pixel_de(ROUGE)));
        let (a, b) = (
            premiere_ligne_rouge(&une).unwrap(),
            premiere_ligne_rouge(&deux).unwrap(),
        );
        // Une hauteur de ligne d'Inter à 30 pixels : 30 × 2478 / 2048 = 36,3.
        assert!((36..=37).contains(&(b - a)), "{a} puis {b}");
    }

    #[test]
    fn la_graisse_grasse_ecrit_plus_epais() {
        let image = unie(200, 60, BLANC);
        let normale = rendu(
            &image,
            vec![texte("Mmm", 10.0, 5.0, 40.0, Graisse::Normale)],
        );
        let grasse = rendu(&image, vec![texte("Mmm", 10.0, 5.0, 40.0, Graisse::Grasse)]);
        let (n, g) = (
            compter(&normale, pixel_de(ROUGE)),
            compter(&grasse, pixel_de(ROUGE)),
        );
        assert!(g > n * 3 / 2, "{g} pixels gras, {n} normaux");
    }

    #[test]
    fn le_contour_entoure_les_lettres_sous_leur_couleur() {
        let gris = [128, 128, 128, 255];
        let image = unie(120, 60, gris);
        let nu = texte("I", 40.0, 5.0, 40.0, Graisse::Grasse);
        let mut avec = nu.clone();
        if let Annotation::Texte { contour, .. } = &mut avec {
            *contour = Some(trace(Couleur::opaque(255, 255, 255), 3.0));
        }
        let sans = rendu(&image, vec![nu]);
        let entoure = rendu(&image, vec![avec]);
        // Le liseré ne mange pas la lettre : ce qui était rouge l'est encore.
        assert_eq!(
            compter(&entoure, pixel_de(ROUGE)),
            compter(&sans, pixel_de(ROUGE))
        );
        // Et il l'entoure : de chaque côté du fût du « I », sur la ligne du milieu.
        let y = 5 + 20;
        let rouge: Vec<u32> = (0..120)
            .filter(|&x| sans.pixel(x, y) == pixel_de(ROUGE))
            .collect();
        let (gauche, droite) = (rouge[0], *rouge.last().unwrap());
        assert_eq!(entoure.pixel(gauche - 2, y), BLANC, "à gauche du fût");
        assert_eq!(entoure.pixel(droite + 2, y), BLANC, "à droite du fût");
        assert_eq!(entoure.pixel(gauche - 6, y), gris, "trop loin à gauche");
    }

    /// Un texte de référence, rendu au pixel près. Cette empreinte change si la police, le
    /// façonnage ou le moteur de dessin change — et c'est alors un changement du format du
    /// document, puisque les documents existants ne se rendraient plus de la même façon
    /// (ADR 0006). Elle change aussi si le même code ne dessine pas les mêmes pixels sur une
    /// autre machine : passé sous macOS ou sous Windows, ce test dit si « le même outil
    /// partout » tient pour le texte.
    #[test]
    fn le_rendu_d_un_texte_de_reference_est_fige() {
        let image = unie(560, 90, BLANC);
        let sortie = rendu(
            &image,
            vec![
                texte(
                    "Étape 3 : AVATAR « Toyota »\n— 12\u{a0}€ → ✓ œ ï",
                    10.0,
                    8.0,
                    30.0,
                    Graisse::Grasse,
                ),
                Annotation::Texte {
                    position: Point::new(330.0, 50.0),
                    texte: "liseré".into(),
                    taille: 24.0,
                    couleur: Couleur::opaque(0, 0, 0),
                    graisse: Graisse::Normale,
                    contour: Some(trace(Couleur::opaque(255, 200, 0), 2.5)),
                    fond: None,
                    pointe: None,
                    alignement: crate::Alignement::Gauche,
                    forme: None,
                    queue: None,
                    bord: None,
                    ombre: false,
                    rotation: 0.0,
                },
            ],
        );
        assert_eq!(
            empreinte_sha256(sortie.octets()),
            "83e270da45c79f7ae075fca5ddcdb83dca863c78d74e4742687d4336e863e868",
            "le rendu du texte a changé : police, façonnage ou moteur de dessin (ADR 0006)"
        );
    }

    // --- L'étape numérotée --------------------------------------------------------------

    fn etape(
        numero: u32,
        x: f32,
        y: f32,
        taille: f32,
        forme: FormeEtape,
        c: Couleur,
    ) -> Annotation {
        Annotation::Etape {
            numero,
            centre: Point::new(x, y),
            taille,
            forme,
            couleur: c,
            ombre: false,
        }
    }

    #[test]
    fn une_etape_est_une_pastille_pleine_et_son_numero_dans_l_encre_lisible() {
        let gris = [128, 128, 128, 255];
        let image = unie(100, 60, gris);
        for forme in FormeEtape::TOUTES {
            let sortie = rendu(&image, vec![etape(7, 50.0, 30.0, 40.0, forme, ROUGE)]);
            // Le fond, de bord à bord sur la ligne du centre, et rien au-delà.
            assert_eq!(sortie.pixel(32, 30), pixel_de(ROUGE), "{forme:?}");
            assert_eq!(sortie.pixel(67, 30), pixel_de(ROUGE), "{forme:?}");
            assert_eq!(sortie.pixel(28, 30), gris, "{forme:?}");
            assert_eq!(sortie.pixel(71, 30), gris, "{forme:?}");
            // Le numéro, en blanc sur le rouge, au milieu.
            let blancs = compter(&sortie, BLANC);
            assert!(blancs > 30, "{forme:?} : {blancs} pixels blancs");
            // Le coin de la boîte : hors du disque ; dans le carré, dont les coins sont
            // arrondis de moins.
            let coin = sortie.pixel(34, 14);
            match forme {
                FormeEtape::Cercle => assert_eq!(coin, gris),
                FormeEtape::Carre => assert_eq!(coin, pixel_de(ROUGE)),
            }
        }
        // Sur le jaune, le numéro est presque noir.
        let jaune = Couleur::opaque(0xff, 0xd6, 0x0a);
        let sortie = rendu(
            &image,
            vec![etape(7, 50.0, 30.0, 40.0, FormeEtape::Cercle, jaune)],
        );
        assert!(compter(&sortie, [0x11, 0x11, 0x11, 255]) > 30);
        assert_eq!(compter(&sortie, BLANC), 0);
    }

    /// Des étapes de référence, rendues au pixel près : la pastille, la place et la taille du
    /// numéro, la règle de son encre font partie du format. Cette empreinte change si l'une
    /// d'elles change — c'est alors un changement du format (ADR 0017) —, ou si une autre
    /// machine ne dessine pas les mêmes pixels.
    #[test]
    fn le_rendu_d_etapes_de_reference_est_fige() {
        let image = unie(300, 70, [40, 44, 52, 255]);
        let sortie = rendu(
            &image,
            vec![
                etape(1, 25.0, 35.0, 30.0, FormeEtape::Cercle, ROUGE),
                etape(
                    12,
                    70.0,
                    35.0,
                    30.0,
                    FormeEtape::Cercle,
                    Couleur::opaque(0, 0x90, 0xff),
                ),
                etape(
                    3,
                    125.0,
                    35.0,
                    44.0,
                    FormeEtape::Carre,
                    Couleur::opaque(0xff, 0xd6, 0x0a),
                ),
                etape(
                    1234,
                    210.0,
                    35.0,
                    26.0,
                    FormeEtape::Carre,
                    Couleur {
                        r: 0x30,
                        v: 0xa4,
                        b: 0x6c,
                        a: 0xb0,
                    },
                ),
            ],
        );
        assert_eq!(
            empreinte_sha256(sortie.octets()),
            "59bd7bb968ddd3c7a9ca5d9095eb36c37590d885d1fc9c09374eb5192aa42289",
            "le rendu des étapes a changé : pastille, numéro ou encre (ADR 0017)"
        );
    }

    /// Une notice de référence, rendue au pixel près : le voile d'un projecteur et ses deux
    /// zones, une loupe et son ombre, une bulle et sa queue, le fond dégradé et sa trame. Le
    /// dessin de chacun fait partie du format : cette empreinte change si l'un d'eux change —
    /// c'est alors un changement de la version 4 (ADR 0037) —, ou si une autre machine ne
    /// dessine pas les mêmes pixels.
    #[test]
    fn le_rendu_d_une_notice_de_reference_est_fige() {
        let image = bruit(160, 100, 44);
        let mut document = document(
            &image,
            vec![
                Annotation::Projecteur {
                    zone: Rect {
                        x: 10.0,
                        y: 12.0,
                        largeur: 50.0,
                        hauteur: 30.0,
                    },
                    forme: crate::Silhouette::Rectangle,
                    voile: Couleur {
                        r: 0x10,
                        v: 0x12,
                        b: 0x18,
                        a: 0x99,
                    },
                },
                Annotation::Projecteur {
                    zone: Rect {
                        x: 90.5,
                        y: 50.25,
                        largeur: 40.0,
                        hauteur: 40.0,
                    },
                    forme: crate::Silhouette::Ellipse,
                    voile: Couleur {
                        r: 0x10,
                        v: 0x12,
                        b: 0x18,
                        a: 0x99,
                    },
                },
                Annotation::Loupe {
                    zone: crate::RectPx {
                        x: 20,
                        y: 20,
                        largeur: 12,
                        hauteur: 8,
                    },
                    centre: Point::new(110.0, 25.0),
                    grossissement: 3,
                    forme: crate::Silhouette::Rectangle,
                    trace: trace(Couleur::opaque(255, 255, 255), 2.0),
                    lien: None,
                },
                Annotation::Texte {
                    position: Point::new(30.0, 60.0),
                    texte: "Ici".into(),
                    taille: 14.0,
                    couleur: Couleur::opaque(255, 255, 255),
                    graisse: crate::Graisse::Grasse,
                    contour: None,
                    fond: Some(Couleur {
                        r: 0x00,
                        v: 0x90,
                        b: 0xff,
                        a: 0xe0,
                    }),
                    pointe: Some(Point::new(100.0, 70.0)),
                    alignement: crate::Alignement::Gauche,
                    forme: None,
                    queue: None,
                    bord: None,
                    ombre: false,
                    rotation: 0.0,
                },
            ],
        );
        document.cadre = Some(Cadre {
            marge: 12,
            bord: crate::Bord::Arrondi { rayon: 6 },
            degrade: Some(crate::Degrade {
                couleurs: vec![
                    Couleur::opaque(0x63, 0x66, 0xf1),
                    Couleur::opaque(0xa8, 0x55, 0xf7),
                    Couleur::opaque(0xec, 0x48, 0x99),
                ],
                sens: crate::Sens::HautDroite,
            }),
            ..Cadre::default()
        });
        let sortie = rendre(&document, &image).unwrap();
        assert_eq!(
            empreinte_sha256(sortie.octets()),
            "7c73ae9fe60b12a8e524930a102f6420962b0848d956e674a567deda9b2a5792",
            "le rendu de la notice a changé : voile, loupe, bulle ou dégradé (ADR 0037)"
        );
    }

    // --- L'ombre des annotations (ADR 0046) ------------------------------------------------

    const VERT: Couleur = Couleur::opaque(0, 128, 0);
    const BLEU: Couleur = Couleur::opaque(0, 0x90, 0xff);

    /// Un rectangle de 40 × 20 en (20, 15), cerné d'un trait de 4 : une ombre de 6 pixels
    /// d'estompe et de 2 de chute.
    fn rectangle(ombre: bool) -> Annotation {
        Annotation::Rectangle {
            zone: Rect {
                x: 20.0,
                y: 15.0,
                largeur: 40.0,
                hauteur: 20.0,
            },
            trace: Some(trace(ROUGE, 4.0)),
            fond: Some(VERT),
            rotation: 0.0,
            ombre,
        }
    }

    fn bande(y: f32, couleur: Couleur) -> Annotation {
        Annotation::Rectangle {
            zone: Rect {
                x: 0.0,
                y,
                largeur: 80.0,
                hauteur: 12.0,
            },
            trace: None,
            fond: Some(couleur),
            rotation: 0.0,
            ombre: false,
        }
    }

    /// L'ombre tombe sous l'annotation, vers le bas, et s'estompe : elle fonce ce qui borde
    /// son bas plus que son haut, ne touche rien au loin, et rien de ce que l'annotation
    /// couvre.
    #[test]
    fn l_ombre_tombe_sous_l_annotation_vers_le_bas() {
        let image = unie(80, 60, BLANC);
        let sans = rendu(&image, vec![rectangle(false)]);
        let avec = rendu(&image, vec![rectangle(true)]);
        for y in 14..36 {
            for x in 19..61 {
                assert_eq!(avec.pixel(x, y), sans.pixel(x, y), "({x}, {y})");
            }
        }
        let (dessous, dessus) = (avec.pixel(40, 39), avec.pixel(40, 11));
        assert!(dessous[0] < 220, "sous le bas : {dessous:?}");
        assert!(dessus[0] > dessous[0], "au-dessus : {dessus:?}");
        // Une ombre grise, sur une image qui reste opaque.
        assert!(dessous[0] == dessous[1] && dessous[1] == dessous[2] && dessous[3] == 255);
        assert_eq!(avec.pixel(40, 50), BLANC);
        assert_eq!(avec.pixel(5, 25), BLANC);
    }

    /// L'ombre se pose à la place de l'annotation dans la liste : ce qui est dessiné avant elle
    /// fonce, ce qui vient après la recouvre.
    #[test]
    fn l_ombre_se_pose_a_la_place_de_l_annotation() {
        let image = unie(80, 60, BLANC);
        let avant = rendu(&image, vec![bande(36.0, BLEU), rectangle(true)]);
        let apres = rendu(&image, vec![rectangle(true), bande(36.0, BLEU)]);
        assert_eq!(apres.pixel(40, 39), pixel_de(BLEU));
        let fonce = avant.pixel(40, 39);
        assert!(fonce[1] < 0x90 && fonce[2] < 0xff, "{fonce:?}");
    }

    /// Chaque annotation qui porte une ombre en pose une, et une ombre ne fait que foncer —
    /// sur du blanc, aucun pixel ne s'éclaircit —, au plus à son estompe et sa chute de ce que
    /// l'annotation dessine.
    #[test]
    fn chaque_ombre_fonce_et_reste_pres_de_ce_qui_la_porte() {
        let image = unie(90, 70, BLANC);
        for sans in ombrees() {
            let mut avec = sans.clone();
            assert!(avec.ombrer(true));
            let (flou, chute) = ombre::geometrie(&avec).expect("une ombre");
            let (a, b) = (rendu(&image, vec![avec.clone()]), rendu(&image, vec![sans]));
            assert_ne!(a, b, "{} : pas d'ombre", avec.nom());
            let (r, m) = (avec.boite().unwrap(), (flou + chute + 1) as f32);
            let boite = Rect {
                x: r.x - m,
                y: r.y - m,
                largeur: r.largeur + 2.0 * m,
                hauteur: r.hauteur + 2.0 * m,
            };
            for y in 0..70 {
                for x in 0..90 {
                    let (pa, pb) = (a.pixel(x, y), b.pixel(x, y));
                    assert!(
                        pa.iter().zip(pb).all(|(a, b)| *a <= b),
                        "{} : ({x}, {y}) s'éclaircit, {pa:?} sur {pb:?}",
                        avec.nom()
                    );
                    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                    let dedans = fx >= boite.x
                        && fy >= boite.y
                        && fx <= boite.x + boite.largeur
                        && fy <= boite.y + boite.hauteur;
                    assert!(dedans || pa == pb, "{} : ({x}, {y}) touché", avec.nom());
                }
            }
        }
    }

    /// Les huit annotations qui portent une ombre, sans elle.
    fn ombrees() -> Vec<Annotation> {
        let zone = Rect {
            x: 30.0,
            y: 20.0,
            largeur: 30.0,
            hauteur: 24.0,
        };
        let carre = crate::Vecteur {
            largeur: 10.0,
            hauteur: 10.0,
            formes: vec![crate::FormeDeTampon {
                chemin: "M0 0 L10 0 L10 10 Z".into(),
                fond: Some(Couleur::opaque(0x11, 0x11, 0x11)),
                trace: None,
            }],
        };
        vec![
            Annotation::Ligne {
                de: Point::new(10.0, 30.0),
                vers: Point::new(80.0, 40.0),
                trace: trace(ROUGE, 4.0),
                ombre: false,
            },
            Annotation::Fleche {
                de: Point::new(10.0, 50.0),
                vers: Point::new(80.0, 20.0),
                trace: trace(BLEU, 3.0),
                milieu: Some(Point::new(30.0, 15.0)),
                double: false,
                profil: Default::default(),
                ombre: false,
            },
            Annotation::Rectangle {
                zone,
                trace: Some(trace(ROUGE, 2.0)),
                fond: None,
                rotation: 20.0,
                ombre: false,
            },
            Annotation::Ellipse {
                zone,
                trace: None,
                fond: Some(VERT),
                rotation: 0.0,
                ombre: false,
            },
            Annotation::Crayon {
                points: vec![
                    Point::new(10.0, 10.0),
                    Point::new(40.0, 50.0),
                    Point::new(70.0, 20.0),
                ],
                trace: trace(VERT, 8.0),
                ombre: false,
            },
            texte("Ombre", 15.0, 20.0, 24.0, Graisse::Grasse),
            etape(7, 45.0, 35.0, 30.0, FormeEtape::Cercle, BLEU),
            Annotation::Tampon {
                zone,
                dessin: crate::Dessin::Vecteur(carre),
                opacite: crate::OPACITE_PLEINE,
                rotation: 0.0,
                ombre: false,
            },
        ]
    }

    /// Une annotation qui sort de l'image porte son ombre dans ce qui en reste ; tout entière
    /// dehors, elle ne touche rien.
    #[test]
    fn l_ombre_d_une_annotation_qui_sort_de_l_image() {
        let image = unie(80, 60, BLANC);
        let deborde = |x: f32, y: f32| Annotation::Rectangle {
            zone: Rect {
                x,
                y,
                largeur: 100_000.0,
                hauteur: 30.0,
            },
            trace: Some(trace(ROUGE, 4.0)),
            fond: Some(VERT),
            rotation: 0.0,
            ombre: true,
        };
        let a = rendu(&image, vec![deborde(-50_000.0, 10.0)]);
        assert!(a.pixel(40, 44)[0] < 255, "{:?}", a.pixel(40, 44));
        assert_eq!(rendu(&image, vec![deborde(200.0, 10.0)]), image);
        assert_eq!(rendu(&image, vec![deborde(-50_000.0, -500.0)]), image);
    }

    /// Les ombres des huit annotations qui en portent une, rendues au pixel près : leurs
    /// proportions font partie de la version 7 du format (ADR 0046). Cette empreinte change si
    /// l'une change — c'est un changement du format —, ou si une autre machine ne dessine pas
    /// les mêmes pixels.
    #[test]
    fn le_rendu_d_ombres_de_reference_est_fige() {
        let image = unie(90, 70, [0xee, 0xee, 0xf2, 255]);
        let annotations = ombrees()
            .into_iter()
            .map(|mut a| {
                a.ombrer(true);
                a
            })
            .collect();
        let sortie = rendu(&image, annotations);
        assert_eq!(
            empreinte_sha256(sortie.octets()),
            "fc1c2e2b6953ea1d64f282be7dd5c04f67b5b644619f1ce080017c34a3266c4a",
            "le rendu des ombres a changé : c'est un changement de la version 7 (ADR 0046)"
        );
    }

    /// L'ombre d'une bulle est celle de la version 5, au pixel près : celle de la version 7
    /// ne la remplace pas.
    #[test]
    fn le_rendu_d_une_bulle_ombree_est_celui_de_la_version_5() {
        let image = unie(120, 80, [0xee, 0xee, 0xf2, 255]);
        let bulle = Annotation::Texte {
            position: Point::new(14.0, 12.0),
            texte: "Ici".into(),
            taille: 20.0,
            couleur: Couleur::opaque(255, 255, 255),
            graisse: Graisse::Grasse,
            contour: None,
            fond: Some(BLEU),
            pointe: Some(Point::new(90.0, 66.0)),
            alignement: crate::Alignement::Gauche,
            forme: Some(crate::FormeDeBulle::Nuage),
            queue: None,
            bord: Some(trace(Couleur::opaque(0x11, 0x11, 0x11), 1.5)),
            ombre: true,
            rotation: 6.0,
        };
        let sortie = rendu(&image, vec![bulle]);
        assert_eq!(
            empreinte_sha256(sortie.octets()),
            "7dcb8551157b81eddb3aa3bbd8ccdb285290168198fca2f4404673848ed6d80e",
            "le rendu d'une bulle ombrée a changé : c'est un changement de la version 5"
        );
    }

    // --- L'entrée publique ---------------------------------------------------------------

    #[test]
    fn aplatir_refuse_une_image_qui_n_est_pas_celle_du_document() {
        let png = encoder_png(&bruit(20, 10, 6)).unwrap();
        let (mut doc, _) = Document::nouveau("origine.png", &png).unwrap();
        doc.annotations.push(aplat(2, 2, 5, 5));
        let aplatie = aplatir(&doc, &png).unwrap();
        assert_eq!(aplatie.image.pixel(3, 3), [10, 20, 30, 255]);
        assert_eq!(aplatie.avertissements, vec![]);

        // Même taille, autre contenu : seule l'empreinte la distingue.
        let autre = encoder_png(&bruit(20, 10, 7)).unwrap();
        assert!(matches!(
            aplatir(&doc, &autre),
            Err(Erreur::OrigineDifferente(_))
        ));
        assert_eq!(doc.origine.sha256, empreinte_sha256(&png));
    }
}
