//! Bandeau flottant de la sélection, commun aux moniteurs. Les textures d’aperçu
//! sont des réductions des seuls extraits, invalidées dès que la sélection change.
use super::*;
use crate::apparence::Jetons;
use composition::{Alignement, Disposition};
use egui::{RichText, Sense};
use flottant::{Bouton, Principal};
use std::path::Path;

pub(super) struct Apercu {
    taille: [u32; 2],
    image: egui::TextureHandle,
}

fn miniature(ui: &egui::Ui, tex: &egui::TextureHandle, place: Rect) {
    let image = tex.size_vec2();
    let taille = image * (place.width() / image.x).min(place.height() / image.y);
    let cadre = Rect::from_center_size(place.center(), taille);
    ui.painter().image(
        tex.id(),
        cadre,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
        Color32::WHITE,
    );
}

impl Session {
    pub(super) fn ouvrir(&mut self, volet: Volet) {
        self.message = None;
        self.masque = false;
        self.volet = if self.volet == volet {
            Volet::Aucun
        } else {
            volet
        };
        if self.volet == Volet::Modeles {
            match fichiers::dossier().and_then(|d| fichiers::liste(&d)) {
                Ok(liste) => self.modeles = liste,
                Err(e) => self.message = Some(Err(e)),
            }
        }
        if self.volet == Volet::Export && self.dossier.is_empty() {
            self.dossier = dirs::picture_dir()
                .filter(|d| d.is_dir())
                .or_else(dirs::home_dir)
                .map(|d| d.display().to_string())
                .unwrap_or_default();
            self.prefixe = chrono::Local::now()
                .format("capture-%Y%m%d-%H%M%S")
                .to_string();
        }
    }

    fn actualiser(&mut self, ctx: &egui::Context) {
        if self.apercu.is_some() || self.choix.montage.zones.is_empty() {
            return;
        }
        let sources = ecrans(&self.sources);
        let montage = &self.choix.montage;
        for &z in &montage.zones {
            if self.vignettes.iter().any(|(zone, _)| *zone == z) {
                continue;
            }
            let piece = Montage {
                zones: vec![z],
                ..Default::default()
            };
            if let Ok(im) = piece.plan(&sources).and_then(|p| p.rendre(Some([144, 88]))) {
                self.vignettes.push((z, texture(ctx, "zone", &im)));
            }
        }
        match montage.plan(&sources).and_then(|plan| {
            let im = plan.rendre(Some([1100, 440]))?;
            Ok(Apercu {
                taille: plan.taille,
                image: texture(ctx, "multizone", &im),
            })
        }) {
            Ok(apercu) => self.apercu = Some(apercu),
            Err(e) => self.message = Some(Err(refus(e))),
        }
    }

