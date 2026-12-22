use super::*;
fn unique<T: Ord>(i: impl Iterator<Item = T>) -> bool {
    let mut connus = BTreeSet::new();
    i.into_iter().all(|e| connus.insert(e))
}
fn admissible(z: RectPx) -> bool {
    z.largeur > 0
        && z.hauteur > 0
        && [z.x, z.y, z.largeur, z.hauteur]
            .into_iter()
            .all(|v| v <= 100_000)
}
fn valide(b: &Bloc) -> bool {
    b.id > 0
        && b.id <= 10_000_000
        && admissible(b.cadre)
        && b.adresse.len() <= 1024
        && b.corps.is_none_or(|k| (1..=512).contains(&k))
        && b.contenus.len() <= 32
        && unique(b.contenus.iter().map(|c| &c.langue))
        && b.contenus.iter().all(|c| {
            (c.langue.is_empty() || identifiant(&c.langue))
                && c.texte.len() <= 8192
                && c.alternatif.len() <= 4096
                && c.cible.is_none_or(admissible)
        })
}
impl Composition {
    pub fn valide(&self) -> bool {
        let c = &self.charte;
        [&self.projet, &self.nom, &self.modele, &c.nom]
            .into_iter()
            .all(|s| identifiant(s))
            && c.police.len() < 128
            && [c.marge, c.ecart, c.coins, c.bord, c.ombre]
                .iter()
                .all(|x| *x <= 4096)
            && [c.titre, c.legende, c.minimum]
                .iter()
                .all(|x| (1..=512).contains(x))
            && (1..=32).contains(&self.langues.len())
            && self.langues.iter().all(|s| identifiant(s))
            && unique(self.langues.iter().map(|l| l.to_ascii_lowercase()))
            && self.ressources.len() <= 1024
            && unique(self.ressources.iter().map(|r| r.id))
            && self.ressources.iter().all(|r| {
                r.id > 0
                    && r.id < 10_000_000
                    && r.empreinte.len() == 64
                    && r.empreinte.bytes().all(|b| b.is_ascii_hexdigit())
                    && r.langue.as_ref().is_none_or(|l| identifiant(l))
            })
            && (1..=32).contains(&self.formats.len())
            && unique(self.formats.iter().map(|f| f.nom.to_ascii_lowercase()))
            && self.formats.iter().all(Format::valide)
            && (1..=128).contains(&self.pages.len())
            && unique(self.pages.iter().map(|p| p.id))
            && self.pages.len() * self.langues.len() * self.formats.len() <= 4096
            && self.pages.iter().all(|p| {
                p.id > 0
                    && p.id < 10_000_000
                    && p.blocs.len() + self.communs.len() <= 256
                    && unique(p.blocs.iter().chain(&self.communs).map(|b| b.id))
                    && p.blocs.iter().chain(&self.communs).all(valide)
            })
            && self.variantes.len() <= 4096
            && unique(self.variantes.iter().map(|v| &v.cle))
            && self.variantes.iter().all(|v| {
                v.corrections.len() <= 256
                    && unique(v.corrections.iter().map(|c| c.id))
                    && v.corrections.iter().all(|c| {
                        c.cadre.is_none_or(admissible)
                            && c.cible.is_none_or(admissible)
                            && c.corps.is_none_or(|s| (1..=512).contains(&s))
                    })
            })
    }
    pub fn cles(&self) -> Vec<Cle> {
        let mut v = vec![];
        for p in &self.pages {
            for f in &self.formats {
                for langue in &self.langues {
                    v.push(Cle {
                        page: p.id,
                        format: f.nom.clone(),
                        langue: langue.clone(),
                    });
                }
            }
        }
        v
    }
    pub fn variante(&self, k: &Cle) -> Option<&Variante> {
        self.variantes.iter().find(|v| v.cle == *k)
    }
    pub fn variante_mut(&mut self, k: &Cle) -> &mut Variante {
        let i = self
            .variantes
            .iter()
            .position(|v| v.cle == *k)
            .unwrap_or_else(|| {
                self.variantes.push(Variante {
                    cle: k.clone(),
                    corrections: vec![],
                    accord: None,
                    recu: None,
                });
                self.variantes.len() - 1
            });
        &mut self.variantes[i]
    }
    pub fn corriger(&mut self, k: &Cle, id: Id) -> &mut Correction {
        let v = self.variante_mut(k);
        let i = v
            .corrections
            .iter()
            .position(|b| b.id == id)
            .unwrap_or_else(|| {
                v.corrections.push(Correction {
                    id,
                    cadre: None,
                    corps: None,
                    cible: None,
                    verrou: false,
                });
                v.corrections.len() - 1
            });
        &mut v.corrections[i]
    }
    pub fn numero(&self) -> Id {
        self.pages
            .iter()
            .flat_map(|p| &p.blocs)
            .chain(&self.communs)
            .map(|b| b.id)
            .chain(self.ressources.iter().map(|r| r.id))
            .chain(self.pages.iter().map(|p| p.id))
            .max()
            .unwrap_or(0)
            + 1
    }
    pub fn ajouter(&mut self, page: usize, nature: Nature, contenu: Option<Contenu>) -> Id {
        let id = self.numero();
        let mut b = Bloc::nouveau(id, nature);
        if matches!(nature, Nature::Detail(_) | Nature::Logo | Nature::Forme) {
            b.cadre = RectPx {
                x: 6200,
                y: 6400,
                largeur: 3000,
                hauteur: 2450,
            };
        }
        if let Some(c) = contenu {
            b.associer(c);
        }
        self.pages[page].blocs.push(b);
        id
    }
    pub fn dupliquer_page(&mut self, i: usize) {
        let mut p = self.pages[i].clone();
        let ancien = p.id;
        p.id = self.numero();
        let mut variantes = vec![];
        for v in self.variantes.iter().filter(|v| v.cle.page == ancien) {
            let mut n = v.clone();
            n.cle.page = p.id;
            n.accord = None;
            n.recu = None;
            variantes.push(n)
        }
        self.pages.insert(i + 1, p);
        self.variantes.extend(variantes);
    }
    pub fn modele(&self) -> Projet {
        let mut s = self.clone();
        s.ressources.clear();
        s.variantes.clear();
        s.charte.logos.clear();
        s.nom = "modele".into();
        s.projet = "local".into();
        if matches!(s.charte.fond, Fond::Image(_)) {
            s.charte.fond = Fond::Uni;
        }
        for b in s
            .communs
            .iter_mut()
            .chain(s.pages.iter_mut().flat_map(|p| &mut p.blocs))
        {
            b.adresse.clear();
            b.contenus.clear();
        }
        Projet {
            actuel: s,
            ..Default::default()
        }
    }
    pub fn remplacer(&mut self, id: Id, nouveau: Ressource) {
        for p in &mut self.pages {
            let enfants: Vec<_> = p
                .blocs
                .iter()
                .chain(&self.communs)
                .filter(|b| b.contenus.iter().any(|c| c.ressource == Some(id)))
                .map(|b| b.id)
                .collect();
            for b in &mut p.blocs {
                for c in &mut b.contenus {
                    if c.ressource == Some(id)
                        || matches!(b.nature,Nature::Detail(parent) if enfants.contains(&parent))
                    {
                        c.confirme = false
                    }
                }
            }
        }
        for b in &mut self.communs {
            for c in &mut b.contenus {
                if c.ressource == Some(id) || matches!(b.nature, Nature::Detail(_)) {
                    c.confirme = false
                }
            }
        }
        if let Some(r) = self.ressources.iter_mut().find(|r| r.id == id) {
            *r = nouveau;
        }
    }
    pub fn places(&self, k: &Cle) -> Result<Vec<(&Bloc, RectPx)>, Incident> {
        let f = self
            .formats
            .iter()
            .find(|f| f.nom == k.format)
            .filter(|v| v.valide())
            .ok_or(Incident::Format)?;
        let p = self
            .pages
            .iter()
            .find(|p| p.id == k.page)
            .ok_or(Incident::Format)?;
        let disposition = f.disposition.unwrap_or(p.disposition);
        let m = f.marge.unwrap_or(self.charte.marge);
        let e = self.charte.ecart;
        let l = f.largeur.saturating_sub(2 * m);
        let h = f.hauteur.saturating_sub(2 * m);
        let mut images = 0;
        let mut textes = 0;
        for b in p.blocs.iter().filter(|b| b.visible && !b.verrou) {
            if b.nature.texte() {
                textes += 1
            }
            if b.nature == Nature::Capture {
                images += 1
            }
        }
        let gauche = disposition == Disposition::Editoriale && f.largeur > f.hauteur;
        let reserve = if textes > 0 && images > 0 {
            if gauche { l / 3 } else { h / 4 }
        } else {
            0
        };
        let texte = if images == 0 {
            h
        } else if gauche {
            h
        } else {
            reserve
        };
        let dx = if gauche && reserve > 0 {
            reserve + e
        } else {
            0
        };
        let dy = if !gauche && reserve > 0 {
            reserve + e
        } else {
            0
        };
        let mut places = vec![];
        let mut i = 0;
        let mut j = 0;
        let cols = match disposition {
            Disposition::AvantApres if f.hauteur > f.largeur => 1,
            Disposition::AvantApres => 2,
            _ => (images as f64).sqrt().ceil() as u32,
        }
        .clamp(1, images.max(1));
        let lignes = images.div_ceil(cols).max(1);
        let w = l.saturating_sub(dx + e * (cols - 1)) / cols;
        let a = h.saturating_sub(dy + e * (lignes - 1)) / lignes;
        for b in p.blocs.iter().chain(&self.communs).filter(|b| b.visible) {
            let normalise = |s: RectPx| {
                let px = |v, t| ((u64::from(v) * u64::from(t) + 5000) / 10000) as u32;
                RectPx {
                    x: px(s.x, f.largeur),
                    y: px(s.y, f.hauteur),
                    largeur: px(s.largeur, f.largeur),
                    hauteur: px(s.hauteur, f.hauteur),
                }
            };
            let manuel = disposition == Disposition::Libre
                || b.verrou
                || self.communs.iter().any(|v| v.id == b.id);
            let mut z = if manuel {
                normalise(b.cadre)
            } else if b.nature.texte() {
                let hauteur = texte.saturating_sub(e * (textes.max(1) - 1)) / textes.max(1);
                let z = RectPx {
                    x: m,
                    y: m + (hauteur + e) * j,
                    largeur: if gauche && images > 0 { reserve } else { l },
                    hauteur,
                };
                j += 1;
                z
            } else if b.nature == Nature::Capture {
                let z = if disposition == Disposition::Superposition {
                    let pas = (l.min(h) / 6) / images.max(1);
                    let decalage = pas * (images.max(1) - 1);
                    RectPx {
                        x: m + dx + i * pas,
                        y: m + dy + i * pas,
                        largeur: l.saturating_sub(dx + decalage),
                        hauteur: h.saturating_sub(dy + decalage),
                    }
                } else {
                    RectPx {
                        x: m + dx + (i % cols) * (w + e),
                        y: m + dy + (i / cols) * (a + e),
                        largeur: w,
                        hauteur: a,
                    }
                };
                i += 1;
                z
            } else {
                normalise(b.cadre)
            };
            if let Some(c) = self
                .variante(k)
                .and_then(|v| v.corrections.iter().find(|c| c.id == b.id))
                .and_then(|c| c.cadre)
            {
                z = c
            }
            places.push((b, z))
        }
        Ok(places)
    }
}
