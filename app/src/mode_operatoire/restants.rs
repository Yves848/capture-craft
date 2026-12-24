//! Une image commune à plusieurs langues ne doit plus porter de texte. On lit l'image protégée
//! de l'étape, celle que recevra le lecteur, et on montre ce qui s'y lit encore : l'auteur
//! décide si cette langue demande une autre image. Rien de lu ici n'entre dans un champ.
use super::*;
use ccraft_coeur::{Annotation, Document, LigneLue, guide};
use std::collections::BTreeMap;

/// Au-delà, la liste se compte au lieu de se lire.
const MONTRES: usize = 8;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Constat {
    /// Du papier uni, sans texte posé dessus : l'image n'en porte aucun, c'est certain.
    Aucun,
    /// La lecture n'a rien trouvé. Elle peut en avoir manqué.
    RienDeLu,
    Restants(Vec<String>),
    /// Un masque attend sa vérification : l'image ne se lit pas encore.
    Masques,
    Illisible,
}

fn sans_texte(d: &Document) -> bool {
    d.illustration.as_ref().is_some_and(|i| i.autonome)
        && d.cotes.is_empty()
        && !d
            .annotations
            .iter()
            .any(|a| matches!(a, Annotation::Texte { .. }))
}
/// Un montant et une date changent avec la langue autant qu'un mot. Un ou deux chiffres seuls
/// sont le plus souvent le numéro d'une étape, et le reste, du bruit de lecture.
fn constater(lignes: &[LigneLue]) -> Constat {
    let mut restants: Vec<String> = vec![];
    for ligne in lignes {
        let texte = ligne.texte.trim();
        let compte = |f: fn(char) -> bool| texte.chars().filter(|c| f(*c)).count();
        let (lettres, chiffres) = (compte(char::is_alphabetic), compte(char::is_numeric));
        if (lettres >= 2 || chiffres >= 3) && !restants.iter().any(|r| r == texte) {
            restants.push(texte.to_owned());
        }
    }
    if restants.is_empty() {
        Constat::RienDeLu
    } else {
        Constat::Restants(restants)
    }
}
fn lire(dossier: &Path, info: &guide::Etape, langue: Option<&str>) -> Constat {
    let document = fs::read_to_string(dossier.join(&info.id).join("capture.json"))
        .ok()
        .and_then(|t| Document::lire(&t).ok())
        .filter(|d| info.capture.document.as_ref() == Some(&guide::identite(d)));
    if document.is_some_and(|d| sans_texte(&d)) {
        return Constat::Aucun;
    }
    parcours::rendu(dossier, info)
        .and_then(|image| crate::lecture::lire_les_mots(&image, langue))
        .map_or(Constat::Illisible, |lignes| constater(&lignes))
}

