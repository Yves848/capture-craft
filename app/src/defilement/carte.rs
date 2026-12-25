//! La carte des prises, et le désaccord d'une vue refusée. Un numéro et un signe disent ce
//! qu'une couleur seule laisserait deviner ; ce qui manque est hachuré, et nommé en texte.
use super::*;
use eframe::egui::{FontId, Pos2, Sense, Ui};

/// Ce qu'on montre autour d'un endroit qui a changé, en pixels de l'image.
const MARGE: u32 = 24;
/// Un extrait tient dans le panneau, à sa taille réelle.
const EXTRAIT: [u32; 2] = [410, 120];

/// L'endroit d'un conflit, et ses deux versions à leur taille réelle.
pub(super) struct Desaccord {
    pub conflit: Conflit,
    /// Ce que montrent les extraits, dans la nouvelle vue.
    pub zone: RectPx,
    /// Ce qui est déjà assemblé, puis la nouvelle vue.
    pub extraits: [ImageRvba; 2],
    textures: Option<[egui::TextureHandle; 2]>,
}

impl Desaccord {
    /// Le conflit du dernier ajout refusé, s'il est situé.
    pub fn de(planche: &Planche, image: &ImageRvba) -> Option<Self> {
        let conflit = planche.conflit()?;
        let z = conflit.zone;
        let etendre = |debut: u32, n: u32, total: u32, max: u32| {
            let debut = debut.saturating_sub(MARGE);
            (debut, (n + 2 * MARGE).min(max).min(total - debut))
        };
        let (x, largeur) = etendre(z.x, z.largeur, image.largeur(), EXTRAIT[0]);
        let (y, hauteur) = etendre(z.y, z.hauteur, image.hauteur(), EXTRAIT[1]);
        let zone = RectPx {
            x,
            y,
            largeur,
            hauteur,
        };
        let extraits = [
            planche.deja_la(conflit.vue, zone),
            ccraft_coeur::decouper(image, Some(zone)).ok()?,
        ];
        Some(Self {
            conflit,
            zone,
            extraits,
            textures: None,
        })
    }

    pub fn afficher(&mut self, ui: &mut Ui) {
        let t = &tr().defilement;
        let ctx = ui.ctx().clone();
        let textures = self
            .textures
            .get_or_insert_with(|| self.extraits.each_ref().map(|i| miniature(&ctx, i)));
        let ppp = ui.pixels_per_point();
        let (z, e) = (self.conflit.zone, self.zone);
        for (nom, texture) in [t.deja, t.nouvelle].into_iter().zip(textures) {
            ui.strong(nom);
            let taille = Vec2::new(e.largeur as f32, e.hauteur as f32) / ppp;
            let r = ui.add(egui::Image::new(&*texture).fit_to_exact_size(taille));
            let change = Rect::from_min_size(
                r.rect.min + Vec2::new((z.x - e.x) as f32, (z.y - e.y) as f32) / ppp,
                Vec2::new(z.largeur as f32, z.hauteur as f32) / ppp,
            );
            ui.painter().rect_stroke(
                change.expand(2.).intersect(r.rect),
                0.,
                Stroke::new(1.5, apparence::jetons().erreur),
                StrokeKind::Outside,
            );
        }
    }
}

fn rectangle([x, y, l, h]: [i32; 4]) -> Rect {
    Rect::from_min_size(Pos2::new(x as f32, y as f32), Vec2::new(l as f32, h as f32))
}

/// La vue `v` entière, sans ses bandes, à sa place dans le rendu.
fn contenu(p: &Planche, v: Vue, garder: bool) -> Rect {
    let b = p.bandes();
    let zone = RectPx {
        x: b.gauche,
        y: b.haut,
        largeur: v.largeur,
        hauteur: v.hauteur,
    };
    rectangle(p.place(v, zone, garder))
}

/// La carte tient dans cette hauteur ; plus grande, elle défile.
const HAUTEUR: f32 = 260.;
/// Le petit côté de la carte ne descend pas dessous : deux numéros y tiennent côte à côte.
const COTE_LISIBLE: f32 = 96.;

