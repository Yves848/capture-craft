use super::*;
use crate::{
    apparence,
    appli::partage,
    composants,
    modele::{Edition, Motif, Reglages},
};
use ccraft_coeur::{Point, RectPx, SortieDeLImage};
use egui::{Color32, Pos2, Rect, Sense, StrokeKind, Vec2, vec2};

impl Atelier {
    pub(super) fn tracer(&mut self, outil: Outil, de: Point, vers: Point) {
        let mut p = (*self.projet.pieces[self.projet.active].prise).clone();
        let mut edition = Edition::nouvelle(p.document);
        let r = Reglages {
            motif: Motif::Aplat,
            ..Default::default()
        };
        let change = if outil == Outil::Rogner {
            let x = de.x.min(vers.x).floor() as u32;
            let y = de.y.min(vers.y).floor() as u32;
            let largeur = de.x.max(vers.x).ceil() as u32 - x;
            let hauteur = de.y.max(vers.y).ceil() as u32 - y;
            largeur > 0
                && hauteur > 0
                && edition.rogner(Some(RectPx {
                    x,
                    y,
                    largeur,
                    hauteur,
                }))
        } else {
            edition.appuyer_avec(outil, de, 4., &r, false);
            edition.glisser(vers);
            edition.relacher(&r)
        };
        if change {
            p.document = edition.document().clone();
            if p.document.valider().is_ok() {
                self.remplacer(p);
            } else {
                self.message = tr().montage.protection.into();
            }
        }
    }

    fn calculer(&mut self, ctx: &egui::Context, c: &Partage) -> Result<Apercu, String> {
        let (mut plan, mut image) = self.projet.rendu_avec(&mut self.rendus)?;
        if self.sortie {
            image = c.tampon(SortieDeLImage::Enregistrement).poser(&image)?;
            plan.largeur = image.largeur();
            plan.hauteur = image.hauteur();
        }
        Ok(Apercu {
            plan,
            tuiles: partage::charger(ctx, &image),
        })
    }

    pub(super) fn toile(&mut self, ui: &mut egui::Ui, c: &Partage) {
        if self.projet.pieces.is_empty() {
            let t = &tr().montage;
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() * 0.32);
                ui.heading(t.vide);
                ui.add_space(8.);
                ui.label(t.aide);
            });
            return;
        }
        if self.apercu.is_none() {
            match self.calculer(ui.ctx(), c) {
                Ok(a) => self.apercu = Some(a),
                Err(e) => {
                    ui.colored_label(apparence::jetons().erreur, e);
                    return;
                }
            }
        }
        let a = self.apercu.as_ref().unwrap();
        let plan = &a.plan;
        let taille = vec2(plan.largeur as f32, plan.hauteur as f32);
        let place = ui.available_size().max(Vec2::splat(1.));
        let k = if self.zoom {
            1.
        } else {
            (place.x / taille.x).min(place.y / taille.y).max(0.001)
        };
        let (fond, rep) = ui.allocate_exact_size(
            place.max(taille * k),
            if self.sortie {
                Sense::hover()
            } else {
                Sense::click_and_drag()
            },
        );
        let ppp = ui.ctx().pixels_per_point();
        let origine = composants::au_milieu(fond, taille * k, ppp).min;
        let peintre = ui.painter().with_clip_rect(fond.intersect(ui.clip_rect()));
        for (portion, texture) in &a.tuiles {
            peintre.image(
                texture.id(),
                Rect::from_min_size(origine + portion.min.to_vec2() * k, portion.size() * k),
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                Color32::WHITE,
            );
        }
        if self.sortie {
            return;
        }
        let zone = |r: RectPx| {
            Rect::from_min_size(
                origine + vec2(r.x as f32, r.y as f32) * k,
                vec2(r.largeur as f32, r.hauteur as f32) * k,
            )
        };
        let couleur = apparence::accent();
        let chercher = |p: Pos2| plan.cadres.iter().rposition(|r| zone(*r).contains(p));
        if rep.clicked()
            && let Some(i) = rep.interact_pointer_pos().and_then(chercher)
        {
            self.projet.active = i;
        }
        if rep.drag_started() {
            self.depart = ui
                .input(|i| i.pointer.press_origin())
                .filter(|p| chercher(*p).is_some());
            if let Some(i) = self.depart.and_then(chercher) {
                self.projet.active = i;
            }
        }
        let indice = self.projet.active;
        let rect = zone(plan.images[indice]);
        let contour = (2., couleur);
        peintre.rect_stroke(rect.expand(2.), 1., contour, StrokeKind::Outside);
        let Some(de) = self.depart else {
            return;
        };
        let Some(fin) = rep
            .interact_pointer_pos()
            .or_else(|| ui.input(|i| i.pointer.latest_pos()))
        else {
            return;
        };
        let fini = rep.drag_stopped();
        if fini {
            self.depart = None;
        }
        if let Some(outil) = self.outil {
            if !rect.contains(de) {
                return;
            }
            let vers = rect.clamp(fin);
            if matches!(outil, Outil::Fleche | Outil::Selection | Outil::Ligne) {
                peintre.line_segment([de, vers], contour);
            } else {
                peintre.rect_stroke(
                    Rect::from_two_pos(de, vers),
                    0.,
                    contour,
                    StrokeKind::Inside,
                );
            }
            if fini {
                let z = self.projet.pieces[indice].prise.document.zone_gardee();
                let point = |p: Pos2| {
                    Point::new(
                        z.x as f32 + (p.x - rect.left()) * z.largeur as f32 / rect.width(),
                        z.y as f32 + (p.y - rect.top()) * z.hauteur as f32 / rect.height(),
                    )
                };
                self.tracer(outil, point(de), point(vers));
            }
        } else if self.projet.mode == Disposition::Libre {
            let r = plan.cadres[indice];
            let brut = vec2(r.x as f32, r.y as f32) + (fin - de) / k;
            let pos = [brut.x.round() as u32, brut.y.round() as u32];
            let (mut pos, guides) = if ui.input(|i| i.modifiers.alt) {
                (pos, [None; 2])
            } else {
                plan.aligner(indice, pos, (7. / k).ceil() as u32)
            };
            for v in &mut pos {
                *v = (*v).max(self.projet.espace);
            }
            if let Some(x) = guides[0] {
                peintre.vline(origine.x + x as f32 * k, fond.y_range(), (1., couleur));
            }
            if let Some(y) = guides[1] {
                peintre.hline(fond.x_range(), origine.y + y as f32 * k, (1., couleur));
            }
            let delta = vec2(pos[0] as f32 - r.x as f32, pos[1] as f32 - r.y as f32) * k;
            peintre.rect_stroke(zone(r).translate(delta), 0., contour, StrokeKind::Inside);
            if fini {
                self.modifier(|e| e.pieces[indice].style.position = pos.map(|v| v - e.espace));
            }
        }
    }
}