/// Ce qu'on a lu des images du guide, par l'empreinte de chaque rendu.
#[derive(Default)]
pub(super) struct Restants {
    constats: BTreeMap<String, Constat>,
    lecture: Option<(String, Receiver<Constat>)>,
}
impl Restants {
    fn constat(
        &mut self,
        ctx: &egui::Context,
        dossier: &Path,
        info: &guide::Etape,
        c: &Partage,
    ) -> Option<Constat> {
        if info.masque_a_controler() {
            return Some(Constat::Masques);
        }
        if let Some((cle, recu)) = &self.lecture {
            let constat = match recu.try_recv() {
                Ok(v) => v,
                Err(TryRecvError::Empty) => return self.constats.get(&info.capture.rendu).cloned(),
                Err(TryRecvError::Disconnected) => Constat::Illisible,
            };
            self.constats.insert(cle.clone(), constat);
            self.lecture = None;
        }
        let cle = &info.capture.rendu;
        if let Some(constat) = self.constats.get(cle) {
            return Some(constat.clone());
        }
        let (envoi, recu) = mpsc::channel();
        self.lecture = Some((cle.clone(), recu));
        let (dossier, info) = (dossier.to_owned(), info.clone());
        let (langue, ctx, hote) = (c.langue_du_texte(), ctx.clone(), ctx.viewport_id());
        // Un fil qui ne part pas ferme le canal : l'image passe pour illisible.
        let _ = std::thread::Builder::new()
            .name("textes-restants".into())
            .spawn(move || {
                let _ = envoi.send(lire(&dossier, &info, langue.as_deref()));
                ctx.request_repaint_of(hote);
            });
        None
    }
    pub fn afficher(
        &mut self,
        ui: &mut egui::Ui,
        dossier: &Path,
        info: &guide::Etape,
        c: &Partage,
    ) {
        let t = &tr().lecture_guide;
        match self.constat(ui.ctx(), dossier, info, c) {
            None => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(t.lecture_en_cours);
                });
            }
            Some(Constat::Aucun) => {
                ui.label(t.sans_texte);
            }
            Some(Constat::RienDeLu) => {
                ui.label(t.rien_de_lu);
            }
            Some(Constat::Restants(textes)) => {
                ui.colored_label(
                    apparence::jetons().erreur,
                    (t.textes_restants)(&textes[..textes.len().min(MONTRES)], textes.len()),
                );
            }
            Some(Constat::Masques) => {
                ui.label(t.masques_avant_lecture);
            }
            Some(Constat::Illisible) => {
                ui.label(t.neutre);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::illustration::Illustration;

    fn lignes(textes: &[&str]) -> Vec<LigneLue> {
        textes
            .iter()
            .map(|t| LigneLue {
                texte: (*t).into(),
                cadre: [0.; 4],
                mots: vec![],
            })
            .collect()
    }

    #[test]
    fn un_libelle_un_montant_et_une_date_restent_pas_un_numero_d_etape() {
        let vus = lignes(&[
            "2",
            " Exporter ",
            "— |",
            "86,50 €",
            "12/07",
            "Exporter",
            "3)",
        ]);
        let attendus = ["Exporter", "86,50 €", "12/07"].map(String::from).to_vec();
        assert_eq!(constater(&vus), Constat::Restants(attendus));
        assert_eq!(constater(&lignes(&["1", "·", "=_"])), Constat::RienDeLu);
    }

    /// Seul le papier uni garantit qu'aucun libellé ne vient de la capture, et une bulle en
    /// rapporte un.
    #[test]
    fn seul_le_papier_uni_sans_texte_pose_se_passe_de_lecture() {
        let image = ccraft_coeur::ImageRvba::new(20, 20, vec![200; 1600]).unwrap();
        let mut d = crate::actualisation::Prise::image(&image).unwrap().document;
        assert!(!sans_texte(&d));
        d.illustration = Some(Illustration::default());
        assert!(!sans_texte(&d));
        d.illustration.as_mut().unwrap().autonome = true;
        assert!(sans_texte(&d));
        let numero = serde_json::json!({ "type": "etape", "numero": 1, "centre": [8.0, 8.0],
            "taille": 8.0, "forme": "cercle", "couleur": "#e5484d" });
        d.annotations.push(serde_json::from_value(numero).unwrap());
        assert!(sans_texte(&d));
        let bulle = serde_json::json!({ "type": "texte", "position": [2.0, 2.0], "texte": "Ici",
            "taille": 8.0, "couleur": "#e5484d", "graisse": "grasse" });
        d.annotations.push(serde_json::from_value(bulle).unwrap());
        assert!(!sans_texte(&d));
    }

    /// Le document rangé à côté du rendu ne vaut que si c'est bien le sien, et un rendu changé
    /// depuis ne se lit pas : dans les deux cas l'application se tait plutôt que d'affirmer.
    #[test]
    fn une_image_changee_ne_passe_pas_pour_sans_texte() {
        let dossier = std::env::temp_dir().join(format!("ccraft-restants-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dossier);
        fs::create_dir_all(dossier.join("a")).unwrap();
        let image = ccraft_coeur::ImageRvba::new(20, 20, vec![200; 1600]).unwrap();
        let prise = crate::actualisation::Prise::image(&image).unwrap();
        let mut d = prise.document;
        d.illustration = Some(Illustration {
            autonome: true,
            ..Default::default()
        });
        let mut info: guide::Etape = serde_json::from_value(serde_json::json!({
            "id": "a", "nom": "a", "legende": "", "source": "@revision",
            "capture": { "origine": "", "document": null, "rendu": "", "masques": 0 },
            "etat": "a_revoir", "approbation": null, "masque_verifie": null,
            "conflit": false, "ajout": null, "zone": null
        }))
        .unwrap();
        info.capture = guide::Capture::nouvelle(Some(&d), &prise.png, &prise.png);
        fs::write(dossier.join("a/capture.json"), d.ecrire()).unwrap();
        fs::write(dossier.join("a/rendu.png"), prise.png.as_slice()).unwrap();
        assert_eq!(lire(&dossier, &info, None), Constat::Aucun);

        fs::write(dossier.join("a/rendu.png"), b"autre").unwrap();
        d.illustration.as_mut().unwrap().autonome = false;
        fs::write(dossier.join("a/capture.json"), d.ecrire()).unwrap();
        assert_eq!(lire(&dossier, &info, None), Constat::Illisible);
        fs::remove_dir_all(&dossier).unwrap();
    }
}
