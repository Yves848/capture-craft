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
    /// La charte, ses images dites par leur empreinte : les numéros changent d'une composition
    /// à l'autre, et la révision compte des gestes.
    fn charte_comparable(&self) -> (Charte, Vec<Option<&str>>) {
        let empreinte = |id| {
            let r = self.ressources.iter().find(|r| r.id == id);
            r.map(|r| r.empreinte.as_str())
        };
        let mut c = self.charte.clone();
        c.revision = 0;
        let mut images: Vec<_> = c.logos.drain(..).map(empreinte).collect();
        images.sort_unstable();
        images.dedup();
        if let Fond::Image(id) = c.fond {
            images.push(empreinte(id));
            c.fond = Fond::Image(0);
        }
        (c, images)
    }
    pub fn meme_charte(&self, autre: &Self) -> bool {
        self.charte_comparable() == autre.charte_comparable()
    }
    /// Prend la charte d'une autre composition, avec ses logos et son fond ; `racine` est le
    /// dossier d'où partent ses chemins. Ce qui a été réglé élément par élément reste. Rend
    /// les ressources ajoutées.
    pub fn reprendre_la_charte(&mut self, autre: &Self, racine: &std::path::Path) -> Vec<Id> {
        let mut nouvelles = vec![];
        let mut reprendre = |s: &mut Self, id: Id| {
            let r = autre.ressources.iter().find(|r| r.id == id)?;
            let connue = s
                .ressources
                .iter()
                .find(|q| q.usage == r.usage && q.empreinte == r.empreinte);
            if let Some(q) = connue {
                return Some(q.id);
            }
            let id = s.numero();
            s.ressources.push(Ressource {
                id,
                chemin: racine.join(&r.chemin),
                ..r.clone()
            });
            nouvelles.push(id);
            Some(id)
        };
        let mut charte = autre.charte.clone();
        charte.logos = (charte.logos.iter())
            .filter_map(|&id| reprendre(self, id))
            .collect();
        if let Fond::Image(id) = charte.fond {
            charte.fond = reprendre(self, id).map_or(Fond::Uni, Fond::Image);
        }
        self.charte = charte;
        nouvelles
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
        Ok(self
            .emplacements(k)?
            .into_iter()
            .map(|e| (e.bloc, e.place))
            .collect())
    }
    pub(super) fn correction(&self, k: &Cle, id: Id) -> Option<&Correction> {
        self.variante(k)?.corrections.iter().find(|c| c.id == id)
    }
    /// Verrouillé partout, ou dans cette variante.
    pub fn verrou(&self, k: &Cle, b: &Bloc) -> bool {
        b.verrou || self.correction(k, b.id).is_some_and(|c| c.verrou)
    }
    pub fn verrou_de(&self, k: &Cle, id: Id) -> bool {
        let page = self.pages.iter().filter(|p| p.id == k.page);
        let mut blocs = page.flat_map(|p| &p.blocs).chain(&self.communs);
        blocs.any(|b| b.id == id && self.verrou(k, b))
    }
    /// Un élément verrouillé garde sa case, et les autres la leur : sa place est retenue dans
    /// la variante. Sans place retenue — un fichier d'avant —, il sort de la disposition.
    fn hors_disposition(&self, k: &Cle, b: &Bloc) -> bool {
        b.verrou && !self.correction(k, b.id).is_some_and(|c| c.verrou)
    }
    pub(super) fn emplacements(&self, k: &Cle) -> Result<Vec<Emplacement<'_>>, Incident> {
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
        for b in p
            .blocs
            .iter()
            .filter(|b| b.visible && !self.hors_disposition(k, b))
        {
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
            let manuel = disposition == Disposition::Libre
                || self.hors_disposition(k, b)
                || self.communs.iter().any(|v| v.id == b.id);
            let case = if manuel {
                f.en_pixels(b.cadre)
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
                f.en_pixels(b.cadre)
            };
            places.push(Emplacement {
                bloc: b,
                case,
                place: self
                    .correction(k, b.id)
                    .and_then(|c| c.cadre)
                    .unwrap_or(case),
            })
        }
        Ok(places)
    }
    /// La disposition d'une page dans un format.
    fn disposition(&self, page: Id, format: &str) -> Option<Disposition> {
        let f = self.formats.iter().find(|f| f.nom == format)?;
        let p = self.pages.iter().find(|p| p.id == page)?;
        Some(f.disposition.unwrap_or(p.disposition))
    }
    /// Change la disposition de la page, ou du seul format de `k`. Le placement libre part de
    /// ce qu'on voit dans `k` : sans cela, chaque élément sauterait à un cadre jamais réglé.
    pub fn disposer(&mut self, k: &Cle, v: Disposition, format_seul: bool) {
        if v == Disposition::Libre {
            let pages: Vec<_> = self.pages.iter().map(|p| p.id).collect();
            for page in pages {
                // Un cadre libre déjà employé ailleurs ne bouge pas pour un seul format.
                let fige = if format_seul {
                    let mut formats = self.formats.iter();
                    formats.all(|f| self.disposition(page, &f.nom) != Some(Disposition::Libre))
                } else {
                    page == k.page
                };
                if fige {
                    self.figer(&Cle { page, ..k.clone() });
                }
            }
        }
        if let Some(f) = self.formats.iter_mut().find(|f| f.nom == k.format) {
            f.disposition = format_seul.then_some(v);
        }
        if !format_seul && let Some(p) = self.pages.iter_mut().find(|p| p.id == k.page) {
            p.disposition = v;
        }
    }
    /// Écrit dans chaque cadre la case qu'occupe l'élément dans `k`.
    fn figer(&mut self, k: &Cle) {
        let cases: Vec<_> = self
            .emplacements(k)
            .unwrap_or_default()
            .into_iter()
            .map(|e| (e.bloc.id, e.case))
            .collect();
        let Some(f) = self.formats.iter().find(|f| f.nom == k.format) else {
            return;
        };
        let Some(p) = self.pages.iter_mut().find(|p| p.id == k.page) else {
            return;
        };
        for b in &mut p.blocs {
            if let Some((_, z)) = cases.iter().find(|(i, _)| *i == b.id)
                && f.en_pixels(b.cadre) != *z
            {
                b.cadre = f.relatif(*z);
            }
        }
    }
    /// Place des éléments dans `k`, ou dans toutes les variantes : le reste de la page se
    /// fige alors où il est.
    pub fn placer(&mut self, k: &Cle, changements: &[(Id, RectPx)], variante_seule: bool) {
        if variante_seule {
            for &(id, z) in changements {
                self.corriger(k, id).cadre = Some(z);
            }
            return;
        }
        self.disposer(k, Disposition::Libre, false);
        let Some(f) = self.formats.iter().find(|f| f.nom == k.format) else {
            return;
        };
        let page = self.pages.iter_mut().filter(|p| p.id == k.page);
        for b in page.flat_map(|p| &mut p.blocs).chain(&mut self.communs) {
            if let Some((_, z)) = changements.iter().find(|(i, _)| *i == b.id) {
                b.cadre = f.relatif(*z);
            }
        }
        // Un placement propre à cette variante cacherait celui qu'on vient de donner.
        for &(id, _) in changements {
            self.ajuster_la_correction(k, id, |c| c.cadre = None);
        }
    }
    /// Donne sa cible à un agrandissement, dans `k` ou partout où ce contenu sert. Elle reste
    /// alors à vérifier.
    pub fn cibler(&mut self, k: &Cle, id: Id, cible: RectPx, variante_seule: bool) {
        if variante_seule {
            self.corriger(k, id).cible = Some(cible);
            return;
        }
        let page = self.pages.iter_mut().filter(|p| p.id == k.page);
        let blocs = page.flat_map(|p| &mut p.blocs).chain(&mut self.communs);
        for b in blocs.filter(|b| b.id == id) {
            let mut c = b.contenu(&k.langue).cloned().unwrap_or_else(|| Contenu {
                langue: k.langue.clone(),
                ..Default::default()
            });
            c.cible = Some(cible);
            c.confirme = false;
            b.associer(c);
        }
        // Une cible propre à cette variante cacherait celle qu'on vient de donner.
        self.ajuster_la_correction(k, id, |c| c.cible = None);
    }
    /// Corrige, et ne garde pas une correction vide.
    fn ajuster_la_correction(&mut self, k: &Cle, id: Id, f: impl FnOnce(&mut Correction)) {
        if let Some(v) = self.variantes.iter_mut().find(|v| v.cle == *k) {
            if let Some(c) = v.corrections.iter_mut().find(|c| c.id == id) {
                f(c);
            }
            v.corrections.retain(|c| !c.vide());
        }
    }
    /// Met un élément sur toutes les pages, ou sur la seule page de `k`. La disposition range
    /// les captures sans voir les éléments communs : la page passe au placement libre, pour
    /// que rien ne vienne s'étaler dessous.
    pub fn partager(&mut self, k: &Cle, id: Id, partage: bool) {
        let range = |b: &Bloc| b.id == id && (b.nature.texte() || b.nature == Nature::Capture);
        let page = |s: &Self| s.pages.iter().position(|p| p.id == k.page);
        let Some(i) = page(self) else { return };
        if partage {
            if self.pages[i].blocs.iter().any(range)
                && self.disposition(k.page, &k.format) != Some(Disposition::Libre)
            {
                self.disposer(k, Disposition::Libre, false);
            }
            let Some(b) = self.pages[i].blocs.iter().find(|b| b.id == id).cloned() else {
                return;
            };
            for p in &mut self.pages {
                p.blocs.retain(|b| b.id != id);
            }
            self.communs.push(b);
        } else if let Some(n) = self.communs.iter().position(|b| b.id == id) {
            let b = self.communs.remove(n);
            self.pages[i].blocs.push(b);
        }
    }
    /// Verrouille ou libère des éléments sans rien déplacer, dans la variante `k` ou dans
    /// toutes. La place est retenue variante par variante : une autre disposition range
    /// ensuite les autres éléments, pas ceux-là.
    pub fn verrouiller(&mut self, k: &Cle, ids: &BTreeSet<Id>, oui: bool, variante_seule: bool) {
        let place = |s: &Self, k: &Cle, id: Id| {
            let e = s.emplacements(k).ok()?;
            e.iter()
                .find(|e| e.bloc.id == id)
                .map(|e| (e.case, e.place))
        };
        let commun = |s: &Self, id| s.communs.iter().any(|b| b.id == id);
        let mut avant = vec![];
        for c in self.cles() {
            for &id in ids {
                let visee = c == *k || !variante_seule && (c.page == k.page || commun(self, id));
                if visee && let Some((case, z)) = place(self, &c, id) {
                    avant.push((c.clone(), id, case, z));
                }
            }
        }
        if !variante_seule {
            let format = self.formats.iter().find(|f| f.nom == k.format).cloned();
            let page = self.pages.iter_mut().filter(|p| p.id == k.page);
            let blocs = page.flat_map(|p| &mut p.blocs).chain(&mut self.communs);
            for b in blocs.filter(|b| ids.contains(&b.id)) {
                b.verrou = oui;
                // Pour une variante qui n'existe pas encore.
                let case = avant.iter().find(|a| a.0 == *k && a.1 == b.id);
                if let (Some(f), Some((_, _, case, _))) = (&format, case)
                    && f.en_pixels(b.cadre) != *case
                {
                    b.cadre = f.relatif(*case);
                }
            }
        }
        for (c, id, _, z) in &avant {
            let correction = self.corriger(c, *id);
            correction.verrou = oui;
            if oui {
                correction.cadre.get_or_insert(*z);
            }
        }
        if !oui {
            for (c, id, _, z) in avant {
                let case = place(self, &c, id).map(|(case, _)| case);
                self.ajuster_la_correction(&c, id, |c| {
                    c.cadre = (case != Some(z)).then_some(z);
                });
            }
        }
        self.variantes
            .retain(|v| !v.corrections.is_empty() || v.accord.is_some() || v.recu.is_some());
    }
    /// Un format ou une langue de plus : `suite` donne la nouvelle variante de chaque
    /// variante recopiée, où ce qui est verrouillé garde sa place.
    pub fn reprendre_les_verrous(&mut self, suite: impl Fn(&Cle) -> Option<Cle>) {
        let nouvelles: Vec<_> = self
            .variantes
            .iter()
            .filter_map(|v| {
                let mut corrections = v.corrections.clone();
                corrections.retain(|c| c.verrou);
                for c in &mut corrections {
                    (c.corps, c.cible) = (None, None);
                }
                (!corrections.is_empty()).then_some(Variante {
                    cle: suite(&v.cle)?,
                    corrections,
                    accord: None,
                    recu: None,
                })
            })
            .collect();
        self.variantes.extend(nouvelles);
    }
}
/// Où se pose un élément : la case que lui donne la disposition, et sa place une fois
/// corrigée pour la variante.
pub(super) struct Emplacement<'a> {
    pub bloc: &'a Bloc,
    pub case: RectPx,
    pub place: RectPx,
}
impl Correction {
    fn vide(&self) -> bool {
        !self.verrou && self.cadre.is_none() && self.corps.is_none() && self.cible.is_none()
    }
    /// Ce qu'une correction change au visuel, pour son accord : retenir un élément dans sa
    /// case ne change rien.
    pub(super) fn effet(&self, case: RectPx) -> Option<Self> {
        let mut c = self.clone();
        if c.verrou {
            c.verrou = false;
            c.cadre = c.cadre.filter(|z| *z != case);
            return (!c.vide()).then_some(c);
        }
        Some(c)
    }
}
impl Format {
    /// Un cadre en dix-millièmes, en pixels de ce format, et l'inverse.
    fn en_pixels(&self, z: RectPx) -> RectPx {
        let px = |v, t| ((u64::from(v) * u64::from(t) + 5000) / 10000) as u32;
        RectPx {
            x: px(z.x, self.largeur),
            y: px(z.y, self.hauteur),
            largeur: px(z.largeur, self.largeur),
            hauteur: px(z.hauteur, self.hauteur),
        }
    }
    pub fn relatif(&self, z: RectPx) -> RectPx {
        let part =
            |v: u32, t: u32| ((u64::from(v) * 10_000 + u64::from(t / 2)) / u64::from(t)) as u32;
        RectPx {
            x: part(z.x, self.largeur),
            y: part(z.y, self.hauteur),
            largeur: part(z.largeur, self.largeur).max(1),
            hauteur: part(z.hauteur, self.hauteur).max(1),
        }
    }
}
