use super::*;
use crate::{appli::partage, studio::disque::ecrire};
use ccraft_coeur::{TEXTE_DU_MODE_OPERATOIRE, encoder_png, mode_operatoire};
use serde::{Deserialize, Serialize};
use std::io::Read;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Modele {
    version: u8,
    dimensions: [u32; 2],
    regle: Regle,
}
impl Atelier {
    pub(super) fn demander(&mut self, action: Sortie) {
        let t = &tr().instant;
        let mut d = match action {
            Sortie::Animation => {
                let ext = self.demo.extension();
                let mut d = Demande::enregistrer(tr().demo.exporter, &format!("demo.{ext}"), ext);
                d.filtre = Some((ext.into(), if ext == "gif" { &["gif"] } else { &["mp4"] }));
                d
            }
            Sortie::DossierDemo => Demande::dossier(tr().demo.lot),
            Sortie::Ticket => Demande::dossier(t.ticket),
            Sortie::Guide => Demande::dossier(t.guide),
            Sortie::Png => Demande::enregistrer(t.png, "instant.png", "png"),
            Sortie::Regle => Demande::enregistrer(t.enregistrer, "instant.json", "json"),
            Sortie::Ouvrir => Demande::ouvrir(t.charger, "json", &["json"]),
        };
        if action == Sortie::Regle {
            d.filtre = Some(("json".into(), &["json"]))
        }
        self.dialogue = Some(Dialogue::nouveau(d, action));
    }
    fn autoriser(&self, c: &Partage) -> Resultat<()> {
        if self.generation != c.generation() || c.profils().confidentiel() {
            return Err(tr().instant.confidentiel.into());
        }
        Ok(())
    }
    fn rendre(&self, c: &Partage, i: usize, sortie: SortieDeLImage) -> Resultat<ImageRvba> {
        self.autoriser(c)?;
        let vue = self.film.vues().get(i).ok_or(tr().instant.incomplet)?;
        let image = proteger(&vue.image, &self.regle.masques, None).map_err(erreur)?;
        let tampon = c.tampon(sortie);
        if tampon.alerte() {
            return Err(tr().partage.verification_requise.into());
        }
        let image = tampon.poser(&image)?;
        partage::verifier_sortie(c, None, &image)?;
        self.autoriser(c)?;
        Ok(image)
    }
    pub(super) fn copier(&self, ctx: &egui::Context, c: &Partage) -> Resultat<()> {
        let i = self.rendre(c, self.courant, SortieDeLImage::Copie)?;
        crate::plateforme::copier_image_en_memoire(ctx, &i)
    }
    pub(super) fn triplet(&self) -> Option<[usize; 3]> {
        let [Some(a), Some(b), Some(d)] = self.sequence else {
            return None;
        };
        (a < b && b < d && d < self.film.vues().len()).then_some([a, b, d])
    }
    pub(super) fn executer(&mut self, c: &Partage, choix: Sortie, f: &Path) -> Resultat<()> {
        let t = &tr().instant;
        self.autoriser(c)?;
        let exporter = |p: &Path, b: &[u8]| ecrire(p, b).map_err(|_| t.destination.to_owned());
        let dimensions = self.dimensions.ok_or(t.format)?;
        match choix {
            Sortie::Animation | Sortie::DossierDemo => {
                self.demo.ecrire(c, self.generation, choix, f)
            }
            Sortie::Regle => {
                self.regle.verifier(dimensions).map_err(erreur)?;
                let mut regle = self.regle.clone();
                if regle.critere != Critere::Texte {
                    regle.texte.clear()
                }
                let v = serde_json::to_vec_pretty(&Modele {
                    version: 1,
                    dimensions,
                    regle,
                })
                .map_err(|_| t.format)?;
                exporter(f, &v)
            }
            Sortie::Ouvrir => {
                let mut b = vec![];
                std::fs::File::open(f)
                    .and_then(|fd| fd.take(65537).read_to_end(&mut b))
                    .map_err(|_| t.format)?;
                if b.len() > 65536 {
                    return Err(t.format.into());
                }
                let m: Modele = serde_json::from_slice(&b).map_err(|_| t.format)?;
                if m.version != 1 || m.dimensions != dimensions {
                    return Err(t.format.into());
                }
                m.regle.verifier(dimensions).map_err(erreur)?;
                // Un préréglage ne lève jamais un masque déjà posé sur cette série.
                let mut r = m.regle;
                for z in &self.regle.masques {
                    if !r.masques.contains(z) {
                        r.masques.push(*z)
                    }
                }
                r.verifier(dimensions).map_err(erreur)?;
                self.regle = r;
                self.temoin = None;
                self.invalider();
                Ok(())
            }
            Sortie::Png => {
                let octets = self.png(c, self.courant)?;
                self.autoriser(c)?;
                exporter(f, &octets)
            }
            Sortie::Guide | Sortie::Ticket => {
                let indices = self.triplet().filter(|_| self.valide).ok_or(t.incomplet)?;
                let mut images = vec![];
                let mut legendes = vec![];
                for (i, label) in indices.into_iter().zip([t.avant, t.incident, t.apres]) {
                    let etat = &self.film.vues()[i];
                    images.push(self.png(c, i)?);
                    legendes.push(format!("{} · {}–{} ms", label, etat.debut(), etat.fin()));
                }
                let ticket = choix == Sortie::Ticket;
                let mut g = mode_operatoire(t.sequence, t.etape, &legendes);
                let nom = if ticket {
                    "ticket.md"
                } else {
                    TEXTE_DU_MODE_OPERATOIRE
                };
                if ticket {
                    let [a, b, d] = indices;
                    let vues = self.film.vues();
                    let mut r = self.regle.clone();
                    r.zone = None;
                    let entree = r.ecart(&vues[a].image, &vues[b].image).map_err(erreur)?;
                    let sortie = r.ecart(&vues[b].image, &vues[d].image).map_err(erreur)?;
                    let duree = vues[b].fin() - vues[b].debut();
                    g.texte.push('\n');
                    g.texte
                        .push_str(&format!("{} · {}", t.constate, (t.seconde)(duree)));
                    g.texte.push_str("\n\n");
                    for (nom, e) in [(t.incident, entree), (t.apres, sortie)] {
                        g.texte.push_str(&format!(
                            "- {nom} · {} · {} / {}\n",
                            t.pixels, e.pixels, e.total
                        ));
                    }
                }
                let dossier = f.join(if ticket {
                    "ticket-instant"
                } else {
                    "guide-instant"
                });
                self.autoriser(c)?;
                crate::recette::dossier_neuf(&dossier, t.destination, |p| {
                    for (nom, png) in g.images.iter().zip(images) {
                        crate::disque::ecrire(&p.join(nom), &png)?;
                    }
                    crate::disque::ecrire(&p.join(nom), g.texte.as_bytes())?;
                    self.autoriser(c).map_err(std::io::Error::other)
                })
            }
        }
    }
    fn png(&self, c: &Partage, i: usize) -> Resultat<Vec<u8>> {
        let image = self.rendre(c, i, SortieDeLImage::Enregistrement)?;
        encoder_png(&image).map_err(|e| e.to_string())
    }
}