/// Un relevé de l'assemblage. Le fil de calcul emporte la planche à chaque raccord : la carte
/// et les dimensions se lisent ici en attendant.
pub(super) struct Carte {
    pub taille: [u32; 2],
    pub octets: usize,
    /// Sans trou, donc prête à sortir.
    pub entiere: bool,
    /// On s'en tient à une portion.
    pub limitee: bool,
    /// Les dimensions, bandes comprises, de la plus grande partie sans trou.
    pub portion: Option<[u32; 2]>,
    /// Le coin de la première vue dans le rendu : tant qu'il ne bouge pas, une place dans
    /// l'image reste la même.
    pub ancre: [i32; 2],
    vues: Vec<Rect>,
    derniere: Rect,
    trous: Vec<Rect>,
    direction: Option<(i32, i32)>,
    refusee: Option<(Rect, Rect)>,
    apercu: [f32; 2],
    tuiles: Vec<(Rect, egui::TextureHandle)>,
    /// La dernière vue reste à amener dans la partie visible.
    suivre: bool,
}

impl Carte {
    pub fn de(
        ctx: &egui::Context,
        p: &Planche,
        garder: bool,
        apercu: &ImageRvba,
        desaccord: Option<&Conflit>,
    ) -> Self {
        let b = if garder {
            p.bandes()
        } else {
            Bandes::default()
        };
        Self {
            taille: p.dimensions(garder),
            octets: p.octets(),
            entiere: p.complete(),
            limitee: p.limitee(),
            portion: p
                .portion_complete()
                .map(|v| [v.largeur + b.gauche, v.hauteur + b.haut + b.bas]),
            ancre: p.ancre(garder),
            vues: p
                .acquises()
                .into_iter()
                .map(|v| contenu(p, v, garder))
                .collect(),
            derniere: contenu(p, p.derniere(), garder),
            trous: p
                .trous()
                .into_iter()
                .map(|v| contenu(p, v, garder))
                .collect(),
            direction: p.direction(),
            refusee: desaccord.map(|c| {
                (
                    contenu(p, c.vue, garder),
                    rectangle(p.place(c.vue, c.zone, garder)),
                )
            }),
            apercu: [apercu.largeur() as f32, apercu.hauteur() as f32],
            tuiles: partage::charger(ctx, apercu),
            suivre: true,
        }
    }

    /// Les mégapixels de l'image entière.
    pub fn pixels(&self) -> u64 {
        u64::from(self.taille[0]) * u64::from(self.taille[1])
    }

