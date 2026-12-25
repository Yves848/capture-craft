use super::*;
use serde::{Deserialize, Serialize};
use std::io::Read;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Modele {
    version: u8,
    regles: Regles,
}
fn verifier(c: &Partage, generation: u64) -> Resultat<()> {
    if c.generation() != generation || c.profils().confidentiel() {
        return Err(tr().instant.confidentiel.into());
    }
    Ok(())
}
pub(super) fn nom(i: usize) -> String {
    format!("exemple-{:03}.png", i + 1)
}
impl Serie {
    pub(super) fn fichier(
        &mut self,
        c: &Partage,
        generation: u64,
        action: Action,
        p: &Path,
    ) -> Resultat<()> {
        verifier(c, generation)?;
        let t = &tr().instant;
        match action {
            Action::Charger => {
                let mut octets = vec![];
                std::fs::File::open(p)
                    .and_then(|f| f.take(4097).read_to_end(&mut octets))
                    .map_err(|_| t.format)?;
                let m: Modele = serde_json::from_slice(&octets).map_err(|_| t.format)?;
                if m.version != 1 || octets.len() > 4096 || m.regles.modes[6] != Mode::Aplat {
                    return Err(t.format.into());
                }
                self.politique.regles = m.regles;
                self.invalider();
                Ok(())
            }
            Action::Sauver => {
                let octets = serde_json::to_vec_pretty(&Modele {
                    version: 1,
                    regles: self.politique.regles,
                })
                .map_err(|_| t.format)?;
                crate::studio::disque::ecrire(p, &octets).map_err(|_| t.destination.into())
            }
            Action::Png => {
                self.autoriser(c, generation)?;
                let tampon = c.tampon(SortieDeLImage::Enregistrement);
                if tampon.alerte() {
                    return Err(tr().partage.verification_requise.into());
                }
                let mut images = vec![];
                for i in 0..self.vues.len() {
                    verifier(c, generation)?;
                    let image = tampon.poser(&self.image(i, false)?)?;
                    crate::appli::partage::verifier_sortie(c, None, &image)?;
                    images.push(ccraft_coeur::encoder_png(&image).map_err(|e| e.to_string())?)
                }
                verifier(c, generation)?;
                crate::recette::dossier_neuf(&p.join("exemples"), t.destination, |d| {
                    for (i, png) in images.iter().enumerate() {
                        crate::disque::ecrire(&d.join(nom(i)), png)?
                    }
                    verifier(c, generation).map_err(std::io::Error::other)
                })
            }
            _ => Err(t.format.into()),
        }
    }
    fn autoriser(&self, c: &Partage, generation: u64) -> Resultat<()> {
        verifier(c, generation)?;
        if !self.valide || !self.pret() {
            return Err(tr().partage.verification_requise.into());
        }
        Ok(())
    }
    pub(super) fn guide(&self, c: &Partage, generation: u64) -> Resultat<()> {
        self.autoriser(c, generation)?;
        let mut prises = vec![];
        for (i, v) in self.vues.iter().enumerate() {
            let image = self.image(i, false)?;
            prises.push((Prise::image(&image)?, v.legende.protege(&self.politique)));
        }
        let titre = self.titre.protege(&self.politique);
        let titre = if titre.trim().is_empty() {
            tr().exemple.titre.into()
        } else {
            format!("{} · {titre}", tr().exemple.titre)
        };
        verifier(c, generation)?;
        crate::mode_operatoire::enregistrer_presentation(c, titre, prises)
    }
    pub(super) fn film(&self, c: &Partage, generation: u64) -> Resultat<Atelier> {
        self.autoriser(c, generation)?;
        let mut f = Film::default();
        for (i, v) in self.vues.iter().enumerate() {
            let image = Arc::new(self.image(i, false)?);
            for &ms in &v.temps {
                f.ajouter_arc(ms, image.clone(), u64::MAX).map_err(erreur)?
            }
            if f.retirees() > 0 {
                return Err(tr().instant.limite.into());
            }
        }
        verifier(c, generation)?;
        let mut a = Atelier::nouveau(c);
        a.dimensions = Some(taille(
            &f.vues().front().ok_or(tr().instant.incomplet)?.image,
        ));
        let milieu = f.vues().len() / 2;
        a.remplacer(f, milieu);
        a.fin_demo = self.fin;
        a.onglet = Onglet::Demo;
        a.protege = true;
        Ok(a)
    }
}
