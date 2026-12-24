//! Ce que la nouvelle prise change aux formes de l'illustration. Chaque forme porte un état :
//! une forme disparue ne se confond ni avec un aplat qui n'a rien de reconnaissable, ni avec
//! une forme qu'on n'a pas cherchée.
use super::*;
use ccraft_coeur::actualisation::{Etat, FormeSuivie};

const ETATS: [Etat; 6] = [
    Etat::EnPlace,
    Etat::Deplacee,
    Etat::Ambigue,
    Etat::Manquante,
    Etat::SansIndice,
    Etat::NonCherchee,
];

fn centre(r: RectPx) -> Point {
    Point::new(
        r.x as f32 + r.largeur as f32 / 2.,
        r.y as f32 + r.hauteur as f32 / 2.,
    )
}

impl Actualisation {
    pub(super) fn formes(&mut self, ui: &mut egui::Ui) {
        self.montree = None;
        if self.masque_en_attente() {
            return;
        }
        let Some(b) = self.apres.as_mut() else { return };
        let Some(i) = &mut b.document.illustration else {
            return;
        };
        let t = &tr().illustration;
        let a = &tr().actualisation;
        let j = crate::apparence::jetons();
        let suivi = self.analyse.as_ref().map(|a| &a.suivi);
        if let Some(s) = suivi {
            ui.horizontal_wrapped(|ui| {
                ui.strong(format!("{} · {}", t.objets, s.formes.len()));
                for (etat, nom) in ETATS.into_iter().zip(a.bilan_formes) {
                    let n = s.combien(etat);
                    if n == 0 {
                        continue;
                    }
                    let texte = format!("{nom} · {n}");
                    if matches!(etat, Etat::EnPlace | Etat::Deplacee) {
                        ui.label(texte);
                    } else {
                        ui.colored_label(j.erreur, texte);
                    }
                }
            });
            for (etat, aide) in [
                (Etat::SansIndice, a.forme_sans_indice),
                (Etat::NonCherchee, a.forme_non_cherchee),
            ] {
                if s.combien(etat) > 0 {
                    ui.label(aide);
                }
            }
        }
        if !self.usages.is_empty() {
            ui.label(format!("{} {}", a.usages, self.usages.join(", ")));
        }
        let anciennes = self.avant.document.illustration.as_ref();
        let mut change = false;
        let mut montree = None;
        ui.collapsing(t.trouver, |ui| {
            ui.label(t.alerte);
            for o in &mut i.objets {
                let forme: Option<&FormeSuivie> =
                    suivi.and_then(|s| s.formes.iter().find(|f| f.id == o.id));
                let ligne = ui.horizontal_wrapped(|ui| {
                    ui.strong(format!("{} · {}", t.objets, o.id));
                    let Some(f) = forme else { return };
                    let rang = ETATS.iter().position(|e| *e == f.etat).unwrap_or_default();
                    ui.label(a.etats_formes[rang]);
                    if f.etat == Etat::EnPlace {
                        return;
                    }
                    for p in &f.points {
                        if ui
                            .button(format!("{} ({:.0}, {:.0})", t.proposition, p.x, p.y))
                            .clicked()
                        {
                            let r = &mut o.cadre;
                            r.x = ((p.x - r.largeur as f32 / 2.).round() as u32)
                                .min(b.document.origine.largeur.saturating_sub(r.largeur));
                            r.y = ((p.y - r.hauteur as f32 / 2.).round() as u32)
                                .min(b.document.origine.hauteur.saturating_sub(r.hauteur));
                            o.a_revoir = true;
                            change = true;
                        }
                    }
                });
                let mut confirme = !o.a_revoir;
                let coche = ui.checkbox(&mut confirme, t.verifier);
                if coche.changed() {
                    o.a_revoir = !confirme;
                }
                if ui.rect_contains_pointer(ligne.response.rect.union(coche.rect)) {
                    let avant = anciennes
                        .and_then(|i| i.objets.iter().find(|a| a.id == o.id))
                        .map(|a| centre(a.cadre));
                    montree = Some([avant, Some(centre(o.cadre))]);
                }
            }
        });
        let apparues = suivi.map_or(&[][..], |s| &s.apparues);
        if !apparues.is_empty() {
            ui.collapsing(format!("{} · {}", a.apparues, apparues.len()), |ui| {
                ui.label(a.apparues_aide);
                for r in apparues {
                    let ligne = ui.label(format!(
                        "({}, {}) · {} × {}",
                        r.x, r.y, r.largeur, r.hauteur
                    ));
                    if ligne.hovered() {
                        montree = Some([None, Some(centre(*r))]);
                    }
                }
            });
        }
        self.montree = montree;
        if change {
            self.vues[1] = Vue::default();
        }
    }
}
