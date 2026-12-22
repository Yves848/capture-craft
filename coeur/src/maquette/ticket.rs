use super::*;
use crate::{
    comparaison::{self, Regles},
    encoder_png,
    mode_operatoire::echapper,
};
use std::sync::Arc;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Conforme,
    Ecart,
    NonVerifie,
}
#[derive(Clone, Debug, Serialize)]
pub struct Constat {
    pub operation: usize,
    pub zone: RectPx,
    pub verdict: Verdict,
    pub motif: &'static str,
}
#[derive(Clone, Debug, Serialize)]
pub struct Controle {
    pub criteres: Vec<Constat>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sortie {
    Rendu,
    Ticket,
    Controle,
}
pub struct Fichier {
    pub nom: &'static str,
    pub octets: Vec<u8>,
}
pub struct Dossier {
    pub fichiers: Vec<Fichier>,
    pub operations: Vec<Action>,
    pub controle: Option<Controle>,
}

fn presenter(
    image: &ImageRvba,
    role: &str,
    repere: Option<(&EtatPrive, RectPx)>,
) -> Resultat<ImageRvba> {
    let l = image.largeur().max(228);
    let h = image.hauteur() + 48;
    if u64::from(l) * u64::from(h) > 65_000_000 {
        return Err(Refus::Rendu);
    }
    let mut fond = [22, 29, 43, 255u8].repeat(l as usize * h as usize);
    for y in 0..image.hauteur() {
        for x in 0..image.largeur() {
            let p = image.pixel(x, y);
            let i = 4 * ((y + 48) * l + x) as usize;
            let alpha = u32::from(p[3]);
            for c in 0..3 {
                fond[i + c] = ((u32::from(p[c]) * alpha + 30 * (255 - alpha) + 127) / 255) as u8
            }
        }
    }
    let base = ImageRvba::new(l, h, fond)
        .map_err(|_| Refus::Rendu)?
        .avec_densite(image.densite());
    let (origine, chargee) = OrigineChargee::en_memoire("ticket.png", Arc::new(base));
    let mut d = Document::de_l_origine(origine);
    d.annotations.push(comparaison::texte(
        14.,
        11.,
        role.into(),
        20.,
        Couleur::opaque(245, 248, 255),
        None,
    ));
    if let Some((e, zone)) = repere {
        for z in e
            .operations
            .iter()
            .filter(|o| o.active)
            .flat_map(Operation::zones)
        {
            d.annotations.push(comparaison::contour(
                -(zone.x as i32),
                48 - zone.y as i32,
                z,
                Couleur::opaque(245, 126, 37),
                2.,
            ));
        }
    }
    chargee.aplatir(&d).map_err(|_| Refus::Rendu)
}
impl Action {
    fn intitule(self) -> &'static str {
        match self {
            Action::Deplacer => "Déplacement",
            Action::Dupliquer => "Duplication",
            Action::Effacer => "Suppression",
            Action::Libelle => "Modification du libellé",
            Action::Aspect => "Modification de l’apparence",
        }
    }
}
impl EtatPrive {
    pub fn resume(&self) -> String {
        let mut lignes = vec![];
        for op in self.operations.iter().filter(|o| o.active) {
            let z = op.source;
            let mut s = format!(
                "{} · ({}, {}) · {} × {} px",
                op.action.intitule(),
                z.x,
                z.y,
                z.largeur,
                z.hauteur
            );
            if op.destination != z && op.action != Action::Effacer {
                let b = op.destination;
                s.push_str(&format!(
                    " → ({}, {}) · {} × {} px",
                    b.x, b.y, b.largeur, b.hauteur
                ));
            }
            lignes.push(s);
        }
        lignes.join("\n")
    }
    pub fn markdown(&self) -> Resultat<String> {
        if sensible(&self.titre) || sensible(&self.description) {
            return Err(Refus::Confidentiel);
        }
        let titre = if self.titre.trim().is_empty() {
            "Proposition d’interface".into()
        } else {
            echapper(
                &self.titre.split_whitespace().collect::<Vec<_>>().join(" "),
                true,
            )
        };
        let desc = self
            .description
            .lines()
            .map(|l| echapper(l.trim(), false))
            .collect::<Vec<_>>()
            .join("\n\n");
        let lignes = self
            .resume()
            .lines()
            .map(|l| format!("- {l}"))
            .collect::<Vec<_>>()
            .join("\n");
        Ok(format!(
            "# {titre}\n\n{desc}\n\n## Observé\n\n![Observé](observe.png)\n\n## Proposé\n\n![Proposé](propose.png)\n\n{lignes}\n\nProvenance non vérifiée. Le comportement fonctionnel reste à tester.\n"
        ))
    }
}
impl Controle {
    pub fn commentaire(&self) -> String {
        let mut s = "## Contrôle visuel\n\n".to_owned();
        for (etat, titre) in [
            (Verdict::Conforme, "Conforme"),
            (Verdict::Ecart, "Écart"),
            (Verdict::NonVerifie, "Non vérifié"),
        ] {
            for c in self.criteres.iter().filter(|c| c.verdict == etat) {
                s.push_str(&format!(
                    "- {titre} · {} ({}, {}) · {}\n",
                    c.operation,
                    c.zone.x,
                    c.zone.y,
                    c.motif.replace('_', " ")
                ));
            }
        }
        s.push_str("\n![Observé](observe.png)\n\n![Proposé](propose.png)\n\n![Nouvelle capture](nouvelle.png)\n\nLe comportement fonctionnel reste à tester.\n");
        s
    }
}
impl Scene {
    pub fn controler(
        &self,
        e: &EtatPrive,
        nouvelle: &Scene,
        regles: &Regles,
    ) -> Resultat<Controle> {
        let mut criteres = vec![];
        let observee = self.rendre(&EtatPrive::default(), true)?;
        let proposee = self.rendre(e, true)?;
        let apres = nouvelle.rendre(&EtatPrive::default(), true)?;
        let bilan = comparaison::comparer(&observee, &apres, regles);
        let a = self.zone();
        let b = nouvelle.zone();
        let ramenee = bilan
            .as_ref()
            .ok()
            .filter(|r| r.transformation.reechelonnee)
            .and_then(|_| comparaison::ramener(&apres, [a.largeur, a.hauteur]).ok());
        let img = ramenee.as_ref().unwrap_or(&apres);
        for (i, op) in e.operations.iter().enumerate().filter(|(_, o)| o.active) {
            for z in op.zones() {
                let mut c = Constat {
                    operation: i + 1,
                    zone: z,
                    verdict: Verdict::NonVerifie,
                    motif: "calage_incertain",
                };
                if let Ok(ref v) = bilan {
                    let t = v.transformation;
                    let x = i64::from(z.x - a.x) + i64::from(t.dx);
                    let y = i64::from(z.y - a.y) + i64::from(t.dy);
                    let local = RectPx {
                        x: z.x - a.x,
                        y: z.y - a.y,
                        ..z
                    };
                    if x < 0
                        || y < 0
                        || x + i64::from(z.largeur) > i64::from(img.largeur())
                        || y + i64::from(z.hauteur) > i64::from(img.hauteur())
                    {
                        c.motif = "hors_champ";
                    } else if regles
                        .zones
                        .iter()
                        .any(|r| r.regle == comparaison::Regle::Ignoree && touche(r.cadre, local))
                    {
                        c.motif = "zone_ignoree";
                    } else {
                        let k = b.largeur as f64 / a.largeur as f64;
                        let gauche = (x as f64 * k).floor() as u32;
                        let haut = (y as f64 * k).floor() as u32;
                        let dest = RectPx {
                            x: b.x + gauche,
                            y: b.y + haut,
                            largeur: ((x as f64 + z.largeur as f64) * k).ceil() as u32 - gauche,
                            hauteur: ((y as f64 + z.hauteur as f64) * k).ceil() as u32 - haut,
                        };
                        if !nouvelle.libre(dest) {
                            c.motif = "zone_protegee"
                        } else {
                            let mut change = false;
                            let mut diff = 0u64;
                            for dy in 0..z.hauteur {
                                for dx in 0..z.largeur {
                                    let (u, w) = (local.x + dx, local.y + dy);
                                    let p = proposee.pixel(u, w);
                                    change |= p != observee.pixel(u, w);
                                    diff += u64::from(p != img.pixel(x as u32 + dx, y as u32 + dy));
                                }
                            }
                            let strict = regles.zones.iter().any(|r| {
                                r.regle == comparaison::Regle::Stricte && touche(r.cadre, local)
                            });
                            if !change {
                                c.motif = "aucun_changement_visible"
                            } else if diff == 0
                                || (!strict
                                    && diff as f64 * 100.
                                        <= regles.seuil_pourcent
                                            * z.largeur as f64
                                            * z.hauteur as f64)
                            {
                                c.verdict = Verdict::Conforme;
                                c.motif = "rendu_attendu"
                            } else {
                                c.verdict = Verdict::Ecart;
                                c.motif = "pixels_differents"
                            }
                        }
                    }
                }
                criteres.push(c)
            }
        }
        Ok(Controle { criteres })
    }
}
impl Projet {
    pub fn produire(
        &self,
        id: u64,
        scene: &Scene,
        mode: Sortie,
        nouvelle: Option<&Scene>,
        regles: &Regles,
    ) -> Resultat<Dossier> {
        self.verifier(scene.document())?;
        let v = self
            .variantes
            .iter()
            .find(|v| v.id == id)
            .ok_or(Refus::Fichier)?;
        let e = v.etat();
        let proposee = scene.rendre(e, false)?;
        if Some(self.signature(v, &proposee)?) != e.accord {
            return Err(Refus::Revision);
        }
        let mut fichiers = vec![];
        let mut controle = None;
        let png = |nom, image: &ImageRvba| -> Resultat<Fichier> {
            Ok(Fichier {
                nom,
                octets: encoder_png(image).map_err(|_| Refus::Rendu)?,
            })
        };
        if mode == Sortie::Rendu {
            fichiers.push(png("variante.png", &proposee)?);
        } else {
            let reperes =
                (e.reperes && scene.document().cadre.is_none()).then_some((e, scene.zone()));
            fichiers.push(png(
                "observe.png",
                &presenter(&scene.observee()?, "OBSERVÉ", None)?,
            )?);
            fichiers.push(png(
                "propose.png",
                &presenter(&proposee, "PROPOSÉ", reperes)?,
            )?);
            if mode == Sortie::Controle {
                let n = nouvelle.ok_or(Refus::Source)?;
                let resultat = scene.controler(e, n, regles)?;
                fichiers.push(png(
                    "nouvelle.png",
                    &presenter(&n.observee()?, "NOUVELLE CAPTURE", None)?,
                )?);
                fichiers.push(Fichier {
                    nom: "commentaire.md",
                    octets: resultat.commentaire().into_bytes(),
                });
                controle = Some(resultat);
            } else {
                fichiers.push(Fichier {
                    nom: "ticket.md",
                    octets: e.markdown()?.into_bytes(),
                });
            }
        }
        Ok(Dossier {
            fichiers,
            operations: e
                .operations
                .iter()
                .filter(|o| o.active)
                .map(|o| o.action)
                .collect(),
            controle,
        })
    }
}