    fn bandeau(&mut self, ui: &mut egui::Ui) {
        let j = Jetons::NUIT;
        let t = &tr().multizone;
        let mut destination = None;
        let n = self.choix.montage.zones.len();
        egui::ScrollArea::horizontal()
            .id_salt("ordre-zones")
            .max_height(66.)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (i, z) in self.choix.montage.zones.iter().enumerate() {
                        let (cadre, reponse) =
                            ui.allocate_exact_size(Vec2::new(90., 52.), Sense::click_and_drag());
                        if reponse.clicked() {
                            self.choix.active = i;
                        }
                        if reponse.drag_started() {
                            self.glissee = Some(i);
                        }
                        let cible = self.glissee.is_some() && reponse.contains_pointer();
                        if cible && ui.input(|a| a.pointer.primary_released()) {
                            destination = Some(i);
                        }
                        let actif = i == self.choix.active;
                        let p = ui.painter();
                        p.rect_filled(cadre, 6., j.toile);
                        if let Some((_, tex)) = self.vignettes.iter().find(|(zone, _)| zone == z) {
                            miniature(ui, tex, cadre.shrink(4.));
                        }
                        if actif || cible || reponse.hovered() || reponse.has_focus() {
                            p.rect_stroke(
                                cadre,
                                6.,
                                Stroke::new(2., if cible { j.reussite } else { j.bord_du_choisi }),
                                StrokeKind::Inside,
                            );
                        }
                        let centre = cadre.left_top() + Vec2::splat(12.);
                        p.circle_filled(centre, 10., if actif { j.choisi } else { j.chrome });
                        p.text(
                            centre,
                            Align2::CENTER_CENTER,
                            (i + 1).to_string(),
                            apparence::gras(12.),
                            j.texte,
                        );
                        reponse
                            .on_hover_cursor(CursorIcon::Grab)
                            .on_hover_text(t.ordre);
                    }
                });
            });
        if let (Some(de), Some(a)) = (self.glissee, destination) {
            self.classer(de, a);
        }
        if ui.input(|i| i.pointer.primary_released()) {
            self.glissee = None;
        }
        let a = self.choix.active;
        if let Some(z) = self.choix.montage.zones.get(a).copied() {
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("{} / {}", a + 1, n));
                ui.label(format!("{} × {} px", z.rect.largeur, z.rect.hauteur));
                ui.label(format!("{} {}", tr().selection.ecran, z.ecran + 1));
                if ui
                    .add_enabled(a > 0, egui::Button::new(t.deplacer))
                    .clicked()
                {
                    self.classer(a, a - 1);
                }
                if ui
                    .add_enabled(a + 1 < n, egui::Button::new(t.reculer))
                    .clicked()
                {
                    self.classer(a, a + 1);
                }
            });
        }
    }

    fn disposition(&mut self, ui: &mut egui::Ui) {
        let t = &tr().multizone;
        let avant = self.choix.clone();
        let m = &mut self.choix.montage;
        ui.horizontal_wrapped(|ui| {
            for (d, nom) in [
                Disposition::Colonne,
                Disposition::Ligne,
                Disposition::Grille,
                Disposition::Positions,
            ]
            .into_iter()
            .zip(t.dispositions)
            {
                ui.selectable_value(&mut m.disposition, d, nom);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.label(t.marge);
            ui.add(
                egui::DragValue::new(&mut m.marge)
                    .range(0..=256)
                    .suffix(" px"),
            );
            if m.disposition != Disposition::Positions {
                ui.label(t.espace);
                ui.add(
                    egui::DragValue::new(&mut m.espace)
                        .range(0..=256)
                        .suffix(" px"),
                );
                for (a, nom) in [Alignement::Debut, Alignement::Centre, Alignement::Fin]
                    .into_iter()
                    .zip(t.alignements)
                {
                    ui.selectable_value(&mut m.alignement, a, nom);
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            let mut transparent = m.fond.is_none();
            if ui.checkbox(&mut transparent, t.transparent).changed() {
                m.fond = (!transparent).then_some([255; 3]);
            }
            if let Some(rgb) = &mut m.fond {
                ui.color_edit_button_srgb(rgb);
            }
            ui.checkbox(&mut m.numeros, t.numeros);
        });
        self.memoriser(avant);
    }

    fn modeles(&mut self, ui: &mut egui::Ui) {
        let t = &tr().multizone;
        ui.label(t.modeles_aide);
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.nom)
                    .id_salt("nom-du-modele")
                    .hint_text(t.nom)
                    .char_limit(60)
                    .desired_width(200.),
            );
            if ui
                .add_enabled(
                    !self.nom.trim().is_empty() && !self.choix.montage.zones.is_empty(),
                    egui::Button::new(t.enregistrer),
                )
                .clicked()
            {
                let resultat = fichiers::dossier().and_then(|d| {
                    fichiers::sauver(&d, self.nom.trim(), &self.choix.montage, &self.sources)?;
                    self.modeles = fichiers::liste(&d)?;
                    Ok(t.enregistre.to_owned())
                });
                self.message = Some(resultat);
            }
        });
        let mut demande = None;
        egui::ScrollArea::vertical()
            .id_salt("liste-modeles")
            .max_height(104.)
            .show(ui, |ui| {
                for nom in &self.modeles {
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(t.rappeler).clicked() {
                            demande = Some(nom.clone());
                        }
                        ui.label(nom);
                    });
                }
            });
        if let Some(nom) = demande {
            match fichiers::dossier().and_then(|d| fichiers::charger(&d, &nom, &self.sources)) {
                Ok(modele) => self.charger(modele),
                Err(e) => self.message = Some(Err(e)),
            }
        }
    }

    fn exporter(&mut self, ui: &mut egui::Ui) {
        let t = &tr().multizone;
        if self.controle {
            return;
        }
        ui.label(t.export_aide);
        ui.label(t.dossier);
        ui.add(
            egui::TextEdit::singleline(&mut self.dossier)
                .id_salt("dossier-des-zones")
                .desired_width(f32::INFINITY),
        );
        ui.horizontal_wrapped(|ui| {
            ui.label(t.base);
            ui.add(
                egui::TextEdit::singleline(&mut self.prefixe)
                    .id_salt("prefixe-des-zones")
                    .char_limit(60)
                    .desired_width(240.),
            );
            ui.label(egui::RichText::new(format!("{}-01.png", self.prefixe.trim())).small());
        });
        if self.a_revoir() {
            if ui.button(t.revoir).clicked() {
                self.ouvrir(Volet::Apercu);
            }
        } else if crate::composants::bouton_principal(
            ui,
            Some(Icone::Exporter),
            t.fichiers,
            !self.choix.montage.zones.is_empty(),
            None,
            None,
        )
        .clicked()
        {
            let Some(tampon) = &self.tampon else {
                self.message = Some(Err(tr().partage.impossible.into()));
                return;
            };
            self.message = Some(
                fichiers::exporter(
                    Path::new(&self.dossier),
                    self.prefixe.trim(),
                    &self.choix.montage,
                    &self.sources,
                    tampon,
                )
                .map(|()| format!("{} · {}", t.ecrit, self.dossier)),
            );
        }
    }

    fn contenu(&mut self, ui: &mut egui::Ui, indice: usize) -> Option<bool> {
        let t = &tr().multizone;
        let j = Jetons::NUIT;
        let mut sortie = None;
        let n = self.choix.montage.zones.len();
        let cible = self.cible.unwrap_or(indice);
        ui.spacing_mut().item_spacing = Vec2::new(7., 6.);
        // Les libellés choisis restent blancs sur leur fond d’accent.
        ui.visuals_mut().selection.stroke = Stroke::new(1., j.texte);
        ui.horizontal_wrapped(|ui| {
            ui.strong((t.compte)(n));
            for (icone, nom, k, permis, choisi) in [
                (Icone::Plus, t.ajouter, "N", n < MAX_ZONES, false),
                (Icone::Aimant, t.aimant, "A", true, self.aimant),
                (
                    Icone::Annuler,
                    t.annuler,
                    "",
                    !self.historique.is_empty(),
                    false,
                ),
                (Icone::Supprimer, t.supprimer, "", n > 0, false),
                (
                    Icone::Ecran,
                    t.changer,
                    "E",
                    self.sources.len() > 1,
                    self.cible.is_some(),
                ),
            ] {
                if icone == Icone::Ecran && !permis {
                    continue;
                }
                let mut b = Bouton::new(icone, nom);
                b.raccourci = (!k.is_empty()).then_some(k);
                b.choisi = choisi;
                b.permis = permis;
                if b.montrer(ui).clicked() {
                    match icone {
                        Icone::Plus => self.centrer(cible),
                        Icone::Aimant => self.aimant = !self.aimant,
                        Icone::Annuler => self.annuler(),
                        Icone::Supprimer => self.retirer(),
                        Icone::Ecran => self.cible = Some((cible + 1) % self.sources.len()),
                        _ => {}
                    }
                }
            }
            if self.sources.len() > 1 {
                ui.label(format!("{} {}", tr().selection.ecran, cible + 1));
            }
            if ui.button(t.masquer).clicked() {
                self.masque = true;
            }
        });
        if n == 0 {
            ui.label(t.aide);
        }
        self.actualiser(ui.ctx());
        if !self.choix.montage.zones.is_empty() {
            self.bandeau(ui);
        }
        ui.horizontal_wrapped(|ui| {
            for (v, nom) in [
                (Volet::Disposition, t.reglages),
                (Volet::Apercu, t.apercu),
                (Volet::Modeles, t.modeles),
                (Volet::Export, t.export),
            ] {
                if self.retour.is_some() && v == Volet::Export {
                    continue;
                }
                if ui.selectable_label(v == self.volet, nom).clicked() {
                    self.ouvrir(v);
                }
            }
        });
        match self.volet {
            Volet::Disposition => self.disposition(ui),
            Volet::Modeles => self.modeles(ui),
            Volet::Export => self.exporter(ui),
            _ => {}
        }
        self.actualiser(ui.ctx());
        if let Some(a) = &self.apercu
            && matches!(self.volet, Volet::Disposition | Volet::Apercu)
        {
            let h = if self.volet == Volet::Apercu {
                if self.choix.modele { 144. } else { 182. }
            } else {
                98.
            };
            let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
            ui.painter().rect_filled(r, 6., j.toile);
            miniature(ui, &a.image, r.shrink(6.));
            if self.choix.modele && self.volet == Volet::Apercu {
                ui.label(t.ajuster);
                if ui.checkbox(&mut self.verifie, t.confirmer).changed() {
                    self.message = None;
                }
            }
        }
        if let Some(msg) = &self.message {
            match msg {
                Ok(s) => ui.colored_label(j.reussite, s),
                Err(s) => ui.colored_label(j.erreur, s),
            };
        }
        if self.controle && self.retour.is_none() {
            ui.label(t.protege);
        }
        if self.volet == Volet::Export && !self.controle {
            // Le bouton plein du volet export est la seule action principale.
            return sortie;
        }
        if self.choix.montage.zones.is_empty() {
            ui.label(RichText::new(t.clavier).small().color(j.texte_second));
        } else {
            ui.horizontal_wrapped(|ui| {
                if let Some(a) = &self.apercu {
                    if self.volet == Volet::Aucun {
                        let (r, clic) = ui.allocate_exact_size(Vec2::new(58., 34.), Sense::click());
                        ui.painter().rect_filled(r, 5., j.toile);
                        miniature(ui, &a.image, r.shrink(2.));
                        if clic.on_hover_text(t.apercu).clicked() {
                            self.volet = Volet::Apercu;
                        }
                    }
                    let [w, h] = a.taille;
                    ui.label(format!("{w} × {h} px"));
                }
                if !self.controle
                    && !self.a_revoir()
                    && ui
                        .add_enabled(self.apercu.is_some(), egui::Button::new(t.seul))
                        .clicked()
                {
                    sortie = Some(true);
                }
                let mut b = Bouton::new(
                    if self.controle {
                        Icone::Coche
                    } else {
                        Icone::Copier
                    },
                    if self.a_revoir() {
                        t.revoir
                    } else if let Some(retour) = self.retour {
                        retour
                    } else if self.controle {
                        t.controle
                    } else {
                        t.copier
                    },
                );
                b.principal = Principal::Ecrit;
                b.permis = self.apercu.is_some();
                if b.montrer(ui).clicked() {
                    sortie = Some(false);
                }
            });
        }
        sortie
    }

    pub(super) fn panneau(
        &mut self,
        ctx: &egui::Context,
        indice: usize,
        cadre: Rect,
    ) -> (Rect, Option<bool>) {
        let largeur = (cadre.width() - 52.).clamp(170., 560.);
        let zone = egui::Area::new(egui::Id::unique(("multizone", indice)))
            .order(egui::Order::Foreground)
            .movable(false)
            .anchor(Align2::CENTER_BOTTOM, Vec2::new(0., -16.))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Jetons::NUIT.fenetre)
                    .corner_radius(flottant::ARRONDI_DU_PANNEAU)
                    .stroke(Stroke::new(1., Jetons::NUIT.bord))
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.set_width(largeur);
                        let hauteur = (cadre.height() - 162.).max(90.);
                        egui::ScrollArea::vertical()
                            .min_scrolled_height(hauteur)
                            .max_height(hauteur)
                            .auto_shrink([false, true])
                            .show(ui, |ui| self.contenu(ui, indice))
                            .inner
                    })
                    .inner
            });
        (zone.response.rect, zone.inner)
    }
}
