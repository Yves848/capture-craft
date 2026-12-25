//! Un libellé changé dans l'écran laisse une consigne périmée. On montre l'ancien et le nouveau,
//! et l'auteur dit ce que devient chaque citation de l'ancien : le même mot peut aussi être un
//! verbe, sans rapport avec le bouton.
use super::*;
use ccraft_coeur::actualisation::{Renomme, citation};
use std::ops::Range;

/// Le rang d'un texte : 0 pour la consigne, puis celui de l'annotation, plus un.
type Rang = usize;

/// Les citations que l'auteur garde, comptées depuis le début de chaque texte tel qu'il était.
/// Réécrit à la main, le texte se relit en entier.
pub(super) type Gardes = BTreeMap<(Rang, String), (usize, String)>;

pub(super) fn texte(a: &Annotation) -> Option<&str> {
    match a {
        Annotation::Texte { texte, .. } => Some(texte),
        _ => None,
    }
}

fn citations(texte: &str, ancien: &str) -> Vec<Range<usize>> {
    let (mut v, mut debut) = (vec![], 0);
    while let Some(r) = citation(&texte[debut..], ancien) {
        v.push(debut + r.start..debut + r.end);
        debut += r.end;
    }
    v
}

/// Cité sans majuscule (« puis exporter »), le nouveau libellé s'écrit sans la sienne.
fn remplacer(texte: &str, place: &Range<usize>, nouveau: &str) -> String {
    let mut lettres = nouveau.chars();
    let nouveau = match lettres.next() {
        Some(l) if texte[place.start..].starts_with(char::is_lowercase) => {
            l.to_lowercase().chain(lettres).collect()
        }
        _ => nouveau.to_owned(),
    };
    format!("{}{nouveau}{}", &texte[..place.start], &texte[place.end..])
}

/// Un texte qui cite un ancien libellé, et la citation à décider ; aucune : toutes sont gardées.
struct Citant {
    rang: Rang,
    texte: String,
    place: Option<Range<usize>>,
}

impl Actualisation {
    fn citants(&self, ancien: &str) -> Vec<Citant> {
        let poses = self.apres.iter().flat_map(|b| &b.document.annotations);
        (std::iter::once(self.legende.as_deref()))
            .chain(poses.map(texte))
            .enumerate()
            .filter_map(|(rang, texte)| {
                let texte = texte?;
                let mut places = citations(texte, ancien);
                if places.is_empty() {
                    return None;
                }
                let gardees = match self.gardes.get(&(rang, ancien.to_owned())) {
                    Some((n, lu)) if lu == texte => *n,
                    _ => 0,
                };
                Some(Citant {
                    rang,
                    texte: texte.to_owned(),
                    place: (gardees < places.len()).then(|| places.swap_remove(gardees)),
                })
            })
            .collect()
    }

    /// Les libellés changés qu'un texte cite encore, et dont l'auteur n'a rien dit.
    pub(super) fn a_decider(&self) -> impl Iterator<Item = &Renomme> {
        (self.analyse.iter())
            .flat_map(|a| &a.renommes)
            .filter(|r| self.citants(&r.ancien).iter().any(|c| c.place.is_some()))
    }

    pub(super) fn libelles(&mut self, ui: &mut egui::Ui) {
        let t = &tr().actualisation;
        let j = crate::apparence::jetons();
        let renommes = (self.analyse.as_ref()).map_or(vec![], |a| a.renommes.clone());
        for r in &renommes {
            let citants = self.citants(&r.ancien);
            let attend = citants.iter().any(|c| c.place.is_some());
            let annonce = match &r.nouveau {
                Some(nouveau) => (t.libelle_change)(&r.ancien, nouveau),
                None => (t.libelle_perdu)(&r.ancien),
            };
            ui.colored_label(if attend { j.erreur } else { j.texte }, annonce);
            for c in citants {
                let cle = (c.rang, r.ancien.clone());
                ui.push_id(&cle, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        let Some(place) = &c.place else {
                            ui.label(&c.texte);
                            ui.label((t.libelle_garde)(&r.ancien));
                            if ui.button(t.revenir_au_choix).clicked() {
                                self.gardes.remove(&cle);
                            }
                            return;
                        };
                        ui.label(en_place(ui, &c.texte, place, j.lien));
                        if let Some(nouveau) = &r.nouveau
                            && ui.button((t.ecrire_libelle)(nouveau)).clicked()
                        {
                            let neuf = remplacer(&c.texte, place, nouveau);
                            self.ecrire(c.rang, neuf.clone());
                            // Les citations déjà gardées le restent dans le texte récrit.
                            if let Some(g) = self.gardes.get_mut(&cle) {
                                g.1 = neuf;
                            }
                        }
                        if ui.button((t.garder_libelle)(&r.ancien)).clicked() {
                            let g = self.gardes.entry(cle.clone()).or_default();
                            let deja = if g.1 == c.texte { g.0 } else { 0 };
                            *g = (deja + 1, c.texte.clone());
                        }
                    });
                });
            }
        }
        if !renommes.is_empty() {
            ui.separator();
        }
    }

    fn ecrire(&mut self, rang: Rang, neuf: String) {
        if rang == 0 {
            let Some(l) = &mut self.legende else { return };
            let ancienne = std::mem::replace(l, neuf.clone());
            let avant = match self.recrite.take() {
                Some([avant, apres]) if apres == ancienne => avant,
                _ => ancienne,
            };
            self.recrite = Some([avant, neuf]);
            return;
        }
        let annotation = (self.apres.as_ref())
            .and_then(|b| b.document.annotations.get(rang - 1))
            .cloned();
        if let Some(mut a) = annotation
            && let Annotation::Texte { texte, .. } = &mut a
        {
            *texte = neuf;
            self.rang = rang - 1;
            self.remplacer(a);
        }
    }
}

/// Le texte, avec la citation en cause mise en couleur : elle peut y être deux fois.
fn en_place(
    ui: &egui::Ui,
    texte: &str,
    place: &Range<usize>,
    couleur: egui::Color32,
) -> egui::text::LayoutJob {
    let police = egui::TextStyle::Body.resolve(ui.style());
    let mut job = egui::text::LayoutJob::default();
    for (bout, couleur) in [
        (&texte[..place.start], ui.visuals().text_color()),
        (&texte[place.clone()], couleur),
        (&texte[place.end..], ui.visuals().text_color()),
    ] {
        let mut format = egui::TextFormat::simple(police.clone(), couleur);
        format.valign = ui.text_valign();
        job.append(bout, 0., format);
    }
    job
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_citation_se_remplace_sans_toucher_aux_autres() {
        let texte = "Réexporter ? Clique sur Exporter, puis exporter.";
        let places = citations(texte, "Exporter");
        assert_eq!(places.len(), 2);
        assert_eq!(
            remplacer(texte, &places[0], "Envoyer"),
            "Réexporter ? Clique sur Envoyer, puis exporter."
        );
        assert_eq!(
            remplacer(texte, &places[1], "Envoyer"),
            "Réexporter ? Clique sur Exporter, puis envoyer."
        );
    }
}
