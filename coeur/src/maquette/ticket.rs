use super::{repere::Reperes, *};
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
    fn intitule(self, en: bool) -> &'static str {
        match (self, en) {
            (Action::Deplacer, false) => "Déplacement",
            (Action::Deplacer, true) => "Moved",
            (Action::Dupliquer, false) => "Duplication",
            (Action::Dupliquer, true) => "Duplicated",
            (Action::Effacer, false) => "Suppression",
            (Action::Effacer, true) => "Removed",
            (Action::Libelle, false) => "Modification du libellé",
            (Action::Libelle, true) => "Label changed",
            (Action::Aspect, false) => "Modification de l’apparence",
            (Action::Aspect, true) => "Appearance changed",
        }
    }
}
/// Le nouveau libellé, sur une ligne et entre guillemets.
fn cite(o: &Operation, max: usize, en: bool) -> Option<String> {
    let texte = o.texte.split_whitespace().collect::<Vec<_>>().join(" ");
    if o.action != Action::Libelle || texte.is_empty() {
        return None;
    }
    let mut court: String = texte.chars().take(max).collect();
    if court.len() < texte.len() {
        court.push('…')
    }
    Some(if en {
        format!("to “{court}”")
    } else {
        format!("en « {court} »")
    })
}
impl EtatPrive {
    /// L'auteur a-t-il écrit une donnée sensible dans le ticket ?
    pub fn textes_sensibles(&self) -> bool {
        [&self.titre, &self.description]
            .into_iter()
            .chain(&self.descriptif)
            .any(|s| sensible(s))
    }
    fn actives(&self) -> impl Iterator<Item = &Operation> {
        self.operations.iter().filter(|o| o.active)
    }
    /// Un titre d'après les retouches actives : le nouveau libellé d'abord, s'il y en a un.
    /// Vide sans retouche.
    pub fn titre_propose(&self, en: bool) -> String {
        let premiere = self.actives().next();
        let Some(o) = self
            .actives()
            .find(|o| o.action == Action::Libelle)
            .or(premiere)
        else {
            return String::new();
        };
        let mut titre = match (o.action, en) {
            (Action::Deplacer, false) => "Déplacer un élément",
            (Action::Deplacer, true) => "Move an element",
            (Action::Dupliquer, false) => "Dupliquer un élément",
            (Action::Dupliquer, true) => "Duplicate an element",
            (Action::Effacer, false) => "Retirer un élément",
            (Action::Effacer, true) => "Remove an element",
            (Action::Libelle, false) => "Changer un libellé",
            (Action::Libelle, true) => "Change a label",
            (Action::Aspect, false) => "Changer l’apparence d’un élément",
            (Action::Aspect, true) => "Change the appearance of an element",
        }
        .to_owned();
        if let Some(texte) = cite(o, 80, en) {
            titre.push(' ');
            titre.push_str(&texte);
        }
        match (self.actives().count() - 1, en) {
            (0, _) => {}
            (1, false) => titre.push_str(", et une autre retouche"),
            (1, true) => titre.push_str(", and one more change"),
            (n, false) => titre.push_str(&format!(", et {n} autres retouches")),
            (n, true) => titre.push_str(&format!(", and {n} more changes")),
        }
        titre
    }
    /// Après un changement de retouches, le titre proposé les suit, sauf si l'auteur a écrit
    /// ou effacé le sien.
    pub fn suivre(&mut self, avant: &Self, en: bool) {
        if self.operations != avant.operations
            && self.titre == avant.titre
            && [avant.titre_propose(false), avant.titre_propose(true)].contains(&avant.titre)
        {
            self.titre = self.titre_propose(en)
        }
    }
    pub fn resume(&self, en: bool) -> String {
        let mut lignes = vec![];
        for op in self.actives() {
            let z = op.source;
            let mut s = op.action.intitule(en).to_owned();
            if let Some(texte) = cite(op, usize::MAX, en) {
                s.push(' ');
                s.push_str(&texte);
            }
            s.push_str(&format!(
                " · ({}, {}) · {} × {} px",
                z.x, z.y, z.largeur, z.hauteur
            ));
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
    pub fn markdown(&self, en: bool) -> Resultat<String> {
        if self.textes_sensibles() {
            return Err(Refus::Confidentiel);
        }
        let titre = [self.titre.clone(), self.titre_propose(en)]
            .into_iter()
            .find(|t| !t.trim().is_empty())
            .unwrap_or_else(|| {
                if en {
                    "Interface proposal"
                } else {
                    "Proposition d’interface"
                }
                .into()
            });
        let titre = echapper(
            &titre.split_whitespace().collect::<Vec<_>>().join(" "),
            true,
        );
        let desc = self
            .description
            .lines()
            .map(|l| echapper(l.trim(), false))
            .collect::<Vec<_>>()
            .join("\n\n");
        let lignes = self
            .descriptif
            .clone()
            .unwrap_or_else(|| self.resume(en))
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(|l| format!("- {}", echapper(l, false)))
            .collect::<Vec<_>>()
            .join("\n");
        let [observe, propose, note] = if en {
            [
                "Observed",
                "Proposed",
                "Source not verified. Functional behaviour still needs testing.",
            ]
        } else {
            [
                "Observé",
                "Proposé",
                "Provenance non vérifiée. Le comportement fonctionnel reste à tester.",
            ]
        };
        Ok(format!(
            "# {titre}\n\n{desc}\n\n## {observe}\n\n![{observe}](observe.png)\n\n## {propose}\n\n![{propose}](propose.png)\n\n{lignes}\n\n{note}\n"
        ))
    }
}
impl Constat {
    /// Le motif, en toutes lettres. Le code reste celui du bilan de `ccraft`.
    fn explication(&self, en: bool) -> &'static str {
        match (self.motif, en) {
            ("calage_incertain", false) => "les deux captures ne se superposent pas",
            ("calage_incertain", true) => "the two screenshots do not line up",
            ("hors_champ", false) => "en dehors de la nouvelle capture",
            ("hors_champ", true) => "outside the new screenshot",
            ("zone_ignoree", false) => "exclu du contrôle",
            ("zone_ignoree", true) => "excluded from the check",
            ("zone_protegee", false) => "masqué dans la nouvelle capture",
            ("zone_protegee", true) => "masked in the new screenshot",
            ("contexte_different", false) => "la page a changé autour, l’endroit n’est pas sûr",
            ("contexte_different", true) => "the page changed around it, the place is uncertain",
            ("sans_repere", false) => "rien autour ne situe l’endroit",
            ("sans_repere", true) => "nothing around it identifies the place",
            ("aucun_changement_visible", false) => "la retouche ne change rien ici",
            ("aucun_changement_visible", true) => "the change is not visible here",
            ("rendu_attendu", false) => "rendu attendu",
            ("rendu_attendu", true) => "as proposed",
            ("pixels_differents", false) => "différent de la proposition",
            ("pixels_differents", true) => "different from the proposal",
            (autre, _) => autre,
        }
    }
}
impl Controle {
    pub fn commentaire(&self, en: bool) -> String {
        let mut s = if en {
            "## Visual check\n\n"
        } else {
            "## Contrôle visuel\n\n"
        }
        .to_owned();
        let verdicts = if en {
            ["Matches", "Difference", "Unverified"]
        } else {
            ["Conforme", "Écart", "Non vérifié"]
        };
        for (etat, titre) in [Verdict::Conforme, Verdict::Ecart, Verdict::NonVerifie]
            .into_iter()
            .zip(verdicts)
        {
            for c in self.criteres.iter().filter(|c| c.verdict == etat) {
                s.push_str(&format!(
                    "- {titre} · {} ({}, {}) · {}\n",
                    c.operation,
                    c.zone.x,
                    c.zone.y,
                    c.explication(en)
                ));
            }
        }
        s.push_str(if en {
            "\n![Observed](observe.png)\n\n![Proposed](propose.png)\n\n![New screenshot](nouvelle.png)\n\nFunctional behaviour still needs testing.\n"
        } else {
            "\n![Observé](observe.png)\n\n![Proposé](propose.png)\n\n![Nouvelle capture](nouvelle.png)\n\nLe comportement fonctionnel reste à tester.\n"
        });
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
        // Les repères se lisent sans les annotations de l'observation, que la nouvelle
        // capture ne porte pas.
        let k = f64::from(b.largeur) / f64::from(a.largeur);
        let page = if ramenee.is_some() {
            comparaison::ramener(nouvelle.protegee(), [a.largeur, a.hauteur]).ok()
        } else {
            None
        };
        let page = page.as_ref().unwrap_or(nouvelle.protegee());
        let retouches: Vec<RectPx> = e
            .operations
            .iter()
            .filter(|o| o.active)
            .flat_map(Operation::zones)
            .collect();
        let point = |x: u32, y: u32| RectPx {
            x,
            y,
            largeur: 1,
            hauteur: 1,
        };
        let reperes = Reperes::nouveau(self.protegee(), |x, y| {
            let dans = point(a.x + x, a.y + y);
            self.libre(dans)
                && !retouches.iter().any(|z| touche(*z, dans))
                && !regles
                    .zones
                    .iter()
                    .any(|r| r.regle == comparaison::Regle::Ignoree && touche(r.cadre, point(x, y)))
        });
        let visible = |x: i32, y: i32| {
            x >= 0
                && y >= 0
                && nouvelle.libre(point(
                    b.x + (f64::from(x) * k) as u32,
                    b.y + (f64::from(y) * k) as u32,
                ))
        };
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
                        } else if let Some(doute) = reperes.doute(
                            local,
                            page,
                            [t.dx, t.dy],
                            i32::from(t.reechelonnee),
                            visible,
                        ) {
                            c.motif = doute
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
        en: bool,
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
            let roles = if en {
                ["OBSERVED", "PROPOSED", "NEW SCREENSHOT"]
            } else {
                ["OBSERVÉ", "PROPOSÉ", "NOUVELLE CAPTURE"]
            };
            let reperes =
                (e.reperes && scene.document().cadre.is_none()).then_some((e, scene.zone()));
            fichiers.push(png(
                "observe.png",
                &presenter(&scene.observee()?, roles[0], None)?,
            )?);
            fichiers.push(png(
                "propose.png",
                &presenter(&proposee, roles[1], reperes)?,
            )?);
            if mode == Sortie::Controle {
                let n = nouvelle.ok_or(Refus::Source)?;
                let resultat = scene.controler(e, n, regles)?;
                fichiers.push(png(
                    "nouvelle.png",
                    &presenter(&n.observee()?, roles[2], None)?,
                )?);
                fichiers.push(Fichier {
                    nom: "commentaire.md",
                    octets: resultat.commentaire(en).into_bytes(),
                });
                controle = Some(resultat);
            } else {
                fichiers.push(Fichier {
                    nom: "ticket.md",
                    octets: e.markdown(en)?.into_bytes(),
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
