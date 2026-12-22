use super::*;
use ccraft_coeur::{Alignement, Annotation, Couleur, Graisse, Point, encoder_png, mode_operatoire};

pub(super) struct Projet {
    pub film: Film,
    pub controle: Controle,
    pub options: Options,
    pub plan: Plan,
    pub sequence: Option<[usize; 3]>,
}

pub(super) fn dimensions(image: &ImageRvba, largeur: u32) -> [u32; 2] {
    let [w, h] = taille(image);
    let k = (largeur as f64 / w as f64).min(1920. / h as f64).min(1.);
    [w, h].map(|n| ((n as f64 * k).round() as u32 & !1).max(2))
}

pub(super) const HAUTEUR_BANDEAU: u32 = 36;

fn hauteur(o: &Options, plan: &Plan) -> u32 {
    if (o.exemples && o.grossissement > 100) || plan.ajout > 0 || !o.reperes.is_empty() {
        HAUTEUR_BANDEAU
    } else {
        0
    }
}

// Le cadre de la fenêtre reste entier, même pendant un arrêt sur image.
fn bandeau(image: &ImageRvba, mentions: &[String]) -> Resultat<ImageRvba> {
    let w = image.largeur();
    let fond = ImageRvba::new(
        w,
        HAUTEUR_BANDEAU,
        [22, 26, 42, 255].repeat((w * HAUTEUR_BANDEAU) as usize),
    )
    .map_err(|e| e.to_string())?;
    let mut p = crate::actualisation::Prise::image(&fond)?;
    let lignes = if w < 360 {
        mentions.to_vec()
    } else {
        vec![mentions.join(" · ")]
    };
    let hauteur = HAUTEUR_BANDEAU as f32 / lignes.len() as f32;
    for (n, texte) in lignes.into_iter().enumerate() {
        let taille = (w as f32 * 1.4 / (texte.chars().count() + 3) as f32)
            .clamp(6., (hauteur * 0.7).min(20.));
        p.document.annotations.push(Annotation::Texte {
            position: Point::new(
                0.45 * taille,
                n as f32 * hauteur + (hauteur - taille * 1.25) / 2.,
            ),
            texte,
            taille,
            couleur: Couleur::opaque(255, 255, 255),
            graisse: Graisse::Grasse,
            contour: None,
            fond: None,
            pointe: None,
            alignement: Alignement::Gauche,
            forme: None,
            queue: None,
            bord: None,
            ombre: false,
            rotation: 0.,
        });
    }
    let bas = p
        .origine()?
        .aplatir(&p.document)
        .map_err(|e| e.to_string())?;
    let mut pixels = image.octets().to_vec();
    pixels.extend_from_slice(bas.octets());
    ImageRvba::new(w, image.hauteur() + HAUTEUR_BANDEAU, pixels).map_err(|e| e.to_string())
}

fn marqueurs(
    image: ImageRvba,
    cadre: RectPx,
    options: &Options,
    v: &Vue,
    precedent: Option<Geste>,
) -> Resultat<ImageRvba> {
    let Some(g) = v.geste else { return Ok(image) };
    if !options.halo && !options.curseur && !options.trajet {
        return Ok(image);
    }
    let [w, h] = taille(&image);
    let point = |p: [u32; 2]| {
        [
            ((p[0] as f64 - cadre.x as f64) * w as f64 / cadre.largeur as f64).round() as i32,
            ((p[1] as f64 - cadre.y as f64) * h as f64 / cadre.hauteur as f64).round() as i32,
        ]
    };
    let [x, y] = point(g.point);
    let mut pixels = image.octets().to_vec();
    let mut ecrire = |x: i32, y: i32, c: [u8; 4]| {
        if x >= 0 && y >= 0 && (x as u32) < w && (y as u32) < h {
            let n = (y as usize * w as usize + x as usize) * 4;
            pixels[n..n + 4].copy_from_slice(&c)
        }
    };
    let couleur = if g.manuel {
        [205, 79, 8, 255]
    } else {
        [13, 103, 214, 255]
    };
    if options.trajet
        && let Some(p) = precedent
    {
        let [a, b] = point(p.point);
        let pas = (a - x).abs().max((y - b).abs()).max(1);
        for n in 0..=pas {
            if n % 10 >= 6 {
                continue;
            }
            let i = a + (x - a) * n / pas;
            let j = b + (y - b) * n / pas;
            for k in -1..=1 {
                ecrire(i + k, j, couleur);
                ecrire(i, j + k, couleur)
            }
        }
    }
    if g.clic && options.halo {
        for j in -18..=18 {
            for i in -18..=18 {
                let d = i * i + j * j;
                if (13 * 13..=18 * 18).contains(&d) {
                    ecrire(
                        x + i,
                        y + j,
                        if (14 * 14..=17 * 17).contains(&d) {
                            couleur
                        } else {
                            [255; 4]
                        },
                    )
                }
            }
        }
    }
    if options.curseur {
        for j in 0..26 {
            for i in 0..20 {
                let interieur = |x: i32, y: i32| {
                    x >= 0
                        && y >= 0
                        && ((y < 21 && x * 4 <= y * 5 && x + y < 25)
                            || ((10..25).contains(&y) && (3..=12).contains(&(y - 2 * x))))
                };
                if interieur(i, j) {
                    let bord = [(-1, 0), (1, 0), (0, 1), (0, -1)]
                        .iter()
                        .any(|(dx, dy)| !interieur(i + dx, j + dy));
                    ecrire(
                        x + i,
                        y + j,
                        if bord { [255; 4] } else { [24, 31, 49, 255] },
                    )
                }
            }
        }
    }
    ImageRvba::new(w, h, pixels).map_err(|e| e.to_string())
}

