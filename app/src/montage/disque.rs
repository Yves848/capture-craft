//! Un fichier de travail autonome. Aucun chemin contenu dans un projet n'est
//! résolu à l'ouverture. Les PNG de diffusion n'empruntent jamais ce format.
use super::*;
use crate::{
    appli::partage,
    comparaison,
    plateforme::{self, DuPressePapiers},
};
use ccraft_coeur::{Document, SortieDeLImage, encoder_png};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
};

const SIGNATURE: &[u8] = b"ccraft-montage\x01";
const LIMITE: usize = 256 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Projet {
    nom: String,
    active: usize,
    mode: Disposition,
    espace: u32,
    pieces: Vec<Element>,
    tailles: Vec<usize>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Element {
    legende: String,
    style: Style,
    prises: Vec<Source>,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Source {
    doc: String,
    image: usize,
    zone: Option<DerniereZone>,
    fenetre: Option<(String, String)>,
}

fn invalide() -> String {
    tr().montage.invalide.into()
}
fn io(e: std::io::Error) -> String {
    e.to_string()
}

fn creer(chemin: &Path, octets: &[u8]) -> Result<(), String> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut f = options.open(chemin).map_err(io)?;
    if let Err(e) = f.write_all(octets).and_then(|_| crate::disque::forcer(&f)) {
        drop(f);
        let _ = fs::remove_file(chemin);
        return Err(io(e));
    }
    Ok(())
}

impl Etat {
    fn encoder(&self) -> Result<Vec<u8>, String> {
        if self.pieces.is_empty() || self.nom.trim().is_empty() {
            return Err(invalide());
        }
        let mut images: Vec<&Arc<Vec<u8>>> = Vec::new();
        let mut pieces = Vec::new();
        for p in &self.pieces {
            let mut prises = Vec::new();
            for v in std::iter::once(&p.prise).chain(&p.versions) {
                if v.prive {
                    return Err(tr().montage.prive.into());
                }
                let image = images
                    .iter()
                    .position(|png| Arc::ptr_eq(png, &v.png))
                    .unwrap_or_else(|| {
                        images.push(&v.png);
                        images.len() - 1
                    });
                prises.push(Source {
                    doc: v.document.ecrire(),
                    image,
                    zone: v.zone.clone(),
                    fenetre: v.zone.as_ref().and_then(|z| z.fenetre.clone()),
                });
            }
            pieces.push(Element {
                legende: p.legende.clone(),
                style: p.style,
                prises,
            });
        }
        let projet = Projet {
            nom: self.nom.clone(),
            active: self.active,
            mode: self.mode,
            espace: self.espace,
            pieces,
            tailles: images.iter().map(|p| p.len()).collect(),
        };
        let entete = serde_json::to_vec(&projet).map_err(|_| invalide())?;
        let longueur = SIGNATURE.len() + 4 + entete.len() + projet.tailles.iter().sum::<usize>();
        if longueur > LIMITE {
            return Err(tr().montage.limite.into());
        }
        let mut resultat = Vec::with_capacity(longueur);
        resultat.extend_from_slice(SIGNATURE);
        resultat.extend_from_slice(&(entete.len() as u32).to_le_bytes());
        resultat.extend_from_slice(&entete);
        for png in images {
            resultat.extend_from_slice(png);
        }
        Ok(resultat)
    }

    fn decoder(octets: &[u8]) -> Result<Self, String> {
        if octets.len() > LIMITE {
            return Err(invalide());
        }
        let donnees = octets.strip_prefix(SIGNATURE).ok_or_else(invalide)?;
        let (longueur, donnees) = donnees.split_first_chunk::<4>().ok_or_else(invalide)?;
        let (entete, mut charge) = donnees
            .split_at_checked(u32::from_le_bytes(*longueur) as usize)
            .ok_or_else(invalide)?;
        let p: Projet = serde_json::from_slice(entete).map_err(|_| invalide())?;
        if p.nom.trim().is_empty()
            || p.nom.chars().count() > 80
            || p.nom.chars().any(char::is_control)
            || p.active >= p.pieces.len()
            || p.pieces.len() > montage::MAX_PIECES
            || p.tailles.len() > p.pieces.len() * (VERSIONS + 1)
        {
            return Err(invalide());
        }
        let mut images = Vec::new();
        for n in p.tailles {
            let (png, suite) = charge.split_at_checked(n).ok_or_else(invalide)?;
            images.push(Arc::new(png.to_vec()));
            charge = suite;
        }
        if !charge.is_empty() {
            return Err(invalide());
        }
        let mut pieces = Vec::new();
        for e in p.pieces {
            if e.prises.len() > VERSIONS + 1 {
                return Err(invalide());
            }
            let mut versions = VecDeque::new();
            for s in e.prises {
                let v = Prise {
                    document: Document::lire(&s.doc).map_err(|_| invalide())?,
                    png: images.get(s.image).ok_or_else(invalide)?.clone(),
                    zone: s.zone.map(|mut z| {
                        z.fenetre = s.fenetre;
                        z
                    }),
                    prive: false,
                };
                v.origine()?;
                versions.push_back(Arc::new(v));
            }
            let prise = versions.pop_front().ok_or_else(invalide)?;
            pieces.push(Piece {
                prise,
                versions,
                style: e.style,
                legende: e.legende,
            });
        }
        let etat = Self {
            nom: p.nom,
            active: p.active,
            mode: p.mode,
            espace: p.espace,
            pieces,
        };
        etat.rendu()?;
        Ok(etat)
    }
}

pub(super) fn fichier(chemin: &Path) -> Result<Prise, String> {
    let o = comparaison::ouvrir_protege(chemin)?;
    Ok(Prise {
        document: o.document,
        png: o.png,
        prive: false,
        zone: None,
    })
}

pub(super) fn coller() -> Result<Prise, String> {
    match plateforme::lire_le_presse_papiers()? {
        DuPressePapiers::Fichier(p) => fichier(&p),
        DuPressePapiers::Image(i) => Prise::image(&i),
    }
}

impl Atelier {
    pub(super) fn livrable(&self, c: &Partage) -> bool {
        self.sortie
            && self.verifie
            && !self.prive
            && !c.profils().confidentiel()
            && self.generation == c.generation()
            && self.reprise.is_none()
            && self.a_revoir.is_none()
            && !self.projet.pieces.is_empty()
    }

    fn verifier(&self, c: &Partage) -> Result<(), String> {
        if !self.livrable(c) {
            return Err(tr().montage.controle.into());
        }
        Ok(())
    }

    fn preparer(
        &self,
        c: &Partage,
        sortie: SortieDeLImage,
        piece: Option<&Piece>,
    ) -> Result<ImageRvba, String> {
        self.verifier(c)?;
        let image = if let Some(p) = piece {
            let image = p.image()?;
            let e = Extrait {
                image: &image,
                legende: &p.legende,
                style: p.style,
            };
            montage::composer(&[e], Disposition::Colonne, self.projet.espace)
                .ok_or_else(|| tr().montage.limite.to_owned())?
                .1
        } else {
            self.projet.rendu()?.1
        };
        let tampon = c.tampon(sortie);
        if tampon.alerte() {
            return Err(tampon.note().unwrap_or_else(invalide));
        }
        let image = tampon.poser(&image)?;
        partage::verifier_sortie(c, None, &image)?;
        self.verifier(c)?;
        Ok(image)
    }

    pub(super) fn copier(&self, ctx: &egui::Context, c: &Partage) -> Result<(), String> {
        let image = self.preparer(c, SortieDeLImage::Copie, None)?;
        plateforme::copier_image_en_memoire(ctx, &image)
    }

    pub(super) fn traiter(
        &mut self,
        choix: Fichier,
        chemin: &Path,
        c: &Partage,
    ) -> Result<(), String> {
        let t = &tr().montage;
        match choix {
            Fichier::Source => {
                self.ajouter(fichier(chemin).map(|p| vec![p]));
                return Ok(());
            }
            Fichier::Ouvrir => {
                let mut octets = Vec::new();
                fs::File::open(chemin)
                    .map_err(io)?
                    .take(LIMITE as u64 + 1)
                    .read_to_end(&mut octets)
                    .map_err(io)?;
                let projet = Etat::decoder(&octets)?;
                self.projet = projet;
                self.avant.clear();
                self.apres.clear();
                self.invalider();
                self.modifie = false;
                self.outil = None;
                self.sortie = false;
                return Ok(());
            }
            Fichier::Projet => {
                if self.prive || c.profils().confidentiel() {
                    return Err(t.prive.into());
                }
                self.projet.rendu()?;
                let donnees = self.projet.encoder()?;
                if c.profils().confidentiel() {
                    return Err(t.prive.into());
                }
                creer(chemin, &donnees)?;
                self.modifie = false;
            }
            Fichier::Image => {
                let image = self.preparer(c, SortieDeLImage::Enregistrement, None)?;
                let png = encoder_png(&image).map_err(|e| e.to_string())?;
                self.verifier(c)?;
                creer(chemin, &png)?;
            }
            Fichier::Separes => {
                self.verifier(c)?;
                let mut lot = Vec::new();
                for (i, p) in self.projet.pieces.iter().enumerate() {
                    let nom = chemin.join(format!("montage-{:02}.png", i + 1));
                    if nom.try_exists().map_err(io)? {
                        return Err(t.existe.into());
                    }
                    let image = self.preparer(c, SortieDeLImage::Enregistrement, Some(p))?;
                    lot.push((nom, encoder_png(&image).map_err(|e| e.to_string())?));
                }
                for (i, (nom, png)) in lot.iter().enumerate() {
                    if let Err(e) = self.verifier(c).and_then(|_| creer(nom, png)) {
                        for (chemin, _) in &lot[..i] {
                            let _ = fs::remove_file(chemin);
                        }
                        return Err(e);
                    }
                }
            }
        }
        self.message = format!("{} · {}", t.enregistre, chemin.display());
        Ok(())
    }
}