    /// Dessine la carte ; `attend` : une vue mise de côté n'y est pas encore. Rend l'endroit visé
    /// par un clic, en fraction de l'image.
    pub fn dessiner(&mut self, ui: &mut Ui, attend: bool) -> Option<Vec2> {
        let j = apparence::jetons();
        let image = Rect::from_min_size(
            Pos2::ZERO,
            Vec2::new(self.taille[0] as f32, self.taille[1] as f32),
        );
        let total = self.refusee.map_or(image, |(v, _)| image.union(v));
        let large = ui.available_width();
        // Entière quand elle se lit ainsi ; sinon à une échelle où ses numéros tiennent.
        let entiere = (large / total.width())
            .min(HAUTEUR / total.height())
            .min(self.apercu[0] / image.width());
        let k = entiere.max((COTE_LISIBLE / total.size().min_elem()).min(1.));
        let suivre = std::mem::take(&mut self.suivre);
        let taille = total.size() * k;
        let vise = if taille.x > large + 0.5 || taille.y > HAUTEUR + 0.5 {
            egui::ScrollArea::both()
                .id_salt("carte-des-prises")
                .max_height(HAUTEUR)
                .animated(false)
                .show(ui, |ui| self.peindre(ui, total, k, suivre))
                .inner
        } else {
            self.peindre(ui, total, k, false)
        };
        let t = &tr().defilement;
        ui.label(format!("✓  {}", (t.acquises)(self.vues.len())));
        if self.refusee.is_some() {
            ui.colored_label(j.erreur, format!("!  {}", t.a_verifier));
        }
        match self.direction {
            Some((x, y)) => {
                let direction = (t.direction)(x, y);
                ui.horizontal_wrapped(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(12.), Sense::hover());
                    hachurer(ui.painter(), r, j.erreur);
                    ui.colored_label(j.erreur, format!("{} {direction}", t.trou));
                });
            }
            None if self.limitee => {
                ui.label(t.partie_gardee);
            }
            // « Rien ne manque » ferait oublier la vue qui attend.
            None if attend && self.refusee.is_none() => {
                ui.label(t.hors_de_l_image);
            }
            None => {
                ui.label(t.sans_trou);
            }
        }
        vise
    }

    fn peindre(&self, ui: &mut Ui, total: Rect, k: f32, suivre: bool) -> Option<Vec2> {
        let j = apparence::jetons();
        let (cadre, reponse) = ui.allocate_exact_size(total.size() * k, Sense::click_and_drag());
        let poser =
            |r: Rect| Rect::from_min_size(cadre.min + (r.min - total.min) * k, r.size() * k);
        let image = poser(Rect::from_min_size(
            Pos2::ZERO,
            Vec2::new(self.taille[0] as f32, self.taille[1] as f32),
        ));
        // Hors d'une portion gardée, les vues continuent : elles ne se dessinent pas.
        let peintre = ui.painter_at(if self.refusee.is_some() {
            cadre.expand(2.)
        } else {
            image.expand(2.)
        });
        let vu = |r: Rect| ui.is_rect_visible(r);
        peintre.rect_filled(image, 0., j.champ);
        let pas = image.size() / Vec2::from(self.apercu);
        for (r, texture) in &self.tuiles {
            let place = Rect::from_min_size(image.min + r.min.to_vec2() * pas, r.size() * pas);
            if vu(place) {
                peintre.image(
                    texture.id(),
                    place,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                    Color32::WHITE,
                );
            }
        }
        for trou in &self.trous {
            hachurer(
                &peintre,
                poser(*trou).intersect(peintre.clip_rect()),
                j.erreur,
            );
        }
        // Les étiquettes, de la plus récente à la plus ancienne : quand la place manque, ce
        // sont les anciennes qui s'effacent.
        let mut prises: Vec<Rect> = vec![];
        let mut etiqueter = |r: Rect, texte: String, fond: Color32, encre: Color32| {
            let galley = ui
                .painter()
                .layout_no_wrap(texte, FontId::proportional(11.), encre);
            let place = Rect::from_min_size(r.min, galley.size() + Vec2::new(8., 2.));
            if prises.iter().any(|a| a.intersects(place)) {
                return;
            }
            peintre.rect_filled(place, 2., fond);
            peintre.galley(place.min + Vec2::new(4., 1.), galley, encre);
            prises.push(place);
        };
        let accent = Color32::from_rgb(35, 149, 255);
        if let Some((v, _)) = self.refusee {
            let rang = self.vues.len() + 1;
            etiqueter(poser(v), format!("! {rang}"), j.erreur, j.chrome);
        }
        for (i, v) in self.vues.iter().enumerate().rev() {
            let r = poser(*v);
            if !vu(r.expand(30.)) {
                continue;
            }
            peintre.rect_stroke(
                r,
                0.,
                Stroke::new(1., accent.gamma_multiply(0.6)),
                StrokeKind::Inside,
            );
            etiqueter(
                r,
                format!("✓ {}", i + 1),
                Color32::from_rgb(20, 92, 168),
                Color32::WHITE,
            );
        }
        let trait_epais = |couleur| Stroke::new(2., couleur);
        let derniere = poser(self.derniere);
        peintre.rect_stroke(derniere, 0., trait_epais(accent), StrokeKind::Inside);
        if let Some((v, change)) = self.refusee {
            peintre.rect_stroke(poser(v), 0., trait_epais(j.erreur), StrokeKind::Inside);
            peintre.rect_stroke(
                poser(change).expand(3.),
                0.,
                trait_epais(j.erreur),
                StrokeKind::Outside,
            );
        }
        if suivre {
            let ou = self.refusee.map_or(derniere, |(_, change)| poser(change));
            ui.scroll_to_rect(ou, Some(egui::Align::Center));
        }
        let souris = reponse
            .interact_pointer_pos()
            .filter(|_| reponse.clicked() || reponse.dragged())?;
        Some((image.clamp(souris) - image.min) / image.size())
    }
}

/// Des traits obliques, à travers le rectangle seulement.
fn hachurer(peintre: &egui::Painter, r: Rect, couleur: Color32) {
    let p = peintre.with_clip_rect(r.intersect(peintre.clip_rect()));
    let mut x = r.left() - r.height();
    while x < r.right() {
        p.line_segment(
            [Pos2::new(x, r.bottom()), Pos2::new(x + r.height(), r.top())],
            Stroke::new(1., couleur.gamma_multiply(0.8)),
        );
        x += 7.;
    }
    p.rect_stroke(r, 0., Stroke::new(1., couleur), StrokeKind::Inside);
}
