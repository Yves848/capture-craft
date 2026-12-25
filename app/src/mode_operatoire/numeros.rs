//! Le numéro que l'enregistreur dessine dans l'image d'une étape, et celui de son nom.
//!
//! Les deux disent le rang, et le rang change. Le nom suit aussitôt. L'image, elle, est
//! gardée dans une révision : elle se redessine quand on garde le brouillon, et l'étape
//! attend d'être relue. Entre-temps elle se dit à revoir, sans quoi une version validée
//! montrerait « 2 » à l'étape 1.
//!
//! Rien ne marque dans le guide ce qui vient de l'enregistreur. On le reconnaît ainsi : une
//! étape propre à la révision, nommée « Étape 3 », dont l'image porte le même 3. Un autre
//! numéro est celui de l'auteur, et ne bouge pas.
use super::*;
use crate::langue::Langue;
use ccraft_coeur::{Annotation, Document, guide};

/// « Étape 3 », dans une des langues de l'application : son mot et son numéro.
fn genere(nom: &str) -> Option<(&str, u32)> {
    let (mot, numero) = nom.rsplit_once(' ')?;
    Langue::TOUTES
        .iter()
        .any(|l| l.textes().mode_operatoire.etape == mot)
        .then(|| numero.parse().ok())
        .flatten()
        .map(|n| (mot, n))
}

/// Le premier numéro `n` : l'enregistreur pose le sien avant que l'auteur n'ajoute rien.
fn dessine(d: &mut Document, n: u32) -> Option<&mut u32> {
    d.annotations.iter_mut().find_map(|a| match a {
        Annotation::Etape { numero, .. } if *numero == n => Some(numero),
        _ => None,
    })
}

pub(super) fn redessiner(d: &mut Document, avant: u32, apres: u32) {
    if let Some(numero) = dessine(d, avant) {
        *numero = apres;
    }
}

/// L'image de cette étape porte-t-elle le numéro de son nom ?
pub(super) fn numerotee(info: &guide::Etape, document: &Path) -> bool {
    info.source == Path::new(guide::INTERNE)
        && genere(&info.nom).is_some_and(|(_, n)| {
            fs::read_to_string(document)
                .ok()
                .and_then(|t| Document::lire(&t).ok())
                .is_some_and(|mut d| dessine(&mut d, n).is_some())
        })
}

impl Etape {
    /// Le numéro que porte l'image, et celui qu'il faut y mettre.
    pub(super) fn a_redessiner(&self) -> Option<(u32, u32)> {
        let s = self.suivi.as_ref().filter(|s| s.numerotee)?;
        let (_, avant) = genere(&s.info.nom)?;
        let (_, apres) = genere(&self.nom)?;
        (avant != apres).then_some((avant, apres))
    }

    fn renumeroter(&mut self, n: u32) {
        let interne = self.variante.is_some()
            || self
                .suivi
                .as_ref()
                .is_some_and(|s| s.info.source == Path::new(guide::INTERNE));
        let Some((mot, avant)) = genere(&self.nom).filter(|_| interne) else {
            return;
        };
        if avant != n {
            if let Some(p) = &mut self.variante {
                redessiner(&mut p.document, avant, n);
            }
            self.nom = format!("{mot} {n}");
        }
    }
}

