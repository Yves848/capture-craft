use super::*;

/// Empreintes de lignes uniquement, sans texte, chemins ni vignette.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Modele {
    version: u32,
    origine: String,
    taille: [u32; 2],
    plan: Plan,
    reperes: Vec<Repere>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Repere {
    axe: Axe,
    bord: u32,
    position: u32,
    motif: Vec<u64>,
}

impl Modele {
    pub fn creer(p: &Prise, plan: &Plan) -> Result<Self, Refus> {
        let z = p.source.zone();
        if plan.coupes(z)?.is_empty() {
            return Err(Refus::Vide);
        }
        let mut m = Self {
            version: 1,
            origine: p.source.empreinte.clone(),
            taille: [z.hauteur, z.largeur],
            plan: plan.clone(),
            reperes: vec![],
        };
        for b in plan.bandes.iter().chain(&plan.protections) {
            let axe = b.axe;
            let n = axe.taille(z);
            for bord in [b.debut, b.fin] {
                if bord == 0
                    || bord == n
                    || m.reperes.iter().any(|r| r.axe == axe && r.bord == bord)
                {
                    continue;
                }
                // Chercher une transition près de la coupe, y compris dans
                // un grand blanc. Conserver le décalage entre les deux.
                let debut = bord.saturating_sub(40);
                let fin = (bord + 40).min(n);
                let lignes: Vec<_> = (debut..fin)
                    .map(|j| signature(p.image(plan), axe, j))
                    .collect();
                let centre = lignes
                    .windows(2)
                    .enumerate()
                    .filter(|(_, l)| l[0] != l[1])
                    .map(|(i, _)| debut + i as u32 + 1)
                    .min_by_key(|j| j.abs_diff(bord))
                    .unwrap_or(bord);
                let position = centre.saturating_sub(5).max(debut);
                let motif = lignes
                    [(position - debut) as usize..((position + 11).min(fin) - debut) as usize]
                    .to_vec();
                m.reperes.push(Repere {
                    axe,
                    bord,
                    position,
                    motif,
                });
            }
        }
        Ok(m)
    }
    pub fn appliquer(&self, p: &Prise) -> Result<Plan, Refus> {
        let [h, w] = self.taille;
        if self.version != 1 || h == 0 || w == 0 || self.reperes.len() > 1024 {
            return Err(Refus::Format);
        }
        let origine = RectPx {
            x: 0,
            y: 0,
            largeur: w,
            hauteur: h,
        };
        self.plan.coupes(origine)?;
        let mut plan = self.plan.clone();
        let z = p.source.zone();
        if self.origine == p.source.empreinte && z == origine {
            return Ok(plan);
        }
        for axe in AXES {
            let n = axe.taille(z);
            let ancien = axe.taille(origine);
            let mut map = std::collections::BTreeMap::from([(0, 0), (ancien, n)]);
            let mut lignes = std::collections::BTreeMap::new();
            for r in self.reperes.iter().filter(|r| r.axe == axe) {
                if r.motif.is_empty()
                    || r.motif.len() > 11
                    || !r.motif.windows(2).any(|l| l[0] != l[1])
                {
                    return Err(Refus::Reperes);
                }
                let debut = r.position.saturating_sub(96);
                let fin = r
                    .position
                    .saturating_add(96)
                    .min(n.saturating_sub(r.motif.len() as u32));
                if r.motif.len() > n as usize {
                    return Err(Refus::Reperes);
                }
                let mut candidats = (debut..=fin).filter(|j| {
                    r.motif.iter().enumerate().all(|(i, h)| {
                        let k = j + i as u32;
                        *lignes
                            .entry(k)
                            .or_insert_with(|| signature(p.image(&self.plan), axe, k))
                            == *h
                    })
                });
                let unique = candidats.next().ok_or(Refus::Reperes)?;
                let bord = i64::from(unique) + i64::from(r.bord) - i64::from(r.position);
                if candidats.next().is_some()
                    || bord <= 0
                    || bord >= i64::from(n)
                    || map.insert(r.bord, bord as u32).is_some()
                {
                    return Err(Refus::Reperes);
                }
            }
            if !map.values().is_sorted_by(|a, b| a < b) {
                return Err(Refus::Reperes);
            }
            for b in plan
                .bandes
                .iter_mut()
                .chain(&mut plan.protections)
                .filter(|b| b.axe == axe)
            {
                b.debut = *map.get(&b.debut).ok_or(Refus::Reperes)?;
                b.fin = *map.get(&b.fin).ok_or(Refus::Reperes)?;
            }
        }
        if plan.coupes(z)?.is_empty() {
            return Err(Refus::Vide);
        }
        Ok(plan)
    }
}
