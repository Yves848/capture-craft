use super::*;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Incident {
    Format,
    Source,
    Changement,
    Protection,
    Ressource,
    Traduction,
    Langue,
    Police,
    Cible,
    Debordement,
    Illisible,
    Coupe,
    Collision,
    Relecture,
    Destination,
    Vide,
    Interrompu,
}
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Etat {
    Pret,
    Inchange,
    ARevoir,
    Echec,
    Ecrit,
}
#[derive(Clone, Debug, Serialize)]
pub struct Sortie {
    pub cle: Cle,
    pub rang: usize,
    pub dimensions: [u32; 2],
    pub etat: Etat,
    pub motifs: Vec<Incident>,
    pub fichier: Option<String>,
}
pub struct Rendu {
    pub image: ImageRvba,
    pub alertes: Vec<(Id, Incident)>,
    pub empreinte: String,
    pub valide: bool,
}
fn manque(i: Incident) -> bool {
    matches!(
        i,
        Incident::Source
            | Incident::Changement
            | Incident::Ressource
            | Incident::Protection
            | Incident::Destination
            | Incident::Format
    )
}
impl Sortie {
    pub fn code(&self) -> u8 {
        match self.etat {
            Etat::Echec => 1,
            Etat::ARevoir => 3,
            _ => 0,
        }
    }
}
pub fn code(lot: &[Sortie]) -> u8 {
    if lot.is_empty() || lot.iter().any(|s| s.code() == 1) {
        1
    } else if lot.iter().any(|s| s.code() == 3) {
        3
    } else {
        0
    }
}
impl Composition {
    pub fn assurer(&self, id: Id, images: &Images) -> Result<Arc<Source>, Incident> {
        let r = self
            .ressources
            .iter()
            .find(|r| r.id == id)
            .ok_or(Incident::Ressource)?;
        let s = images.get(&id).ok_or(Incident::Source)?;
        if s.empreinte != r.empreinte {
            return Err(Incident::Changement);
        }
        Ok(s.clone())
    }
    pub fn approuver(
        &mut self,
        cle: &Cle,
        images: &Images,
        accepter_coupe: bool,
    ) -> Result<(), Incident> {
        let rendu = self.rendre(cle, images)?;
        for (_, e) in &rendu.alertes {
            if !(accepter_coupe && matches!(e, Incident::Coupe | Incident::Collision)) {
                return Err(*e);
            }
        }
        let png =
            empreinte_sha256(&crate::encoder_png(&rendu.image).map_err(|_| Incident::Format)?);
        self.variante_mut(cle).accord = Some(rendu.empreinte);
        let plan = self.plan(cle, images).ok_or(Incident::Source)?;
        self.variante_mut(cle).recu = Some(Recu { plan, png });
        Ok(())
    }
    // Seules la page et la langue visées figurent dans ce reçu. Avant
    // réutilisation, contrôler aussi chaque source effectivement résolue.
    fn plan(&self, k: &Cle, images: &Images) -> Option<String> {
        let v = self.variante(k)?;
        let f = self.formats.iter().find(|f| f.nom == k.format)?;
        let mut blocs = vec![];
        let mut ids = BTreeSet::new();
        if let Fond::Image(id) = self.charte.fond {
            ids.insert(id);
        }
        for (b, z) in self.places(k).ok()? {
            let mut element = b.clone();
            element.contenus.clear();
            if let Some(c) = b.contenu(&k.langue) {
                if let Some(id) = c.ressource {
                    ids.insert(id);
                }
                element.contenus.push(c.clone());
            }
            blocs.push((element, z))
        }
        let mut versions = vec![];
        for id in ids {
            let r = self.ressources.iter().find(|r| r.id == id)?;
            let s = self.assurer(id, images).ok()?;
            versions.push((id, r.usage, &r.langue, s.empreinte.clone()));
        }
        let valeur = serde_json::to_vec(&(
            1u32,
            k,
            f,
            &self.charte,
            &self.modele,
            self.revision_modele,
            &v.corrections,
            &v.accord,
            blocs,
            versions,
        ))
        .ok()?;
        Some(empreinte_sha256(&valeur))
    }
    fn deja_livre(&self, k: &Cle, images: &Images) -> Option<(Sortie, &str)> {
        let v = self.variante(k)?;
        let recu = v.recu.as_ref()?;
        let accord = v.accord.as_ref()?;
        if accord.len() != 64
            || !accord.bytes().all(|c| c.is_ascii_hexdigit())
            || recu.plan != self.plan(k, images)?
        {
            return None;
        }
        let f = self.formats.iter().find(|f| f.nom == k.format)?;
        let rang = self.pages.iter().position(|p| p.id == k.page)? + 1;
        Some((
            Sortie {
                cle: k.clone(),
                rang,
                dimensions: [f.largeur, f.hauteur],
                etat: Etat::Inchange,
                motifs: vec![],
                fichier: Some(format!(
                    "{:03}-{}-{}-{}-{}.png",
                    rang,
                    self.nom,
                    k.format,
                    k.langue,
                    &accord[..16]
                )),
            },
            &recu.png,
        ))
    }
    pub fn sortie(&self, k: &Cle, images: &Images) -> (Sortie, Option<ImageRvba>) {
        let mut s = Sortie {
            cle: k.clone(),
            rang: self
                .pages
                .iter()
                .position(|p| p.id == k.page)
                .unwrap_or_default()
                + 1,
            dimensions: self
                .formats
                .iter()
                .find(|f| f.nom == k.format)
                .map_or([0, 0], |f| [f.largeur, f.hauteur]),
            etat: Etat::ARevoir,
            motifs: vec![],
            fichier: None,
        };
        let rendu = match self.rendre(k, images) {
            Ok(r) => r,
            Err(e) => {
                s.motifs.push(e);
                s.etat = if manque(e) {
                    Etat::Echec
                } else {
                    Etat::ARevoir
                };
                return (s, None);
            }
        };
        if !rendu.valide {
            for (_, e) in rendu.alertes {
                if !s.motifs.contains(&e) {
                    s.motifs.push(e)
                }
            }
            if s.motifs.is_empty() {
                s.motifs.push(Incident::Relecture)
            }
            if s.motifs.iter().any(|&e| manque(e)) {
                s.etat = Etat::Echec
            }
            return (s, None);
        }
        s.fichier = Some(format!(
            "{:03}-{}-{}-{}-{}.png",
            s.rang,
            self.nom,
            k.format,
            k.langue,
            &rendu.empreinte[..16]
        ));
        s.etat = Etat::Pret;
        (s, Some(rendu.image))
    }
}
/// Rouvrir une destination est sans risque. Les noms sont relatifs,
/// l'intégrité de ce qui est déjà livré est vérifiée par octets.
pub fn preparer_lot(
    c: &Composition,
    images: &Images,
    cles: &[Cle],
    mut existant: impl FnMut(&str, &str) -> Result<bool, Incident>,
) -> Vec<Sortie> {
    let mut lot = vec![];
    let mut noms = BTreeSet::new();
    for k in cles {
        if let Some((s, empreinte)) = c.deja_livre(k, images)
            && let Some(nom) = s.fichier.as_deref()
            && matches!(existant(nom, empreinte), Ok(true))
            && noms.insert(nom.to_ascii_lowercase())
        {
            lot.push(s);
            continue;
        }
        let (mut s, image) = c.sortie(k, images);
        if let (Some(nom), Some(img)) = (&s.fichier, image) {
            let test = if !noms.insert(nom.to_ascii_lowercase()) {
                Err(Incident::Destination)
            } else {
                crate::encoder_png(&img)
                    .map_err(|_| Incident::Format)
                    .and_then(|png| existant(nom, &empreinte_sha256(&png)))
            };
            match test {
                Ok(true) => s.etat = Etat::Inchange,
                Ok(false) => {}
                Err(e) => {
                    s.etat = Etat::Echec;
                    s.motifs.push(e);
                    s.fichier = None;
                }
            }
        }
        lot.push(s);
    }
    lot
}
