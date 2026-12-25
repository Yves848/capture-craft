use super::*;
/// Le début et la longueur d'un cadre sur un axe.
fn axe(z: &mut RectPx, vertical: bool) -> (&mut u32, u32) {
    if vertical {
        (&mut z.y, z.hauteur)
    } else {
        (&mut z.x, z.largeur)
    }
}
fn aligner_les(zones: &mut [(Id, RectPx)], vertical: bool) {
    let debuts = zones.iter_mut().map(|(_, z)| *axe(z, vertical).0);
    let Some(debut) = debuts.min() else { return };
    for (_, z) in zones {
        *axe(z, vertical).0 = debut;
    }
}
/// Le même écart entre voisins ; le premier et le dernier ne bougent pas. L'écart devient un
/// recouvrement quand la place manque, et rien ne sort de `limite`, la taille du visuel.
fn repartir_les(zones: &mut [(Id, RectPx)], vertical: bool, limite: u32) {
    let bornes = |mut z: RectPx| {
        let (debut, longueur) = axe(&mut z, vertical);
        (i64::from(*debut), i64::from(longueur))
    };
    zones.sort_by_key(|(_, z)| {
        let (debut, longueur) = bornes(*z);
        2 * debut + longueur
    });
    let [(_, premier), .., (_, dernier)] = *zones else {
        return;
    };
    let ecarts = zones.len() as i64 - 1;
    let total: i64 = zones.iter().map(|(_, z)| bornes(*z).1).sum();
    let (debut, (fin, longueur)) = (bornes(premier).0, bornes(dernier));
    let libre = fin + longueur - debut - total;
    let mut avance = 0;
    for (i, (_, z)) in zones.iter_mut().enumerate() {
        let (place, longueur) = axe(z, vertical);
        let voulue = debut + avance + libre * i as i64 / ecarts;
        *place = voulue.clamp(0, i64::from(limite.saturating_sub(longueur))) as u32;
        avance += i64::from(longueur);
    }
}
fn trait_fin(teinte: Color32) -> Stroke {
    Stroke::new(1.5, teinte)
}
fn poignee(z: Rect) -> Rect {
    Rect::from_center_size(z.max, Vec2::splat(9.))
}
/// Une zone de la capture, à l'écran : `coin` est celui du visuel, `k` son échelle.
fn sur_la_toile(v: &Viseur, z: RectPx, coin: Pos2, k: f32) -> Rect {
    let point = |x: u32, y: u32| {
        let [x, y] = v.projection.vers_le_visuel([x as f32, y as f32]);
        coin + Vec2::new(x, y) * k
    };
    Rect::from_min_max(point(z.x, z.y), point(z.x + z.largeur, z.y + z.hauteur))
}
/// Le cadre d'une zone proposée et son numéro, celui que le panneau lui donne.
fn numeroter(peintre: &egui::Painter, zone: Rect, rang: &mut usize) {
    *rang += 1;
    let teinte = Color32::from_rgb(233, 124, 23);
    peintre.rect_stroke(zone, 0., trait_fin(teinte), StrokeKind::Outside);
    let police = egui::FontId::proportional(13.);
    let texte = peintre.layout_no_wrap(rang.to_string(), police, Color32::WHITE);
    let place = Rect::from_min_size(zone.min, texte.size() + Vec2::new(8., 2.));
    peintre.rect_filled(place, 0., teinte);
    peintre.galley(place.min + Vec2::new(4., 1.), texte, Color32::WHITE);
}
/// La cible d'un agrandissement, sur la capture qu'il agrandit.
pub(super) struct Viseur {
    id: Id,
    /// Absente dans une langue où elle n'a pas encore été donnée : elle peut s'y tracer.
    cible: Option<RectPx>,
    source: RectPx,
    projection: Projection,
}
/// Un geste en cours sur la cible : d'où il part, dans la source, et la cible de départ.
#[derive(Clone, Copy)]
pub(super) struct Visee {
    geste: Geste,
    depart: [f32; 2],
    cible: RectPx,
}
#[derive(Clone, Copy, PartialEq)]
enum Geste {
    Tracer,
    Deplacer,
    Tailler,
}
impl Visee {
    /// La cible quand le pointeur est au point `p` de la source, sans sortir de l'image.
    fn cible(&self, p: [f32; 2], source: RectPx) -> RectPx {
        let bornes = [source.largeur, source.hauteur];
        let z = self.cible;
        let axes = [(z.x, z.largeur), (z.y, z.hauteur)];
        let [(x, largeur), (y, hauteur)] = std::array::from_fn(|i| {
            let max = bornes[i] as f32;
            let (debut, longueur) = (axes[i].0 as f32, axes[i].1 as f32);
            let delta = p[i] - self.depart[i];
            let (a, b) = match self.geste {
                Geste::Tracer => (self.depart[i].min(p[i]), self.depart[i].max(p[i])),
                Geste::Deplacer => {
                    let a = (debut + delta).clamp(0., (max - longueur).max(0.));
                    (a, a + longueur)
                }
                Geste::Tailler => (debut, debut + (longueur + delta).max(1.)),
            };
            let a = a.round().clamp(0., max - 1.);
            (a as u32, (b.round().min(max) - a).max(1.) as u32)
        });
        RectPx {
            x,
            y,
            largeur,
            hauteur,
        }
    }
}
impl Atelier {
    pub(super) fn viseur(&self, id: Id) -> Option<Viseur> {
        let (s, k) = (&self.projet.actuel, self.cle());
        let blocs = || s.pages[self.page].blocs.iter().chain(&s.communs);
        let b = blocs().find(|b| b.id == id && b.visible)?;
        let Nature::Detail(parent) = b.nature else {
            return None;
        };
        let capture = blocs().find(|b| b.id == parent)?.contenu(&k.langue)?;
        Some(Viseur {
            id,
            cible: s.cible(&k, b),
            source: self.images.get(&capture.ressource?)?.zone(),
            projection: s.projeter(&k, parent, &self.images)?,
        })
    }
    pub(super) fn selectionner(&mut self, id: Id, plus: bool) {
        let s = &self.projet.actuel;
        let liste = || s.pages[self.page].blocs.iter().chain(&s.communs);
        let groupe = liste().find(|b| b.id == id).and_then(|b| b.groupe);
        let retirer = plus && self.selection.contains(&id);
        if !plus {
            self.selection.clear()
        }
        for b in liste().filter(|b| b.id == id || groupe.is_some() && b.groupe == groupe) {
            if retirer {
                self.selection.remove(&b.id);
            } else {
                self.selection.insert(b.id);
            }
        }
        self.panneau = Panneau::Element;
    }
    fn positions(&self) -> Vec<(Id, RectPx, bool)> {
        let s = &self.projet.actuel;
        let k = self.cle();
        s.places(&k)
            .unwrap_or_default()
            .into_iter()
            .map(|(b, z)| (b.id, z, s.verrou(&k, b)))
            .collect()
    }
    fn placer(&mut self, changements: &[(Id, RectPx)]) {
        let k = self.cle();
        self.projet.actuel.placer(&k, changements, self.local);
    }
    pub(super) fn ensemble(&mut self, ui: &mut egui::Ui) {
        let t = &tr().studio;
        let k = self.cle();
        let sel = &self.selection;
        let s = &mut self.projet.actuel;
        let groupe = s
            .pages
            .iter()
            .flat_map(|p| &p.blocs)
            .chain(&s.communs)
            .filter_map(|b| b.groupe)
            .max()
            .unwrap_or_default()
            .saturating_add(1);
        ui.horizontal_wrapped(|ui| {
            let grouper = ui.button(t.grouper).clicked();
            let degrouper = ui.button(t.degrouper).clicked();
            if ui.button(t.verrouiller).clicked() {
                let tous = sel.iter().all(|id| s.verrou_de(&k, *id));
                s.verrouiller(&k, sel, !tous, self.local);
            }
            for b in s.pages[self.page]
                .blocs
                .iter_mut()
                .chain(&mut s.communs)
                .filter(|b| sel.contains(&b.id))
            {
                if grouper || degrouper {
                    b.groupe = grouper.then_some(groupe)
                }
            }
        });
        let places: Vec<_> = self
            .positions()
            .into_iter()
            .filter(|(i, _, _)| sel.contains(i))
            .collect();
        if places.is_empty() || places.iter().any(|e| e.2) {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            for (vertical, aligner, repartir) in [
                (false, t.aligner, t.distribuer),
                (true, t.aligner_haut, t.distribuer_haut),
            ] {
                let mut zones: Vec<_> = places.iter().map(|&(id, z, _)| (id, z)).collect();
                if ui.button(aligner).clicked() {
                    aligner_les(&mut zones, vertical);
                    self.placer(&zones);
                }
                if bouton(ui, repartir, zones.len() > 2) {
                    let f = &self.projet.actuel.formats[self.format];
                    let limite = if vertical { f.hauteur } else { f.largeur };
                    repartir_les(&mut zones, vertical, limite);
                    self.placer(&zones);
                }
            }
        });
    }
    fn deplacer(&mut self, d: Vec2, taille: bool, aimant: bool) {
        if d == Vec2::ZERO {
            return;
        }
        let places = self.positions();
        let f = &self.projet.actuel.formats[self.format];
        if places
            .iter()
            .any(|(i, _, v)| *v && self.selection.contains(i))
        {
            return;
        }
        let mut changements = vec![];
        let deplacer =
            |x: u32, delta: f32, max: u32| (x as f32 + delta).round().clamp(0., max as f32) as u32;
        for &(i, mut z, _) in places.iter().filter(|(i, _, _)| self.selection.contains(i)) {
            if taille {
                z.largeur = deplacer(z.largeur, d.x, f.largeur.saturating_sub(z.x)).max(1);
                z.hauteur = deplacer(z.hauteur, d.y, f.hauteur.saturating_sub(z.y)).max(1);
            } else {
                z.x = deplacer(z.x, d.x, f.largeur.saturating_sub(z.largeur));
                z.y = deplacer(z.y, d.y, f.hauteur.saturating_sub(z.hauteur));
                if aimant {
                    for (_, r, _) in places
                        .iter()
                        .filter(|(i, _, _)| !self.selection.contains(i))
                    {
                        if z.x.abs_diff(r.x) < 5 {
                            z.x = r.x;
                        }
                        if z.y.abs_diff(r.y) < 5 {
                            z.y = r.y;
                        }
                    }
                    if z.x.abs_diff(f.largeur.saturating_sub(z.largeur) / 2) < 5 {
                        z.x = f.largeur.saturating_sub(z.largeur) / 2
                    }
                    if z.y.abs_diff(f.hauteur.saturating_sub(z.hauteur) / 2) < 5 {
                        z.y = f.hauteur.saturating_sub(z.hauteur) / 2
                    }
                }
            }
            changements.push((i, z));
        }
        if !changements.is_empty() {
            self.placer(&changements);
        }
    }
    pub(super) fn dessiner(&mut self, ui: &mut egui::Ui, place: Vec2) {
        let f = &self.projet.actuel.formats[self.format];
        let taille = Vec2::new(f.largeur as f32, f.hauteur as f32);
        let k = if self.taille_reelle {
            1. / ui.ctx().pixels_per_point()
        } else {
            ((place.x - 26.) / taille.x)
                .min((place.y - 26.) / taille.y)
                .max(0.001)
                * self.zoom
        };
        ui.painter().rect_filled(
            Rect::from_min_size(ui.cursor().min, place),
            6.,
            apparence::jetons().toile,
        );
        let zones = self.positions();
        let seul = (self.selection.len() == 1).then(|| self.selection.first().copied());
        let viseur = seul.flatten().and_then(|id| self.viseur(id));
        self.viser &= viseur.is_some();
        let proposees = viseur.as_ref().map(|v| self.recherches_de(v.id));
        let proposees = proposees.unwrap_or_default();
        let mut rang = 0;
        let mut mouvement = None;
        let mut nouvelle_cible = None;
        egui::ScrollArea::both()
            .id_salt("studio-toile")
            .max_width(place.x)
            .max_height(place.y)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let (r, rep) =
                    ui.allocate_exact_size((taille * k).max(place), Sense::click_and_drag());
                let ppp = ui.ctx().pixels_per_point();
                let cadre = crate::composants::au_milieu(r, taille * k, ppp);
                let peintre = ui.painter().with_clip_rect(r.intersect(ui.clip_rect()));
                let Some(v) = &self.apercu else { return };
                let tuiles = self.essai.as_ref().map_or(&v.tuiles, |q| &q.tuiles);
                for (p, tex) in tuiles {
                    peintre.image(
                        tex.id(),
                        Rect::from_min_size(cadre.min + p.min.to_vec2() * k, p.size() * k),
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                        Color32::WHITE,
                    );
                }
                let zone = |s: RectPx| {
                    Rect::from_min_size(
                        cadre.min + Vec2::new(s.x as f32, s.y as f32) * k,
                        Vec2::new(s.largeur as f32, s.hauteur as f32) * k,
                    )
                };
                if self.guide && self.essai.is_none() {
                    for &(id, z, verrou) in &zones {
                        let b = zone(z);
                        let active = self.selection.contains(&id);
                        let alerte = v.alertes.iter().any(|(i, _)| *i == id);
                        if !active && !alerte {
                            continue;
                        }
                        let teinte = if alerte {
                            Color32::from_rgb(233, 124, 23)
                        } else {
                            Color32::from_rgb(30, 129, 243)
                        };
                        peintre.rect_stroke(b, 2., trait_fin(teinte), StrokeKind::Outside);
                        if active && !verrou {
                            peintre.rect_filled(poignee(b), 1., teinte);
                        }
                        if (self.liens || viseur.is_some())
                            && let Some(v) = self.viseur(id)
                            && let Some(cible) = v.cible
                        {
                            let cible = sur_la_toile(&v, cible, cadre.min, k);
                            if self.liens {
                                peintre
                                    .line_segment([b.center(), cible.center()], trait_fin(teinte));
                            }
                            if viseur.is_some() {
                                peintre.rect_stroke(
                                    cible,
                                    0.,
                                    trait_fin(teinte),
                                    StrokeKind::Middle,
                                );
                                peintre.rect_filled(poignee(cible), 1., teinte);
                            }
                        }
                    }
                }
                if self.essai.is_some() {
                    return;
                }
                if let Some(v) = &viseur {
                    for (zone, _) in proposees.iter().flat_map(|&n| &self.recherches[n].trouvees) {
                        numeroter(&peintre, sur_la_toile(v, *zone, cadre.min, k), &mut rang);
                    }
                }
                let origine = ui
                    .input(|s| s.pointer.press_origin())
                    .or_else(|| rep.interact_pointer_pos());
                let hit = origine.and_then(|p| {
                    zones
                        .iter()
                        .rev()
                        .find(|(_, z, _)| zone(*z).expand(4.).contains(p))
                });
                // La cible de l'agrandissement choisi se prend sur la capture, sous l'encart.
                let au_dessus = hit.is_some_and(|h| viseur.as_ref().is_some_and(|v| v.id == h.0));
                if let (Some(v), Some(p)) = (&viseur, origine)
                    && self.guide
                {
                    let cible = v.cible.map(|z| sur_la_toile(v, z, cadre.min, k));
                    let point = |p: Pos2| {
                        let p = (p - cadre.min) / k;
                        v.projection.vers_la_source([p.x, p.y])
                    };
                    if rep.drag_started() {
                        let geste = if self.viser {
                            Some(Geste::Tracer)
                        } else if au_dessus {
                            None
                        } else if cible.is_some_and(|c| poignee(c).expand(4.).contains(p)) {
                            Some(Geste::Tailler)
                        } else {
                            cible
                                .is_some_and(|c| c.contains(p))
                                .then_some(Geste::Deplacer)
                        };
                        self.visee = geste.map(|geste| Visee {
                            geste,
                            depart: point(p),
                            // Un tracé ne part d'aucune cible.
                            cible: v.cible.unwrap_or(v.source),
                        });
                        self.viser = false;
                    }
                    if let (Some(visee), Some(p)) = (self.visee, rep.interact_pointer_pos()) {
                        nouvelle_cible = Some((v.id, visee.cible(point(p), v.source)));
                    }
                }
                if self.viser && rep.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
                }
                if rep.drag_stopped() {
                    self.visee = None;
                }
                if self.visee.is_some() || nouvelle_cible.is_some() {
                    return;
                }
                if (rep.clicked() || rep.drag_started())
                    && let Some(&(id, _, _)) = hit
                {
                    if rep.clicked() || !self.selection.contains(&id) {
                        self.selectionner(id, ui.input(|s| s.modifiers.shift));
                    }
                } else if rep.clicked() {
                    self.selection.clear();
                }
                if rep.drag_started() {
                    self.deplacement = origine;
                }
                if rep.dragged()
                    && let (Some(a), Some(b)) = (self.deplacement, rep.interact_pointer_pos())
                {
                    let delta = ((b - a) / k).round();
                    let taille = hit.is_some_and(|(_, z, _)| {
                        origine.is_some_and(|p| p.distance(zone(*z).max) < 13.)
                    });
                    mouvement =
                        Some((delta, taille, self.aimant && !ui.input(|s| s.modifiers.alt)));
                    self.deplacement = Some(a + delta * k);
                }
                if rep.drag_stopped() {
                    self.deplacement = None
                }
            });
        if !ui.ctx().egui_wants_keyboard_input() {
            use egui::Key;
            let (delta, taille) = ui.input(|s| {
                let axe = |p, n| (i32::from(s.key_pressed(p)) - i32::from(s.key_pressed(n))) as f32;
                (
                    Vec2::new(
                        axe(Key::ArrowRight, Key::ArrowLeft),
                        axe(Key::ArrowDown, Key::ArrowUp),
                    ) * if s.modifiers.shift { 10. } else { 1. },
                    s.modifiers.alt,
                )
            });
            if delta != Vec2::ZERO {
                mouvement = Some((delta, taille, false));
            }
        }
        if let Some((id, cible)) = nouvelle_cible {
            let k = self.cle();
            self.projet.actuel.cibler(&k, id, cible, self.local);
        }
        if let Some((d, t, a)) = mouvement {
            self.deplacer(d, t, a);
        }
    }
}