impl Dialogue {
    /// Après tout changement d'ordre.
    pub(super) fn renumeroter(&mut self) {
        for (rang, e) in self.etapes.iter_mut().enumerate() {
            e.renumeroter(rang as u32 + 1);
        }
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::{actualisation::Prise, bibliotheque::Bibliotheque};
    use ccraft_coeur::{
        Annotation, Couleur, FormeEtape, ImageRvba, Point,
        guide::parcours::{Observation, Reference},
    };

    pub fn etape(numero: u32, dessines: &[u32]) -> Etape {
        let teinte = 40 * numero as u8;
        let image = ImageRvba::new(120, 80, [teinte, 90, 30, 255].repeat(120 * 80)).unwrap();
        let mut p = Prise::image(&image).unwrap();
        for (i, n) in dessines.iter().enumerate() {
            p.document.annotations.push(Annotation::Etape {
                numero: *n,
                centre: Point::new(30. + 40. * i as f32, 40.),
                taille: 24.,
                forme: FormeEtape::Cercle,
                couleur: Couleur::opaque(200, 0, 0),
                ombre: false,
            });
        }
        let nom = format!("{} {numero}", tr().mode_operatoire.etape);
        let mut e = Etape::nouvelle(
            versions::representation(Path::new(""), &nom, true, None),
            nom,
        );
        e.legende = format!("Consigne {numero}");
        e.variante = Some(p);
        e
    }

    pub struct Banc {
        dir: PathBuf,
        pub c: Partage,
        pub inventaire: Inventaire,
        pub d: Dialogue,
    }

    impl Banc {
        pub fn nouveau(nom: &str, etapes: Vec<Etape>) -> Self {
            let dir = std::env::temp_dir().join(format!("{}-{nom}", versions::identifiant()));
            let c = Partage::depuis(Ok(dir.join("prive/configuration.json")));
            let mut b = Self {
                inventaire: Bibliotheque::a(dir.join("images")).inventaire(),
                d: Dialogue::new(etapes),
                dir,
                c,
            };
            b.garder(false).unwrap();
            b
        }
        fn garder(&mut self, valider: bool) -> Result<(), String> {
            let v = versions::sauver(
                &self.c,
                "g".into(),
                None,
                "Notice".into(),
                &self.d.etapes,
                None,
                valider,
            )?;
            self.d.ouvrir_version(v, &self.inventaire);
            Ok(())
        }
        pub fn valider(&mut self) {
            for e in &mut self.d.etapes {
                assert!(e.suivi.as_mut().unwrap().info.valider());
            }
        }
        /// Le nom de chaque étape, et les numéros que porte son document gardé.
        fn numeros(&self) -> Vec<(String, Vec<u32>)> {
            self.d
                .etapes
                .iter()
                .map(|e| {
                    let ouvert = crate::fichiers::ouvrir(&e.fiche.document).unwrap();
                    let numeros = ouvert.document.annotations.iter().filter_map(|a| match a {
                        Annotation::Etape { numero, .. } => Some(*numero),
                        _ => None,
                    });
                    (e.nom.clone(), numeros.collect())
                })
                .collect()
        }
        fn etats(&self) -> Vec<Etat> {
            self.d.etapes.iter().map(Etape::etat).collect()
        }
    }
    impl Drop for Banc {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }
    fn attendus(liste: &[(u32, &[u32])]) -> Vec<(String, Vec<u32>)> {
        let mot = tr().mode_operatoire.etape;
        liste
            .iter()
            .map(|(n, dessines)| (format!("{mot} {n}"), dessines.to_vec()))
            .collect()
    }

    /// 110.5 et 109.5 : déplacer, retirer, dupliquer. Le nom suit tout de suite, l'image à
    /// la garde du brouillon, et l'étape redessinée se relit avant toute version validée.
    #[test]
    fn le_numero_dessine_et_le_nom_suivent_le_rang() {
        let etapes = (1..=3).map(|n| etape(n, &[n])).collect();
        let mut b = Banc::nouveau("rang", etapes);
        assert_eq!(b.numeros(), attendus(&[(1, &[1]), (2, &[2]), (3, &[3])]));
        b.valider();
        b.d.monter(1);
        assert_eq!(b.d.etapes[0].legende, "Consigne 2");
        assert_eq!(b.d.etapes[0].nom, attendus(&[(1, &[])])[0].0);
        assert_eq!(b.etats(), [Etat::ARevoir, Etat::ARevoir, Etat::Validee]);
        assert!(b.garder(true).is_err(), "une image au mauvais numéro sort");
        b.garder(false).unwrap();
        assert_eq!(b.numeros(), attendus(&[(1, &[1]), (2, &[2]), (3, &[3])]));
        assert_eq!(b.d.etapes[0].legende, "Consigne 2");
        assert_eq!(b.etats(), [Etat::ARevoir, Etat::ARevoir, Etat::Validee]);
        b.valider();
        b.garder(true).unwrap();
        assert!(b.d.version_prete());

        b.d.retirer(0);
        b.garder(false).unwrap();
        assert_eq!(b.numeros(), attendus(&[(1, &[1]), (2, &[2])]));
        assert_eq!(b.d.etapes[1].legende, "Consigne 3");
        let copie = b.d.etapes[0].dupliquer();
        b.d.inserer(1, copie);
        b.garder(false).unwrap();
        assert_eq!(b.numeros(), attendus(&[(1, &[1]), (2, &[2]), (3, &[3])]));
    }

    /// Un brouillon d'une version d'avant la correction porte des numéros croisés : il le dit
    /// en s'ouvrant, et se répare en se gardant.
    #[test]
    fn un_brouillon_aux_numeros_croises_se_signale_et_se_repare() {
        let mut b = Banc::nouveau("croise", vec![etape(2, &[2]), etape(1, &[1])]);
        assert_eq!(b.etats(), [Etat::ARevoir; 2]);
        assert!(b.d.etapes[0].a_redessiner().is_some());
        b.garder(false).unwrap();
        assert_eq!(b.numeros(), attendus(&[(1, &[1]), (2, &[2])]));
        assert_eq!(b.d.etapes[0].legende, "Consigne 2");
    }

    /// 106.1 : reprendre une version validée. Ce qui n'a pas changé se distingue de ce que
    /// l'auteur vient de valider ; une source absente n'est jamais « inchangée ».
    #[test]
    fn les_etapes_reprises_d_une_version_validee_sont_inchangees() {
        let mut b = Banc::nouveau("reprise", (1..=3).map(|n| etape(n, &[n])).collect());
        b.valider();
        // Dans un brouillon, une validation est une décision de cette révision.
        b.garder(false).unwrap();
        assert_eq!(b.etats(), [Etat::Validee; 3]);
        b.garder(true).unwrap();
        assert_eq!(b.etats(), [Etat::Inchangee; 3]);
        assert!(b.d.version_prete());

        let s = b.d.etapes[1].suivi.as_mut().unwrap();
        s.info.legende = "Autre consigne".into();
        b.d.etapes[1].legende = "Autre consigne".into();
        assert_eq!(b.etats(), [Etat::Inchangee, Etat::ARevoir, Etat::Inchangee]);
        b.garder(false).unwrap();
        assert_eq!(b.etats(), [Etat::Inchangee, Etat::ARevoir, Etat::Inchangee]);
        assert!(b.d.etapes[1].suivi.as_mut().unwrap().info.valider());
        assert_eq!(b.etats(), [Etat::Inchangee, Etat::Validee, Etat::Inchangee]);
        b.d.etapes[2].suivi.as_mut().unwrap().incident = Some(guide::Motif::SourceAbsente);
        assert_eq!(b.etats()[2], Etat::NonVerifiee);
        b.d.etapes[2].suivi.as_mut().unwrap().incident = None;
        b.garder(true).unwrap();
        let g = &b.d.atelier.version.as_ref().unwrap().guide;
        assert!(g.valide());
        assert_eq!(g.etapes[0].etat, Etat::Inchangee);
        assert_eq!(g.etapes[1].etat, Etat::Validee);
    }

    /// Aller et retour : rien n'a changé, la validation tient.
    #[test]
    fn revenir_a_l_ordre_initial_ne_demande_rien() {
        let mut b = Banc::nouveau("retour", (1..=2).map(|n| etape(n, &[n])).collect());
        b.valider();
        b.d.monter(1);
        b.d.descendre(0);
        assert_eq!(b.etats(), [Etat::Validee; 2]);
        b.garder(true).unwrap();
        assert!(b.d.version_prete());
    }

    /// Un numéro que l'auteur a réécrit ou retiré, un second qu'il a ajouté : les siens.
    #[test]
    fn un_numero_de_l_auteur_reste_le_sien() {
        let mut b = Banc::nouveau(
            "auteur",
            vec![etape(1, &[7]), etape(2, &[]), etape(3, &[3, 9])],
        );
        b.valider();
        b.d.monter(1);
        // Seul le nom change : aucune image à redessiner, rien à relire.
        assert_eq!(b.etats(), [Etat::Validee; 3]);
        b.garder(false).unwrap();
        assert_eq!(b.numeros(), attendus(&[(1, &[]), (2, &[7]), (3, &[3, 9])]));
        b.d.monter(2);
        b.garder(false).unwrap();
        assert_eq!(b.numeros(), attendus(&[(1, &[]), (2, &[2, 9]), (3, &[7])]));
    }

    /// Le nom d'une capture de la bibliothèque est à l'auteur, même s'il ressemble au nôtre.
    #[test]
    fn le_nom_d_une_capture_de_la_bibliotheque_ne_change_pas() {
        let dir = std::env::temp_dir().join(versions::identifiant());
        let nom = format!("{} 5", tr().mode_operatoire.etape);
        let etape =
            |n: &str| Etape::nouvelle(versions::representation(&dir, n, true, None), n.to_owned());
        let mut d = Dialogue::new(vec![etape("Safari"), etape(&nom)]);
        d.monter(1);
        assert_eq!(d.etapes[0].nom, nom);
    }

    /// L'image d'un résultat est celle d'une autre étape. Redessiner son numéro ne casse
    /// pas ce lien, mais la conclusion qui s'y appuie est à relire.
    #[test]
    fn le_resultat_suit_l_image_redessinee_et_se_relit() {
        let mut b = Banc::nouveau("resultat", (1..=3).map(|n| etape(n, &[n])).collect());
        let vue = Reference::de(&b.d.etapes[1].suivi.as_ref().unwrap().info);
        let p = &mut b.d.etapes[0].parcours;
        p.image = Some(vue);
        p.observation = Observation::Reponse;
        b.garder(false).unwrap();
        b.valider();
        b.garder(true).unwrap();
        b.d.monter(2);
        b.garder(false).unwrap();
        let g = &b.d.atelier.version.as_ref().unwrap().guide;
        assert!(g.verifier_parcours().is_ok());
        assert_eq!(b.etats(), [Etat::ARevoir; 3]);
    }
}