pub(super) fn composer(
    f: &Film,
    c: &Controle,
    o: &Options,
    plan: &Plan,
    index: usize,
) -> Resultat<ImageRvba> {
    let v = &plan.vues[index];
    let i = &f.vues()[v.indice].image;
    let dims = dimensions(i, o.largeur);
    let mut r = cadre(i);
    if v.indice == o.incident
        && o.grossissement > 100
        && let Some(point) = v.geste.map(|g| g.point).or(c.cible)
    {
        r = zoom(taille(i), point, o.grossissement)
    }
    let protegee = proteger(i, &c.masques[v.indice], Some(r)).map_err(erreur)?;
    let image = if taille(&protegee) == dims {
        protegee
    } else {
        ajuster(&protegee, cadre(&protegee), dims).map_err(erreur)?
    };
    let precedent = plan.vues[..index].iter().rev().find_map(|s| s.geste);
    let mut image = marqueurs(image, r, o, v, precedent)?;
    let mut mentions = vec![];
    if o.exemples && r != cadre(i) {
        mentions.push(tr().exemple.titre.into())
    }
    if plan.ajout > 0 && v.indice == o.incident {
        mentions.push(format!(
            "{} +{}",
            tr().demo.instant,
            (tr().instant.seconde)(plan.ajout)
        ));
    }
    if v.geste.is_some_and(|g| g.manuel) {
        mentions.push(tr().demo.repere.into())
    }
    if hauteur(o, plan) > 0 {
        if mentions.is_empty() {
            mentions.push(
                if o.guide {
                    tr().demo.guide
                } else {
                    tr().demo.vrai
                }
                .into(),
            );
        }
        image = bandeau(&image, &mentions)?
    }
    Ok(image)
}

impl Projet {
    pub fn produire(&self, c: &Partage, generation: u64, stop: &AtomicBool) -> Resultat<Livraison> {
        let t = &tr().demo;
        let verifier = || {
            if stop.load(Ordering::Acquire)
                || c.generation() != generation
                || c.profils().confidentiel()
                || !self.controle.pret()
            {
                Err(tr().partage.verification_requise.to_owned())
            } else {
                Ok(())
            }
        };
        verifier()?;
        let o = &self.options;
        let mut images = vec![];
        let [w, h] = dimensions(&self.film.vues()[0].image, o.largeur);
        let h = h + hauteur(o, &self.plan);
        if u64::from(w) * u64::from(h) * 4 * self.plan.vues.len() as u64 > (BUDGET / 2) as u64 {
            return Err(t.taille.into());
        }
        if o.format == Format::Gif && self.plan.vues.iter().any(|v| v.duree < 20) {
            return Err(t.court.into());
        }
        let tampon = c.tampon(SortieDeLImage::Enregistrement);
        if tampon.alerte() {
            return Err(tr().partage.verification_requise.into());
        }
        for index in 0..self.plan.vues.len() {
            verifier()?;
            let rendu = composer(&self.film, &self.controle, o, &self.plan, index)?;
            let vue = tampon.poser(&rendu)?;
            crate::appli::partage::verifier_sortie(c, None, &vue)?;
            images.push(vue);
        }
        let codage = Codage {
            format: o.format,
            couleurs: o.couleurs,
            boucles: o.boucles,
            qp: o.qp,
        };
        let animation = codage
            .encoder(images, &self.plan.vues, stop)
            .ok_or(t.erreur)?;
        verifier()?;
        let documents = self.documents(&animation)?;
        Ok(Livraison {
            animation,
            documents,
        })
    }

    fn documents(&self, a: &Animation) -> Resultat<Vec<(String, Vec<u8>)>> {
        let Some(indices) = self.sequence else {
            return Ok(vec![]);
        };
        let t = &tr().demo;
        let s = &tr().instant;
        let mut legendes = vec![];
        let mut images = vec![];
        for (i, titre) in indices.into_iter().zip([s.avant, s.incident, s.apres]) {
            let Some(n) = self.plan.vues.iter().position(|v| v.indice == i) else {
                return Ok(vec![]);
            };
            let v = &self.plan.vues[n];
            legendes.push(format!(
                "{} · {} {} · {} {}",
                titre,
                t.chronologie,
                (s.seconde)(v.source),
                t.lecture,
                (s.seconde)(a.temps[n])
            ));
            images.push(encoder_png(&a.images[n]).map_err(|e| e.to_string())?);
        }
        let g = mode_operatoire(t.titre, s.etape, &legendes);
        let nom = format!("demo.{}", self.options.format.extension());
        let lien = format!("[{}]({nom})", t.resultat);
        let mut texte = format!(
            "{} · {} · {} +{}",
            lien,
            if self.options.guide { t.guide } else { t.vrai },
            t.supplement,
            (s.seconde)(self.plan.ajout)
        );
        for v in &self.plan.vues {
            if let Some(g) = v.geste
                && g.clic
            {
                texte.push_str(&format!(
                    "\n- {} · {} · {}",
                    (s.seconde)(v.source),
                    t.clic,
                    if g.manuel { t.ajoute } else { t.reel }
                ));
            }
        }
        let ticket = [
            format!("# {}", s.incident),
            legendes[1].clone(),
            texte.clone(),
            t.aide.into(),
            format!("![{}]({})", s.incident, g.images[1]),
        ]
        .join("\n\n");
        let guide = format!("{}\n\n{}\n", g.texte, texte);
        let mut documents: Vec<_> = g.images.into_iter().zip(images).collect();
        documents.push(("ticket.md".into(), ticket.into_bytes()));
        documents.push((
            ccraft_coeur::TEXTE_DU_MODE_OPERATOIRE.into(),
            guide.into_bytes(),
        ));
        Ok(documents)
    }
}
