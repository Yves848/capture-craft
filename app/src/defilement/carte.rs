//! La carte des prises, et le désaccord d'une vue refusée. Un numéro et un signe disent ce
//! qu'une couleur seule laisserait deviner ; ce qui manque est hachuré, et nommé en texte.
use super::*;
use eframe::egui::{FontId, Pos2, Response, Sense, Ui};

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

/// Dessine la carte. Rend la place de l'aperçu, qui se clique, et la réponse au clic.
pub(super) fn dessiner(
    ui: &mut Ui,
    p: &Planche,
    garder: bool,
    texture: &egui::TextureHandle,
    desaccord: Option<&Conflit>,
) -> (Rect, Response) {
    let t = &tr().defilement;
    let j = apparence::jetons();
    let [w, h] = p.dimensions(garder).map(|n| n as f32);
    let refusee = desaccord.map(|c| {
        (
            contenu(p, c.vue, garder),
            rectangle(p.place(c.vue, c.zone, garder)),
        )
    });
    let apercu = Rect::from_min_size(Pos2::ZERO, Vec2::new(w, h));
    let total = refusee.map_or(apercu, |(v, _)| apercu.union(v));
    let k = (ui.available_width() / total.width())
        .min(260. / total.height())
        .min(texture.size_vec2().x / w);
    let (cadre, reponse) = ui.allocate_exact_size(total.size() * k, Sense::click_and_drag());
    let poser = |r: Rect| Rect::from_min_size(cadre.min + (r.min - total.min) * k, r.size() * k);
    let peintre = ui.painter_at(cadre.expand(2.));
    let image = poser(apercu);
    peintre.rect_filled(image, 0., j.champ);
    peintre.image(
        texture.id(),
        image,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
        Color32::WHITE,
    );
    let trous = p.trous();
    for trou in &trous {
        let r = poser(contenu(p, *trou, garder));
        hachurer(&peintre, r, j.erreur);
    }
    // Les étiquettes, de la plus récente à la plus ancienne : quand la place manque, ce sont
    // les anciennes qui s'effacent.
    let vues = p.acquises();
    let derniere = contenu(p, p.derniere(), garder);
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
    if let Some((v, _)) = refusee {
        etiqueter(
            poser(v),
            format!("! {}", vues.len() + 1),
            j.erreur,
            j.chrome,
        );
    }
    for (i, v) in vues.iter().enumerate().rev() {
        let r = poser(contenu(p, *v, garder));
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
    peintre.rect_stroke(poser(derniere), 0., trait_epais(accent), StrokeKind::Inside);
    if let Some((v, change)) = refusee {
        peintre.rect_stroke(poser(v), 0., trait_epais(j.erreur), StrokeKind::Inside);
        peintre.rect_stroke(
            poser(change).expand(3.),
            0.,
            trait_epais(j.erreur),
            StrokeKind::Outside,
        );
    }
    ui.label(format!("✓  {}", (t.acquises)(vues.len())));
    if refusee.is_some() {
        ui.colored_label(j.erreur, format!("!  {}", t.a_verifier));
    }
    match p.direction() {
        Some((x, y)) => {
            let direction = (t.direction)(x, y);
            ui.horizontal_wrapped(|ui| {
                let (r, _) = ui.allocate_exact_size(Vec2::splat(12.), Sense::hover());
                hachurer(ui.painter(), r, j.erreur);
                ui.colored_label(j.erreur, format!("{} {direction}", t.trou));
            });
        }
        None => {
            ui.label(t.sans_trou);
        }
    }
    (image, reponse)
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
