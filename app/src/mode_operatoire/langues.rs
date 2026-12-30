//! L'auteur choisit les textes et l'image. Le sélecteur d'export n'affecte
//! jamais la langue de Capture-Craft, les fichiers de travail ou le lecteur.
use super::*;
use ccraft_coeur::guide::{
    langues::{LANGUES, TitreTraduit, Traduction},
    parcours::Parcours,
};
use std::collections::BTreeMap;

/// Ce que la rédaction garde d'une passe à l'autre.
#[derive(Default)]
pub(super) struct Edition {
    langue: usize,
    /// L'étape et la langue dont on a demandé le retrait, qui attend une réponse.
    retrait: Option<(usize, usize)>,
}

pub(super) struct Entour<'a> {
    /// Le titre d'origine du guide, et ses traductions.
    pub titre: &'a str,
    pub titres: &'a mut BTreeMap<String, TitreTraduit>,
    pub inventaire: &'a Inventaire,
    pub entieres: &'a mut Apercus,
    /// Dit ce qui se lit encore sur l'image de l'étape donnée.
    pub restants: &'a mut dyn FnMut(&mut egui::Ui, &ccraft_coeur::guide::Etape),
}

impl Edition {
    /// Rend la capture choisie pour une langue, quand il y en a une.
    pub fn editer(
        &mut self,
        ui: &mut egui::Ui,
        etapes: &[Etape],
        rang: usize,
        p: &mut Parcours,
        entour: Entour<'_>,
    ) -> Option<(String, Fiche)> {
        let t = &tr().lecture_guide;
        ui.collapsing(t.langues, |ui| self.langues(ui, etapes, rang, p, entour))
            .body_returned
            .flatten()
    }

    fn langues(
        &mut self,
        ui: &mut egui::Ui,
        etapes: &[Etape],
        rang: usize,
        p: &mut Parcours,
        entour: Entour<'_>,
    ) -> Option<(String, Fiche)> {
        let t = &tr().lecture_guide;
        let e = &etapes[rang];
        let Some(s) = &e.suivi else {
            ui.label(t.brouillon);
            return None;
        };
        let mut info = s.info.clone();
        info.legende = e.legende.clone();
        info.parcours = p.clone();
        ui.horizontal_wrapped(|ui| {
            ui.strong(t.redaction);
            for (i, code) in LANGUES.iter().enumerate() {
                let indicateur = match p.traductions.get(*code) {
                    None => "+",
                    Some(v) if v.valide(code, &info) => "✓",
                    _ => "○",
                };
                let nom = format!("{} {indicateur}", code.to_uppercase());
                ui.selectable_value(&mut self.langue, i, nom);
            }
        });
        let code = LANGUES[self.langue];
        if self.retrait != Some((rang, self.langue)) {
            self.retrait = None;
        }
        titre(ui, code, entour.titre, entour.titres);
        ui.separator();
        if !p.traductions.contains_key(code) {
            if ui.button(t.traduire).clicked() {
                p.traductions.insert(code.to_owned(), Default::default());
            }
            return None;
        }
        let v = p.traductions.get_mut(code).unwrap();
        let choisie = ui
            .push_id((rang, code), |ui| {
                let choisie = image(ui, etapes, rang, code, v, entour);
                for (nom, champ) in [
                    (t.interface, &mut v.application),
                    (t.instruction, &mut v.consigne),
                    (t.sous_titre, &mut v.legende),
                    (t.alternative_traduction, &mut v.description),
                    (t.resultat, &mut v.resultat),
                    (t.depannage, &mut v.depannage),
                ] {
                    if (nom == t.resultat && p.resultat.is_empty())
                        || (nom == t.depannage && p.depannage.is_empty())
                    {
                        continue;
                    }
                    ui.label(nom);
                    ui.add(
                        egui::TextEdit::multiline(champ)
                            .id_salt(("traduction", nom))
                            .desired_rows(1)
                            .desired_width(f32::INFINITY),
                    );
                }
                v.choix.resize(p.choix.len(), String::new());
                for (i, (choix, nom)) in p.choix.iter().zip(&mut v.choix).enumerate() {
                    ui.label(&choix.libelle);
                    ui.add(
                        egui::TextEdit::singleline(nom)
                            .id_salt(("choix-traduit", i))
                            .desired_width(f32::INFINITY),
                    );
                }
                let relue = v.valide(code, &info);
                if v.sensible() {
                    ui.colored_label(apparence::jetons().erreur, t.sensible);
                } else if relue {
                    ui.strong(t.relu);
                } else {
                    ui.label(t.revoir);
                }
                // Le bouton garde sa place une fois la traduction validée, grisé : le second clic
                // d'un double-clic y tombe, et non sur le retrait.
                let valider = egui::Button::new(t.confirmer_traduction);
                if ui.add_enabled(!relue && !v.sensible(), valider).clicked() {
                    v.valider(code, &info);
                }
                choisie
            })
            .inner;
        let mut demande = self.retrait.is_some();
        if ui
            .add_enabled(!demande, egui::Button::new(t.enlever))
            .clicked()
        {
            demande = true;
        }
        if demande
            && self.retrait.is_some()
            && composants::question(
                ui,
                &mut demande,
                t.enlever_question,
                t.enlever_oui,
                t.enlever_non,
            )
        {
            p.traductions.remove(code);
        }
        self.retrait = demande.then_some((rang, self.langue));
        choisie.map(|f| (code.to_owned(), f))
    }
}

/// Le titre appartient au guide : chaque étape montre le même.
fn titre(
    ui: &mut egui::Ui,
    code: &str,
    origine: &str,
    titres: &mut BTreeMap<String, TitreTraduit>,
) {
    let t = &tr().lecture_guide;
    ui.label(t.titre_du_guide);
    ui.weak(origine);
    let mut v = titres.get(code).cloned().unwrap_or_default();
    let saisie = egui::TextEdit::singleline(&mut v.texte)
        .id_salt(("titre-traduit", code))
        .desired_width(f32::INFINITY);
    if ui.add(saisie).changed() {
        if v.texte.is_empty() {
            titres.remove(code);
        } else {
            titres.insert(code.to_owned(), v.clone());
        }
    }
    let valide = v.valide(code, origine);
    if v.sensible() {
        ui.colored_label(apparence::jetons().erreur, t.sensible);
    } else if valide {
        ui.strong(t.titre_valide);
    } else {
        ui.label(t.titre_a_revoir);
    }
    // Il garde sa place une fois le titre validé, comme celui des textes.
    let permis = !valide && !v.sensible() && !v.texte.trim().is_empty();
    let valider = egui::Button::new(t.valider_titre);
    if ui.add_enabled(permis, valider).clicked() {
        v.valider(code, origine);
        titres.insert(code.to_owned(), v);
    }
}

/// L'image que verra cette langue : la sienne, celle d'une autre étape, ou celle de l'étape. Elle se
/// montre toujours, puisqu'on la valide avec les textes. La sienne se choisit dans la bibliothèque
/// et ne change rien aux autres langues.
fn image(
    ui: &mut egui::Ui,
    etapes: &[Etape],
    rang: usize,
    code: &str,
    v: &mut Traduction,
    entour: Entour<'_>,
) -> Option<Fiche> {
    let t = &tr().lecture_guide;
    let j = apparence::jetons();
    let e = &etapes[rang];
    let mut commune = false;
    let autre = v.illustration.as_ref().filter(|_| v.ecran.is_none());
    let montree = match (&v.ecran, autre) {
        (Some(_), _) => e.ecrans.get(code).map(|p| &p.fiche),
        (None, Some(r)) => etapes.iter().find(|e| e.id == r.etape).map(|e| &e.fiche),
        (None, None) => Some(&e.fiche),
    };
    if let Some(fiche) = montree {
        super::revision::entiere(ui, entour.entieres, fiche, 320.);
    }
    if let Some(ecran) = &mut v.ecran {
        ui.label((t.image_propre)(&ecran.nom));
        ui.horizontal_wrapped(|ui| {
            if ecran.masque_a_controler() {
                ui.colored_label(j.erreur, tr().mode_operatoire.etats[3]);
                if ui.button(tr().mode_operatoire.masques).clicked() {
                    ecran.verifier_masques();
                }
            }
            commune = ui.button(t.image_commune).clicked();
        });
    } else if v.illustration.is_some() {
        ui.label(t.image_d_une_etape);
    } else if let Some(s) = &e.suivi {
        (entour.restants)(ui, &s.info);
    }
    if commune {
        v.ecran = None;
    }
    let mut choisie = None;
    ui.horizontal_wrapped(|ui| {
        ui.label(t.autre_image);
        choisie = super::revision::choix(ui, t.choisir_image, entour.inventaire);
        if v.ecran.is_none() {
            super::parcours::lien(
                ui,
                t.autre_etape,
                t.image_de_l_etape,
                &mut v.illustration,
                etapes,
                rang,
            );
        }
    });
    choisie
}

impl Dialogue {
    pub(super) fn choisir_langue(&mut self, ui: &mut egui::Ui) {
        if !self
            .etapes
            .iter()
            .any(|e| !e.parcours.traductions.is_empty())
        {
            self.atelier.langue = None;
            return;
        }
        let t = &tr().lecture_guide;
        let g = self.proposition();
        ui.horizontal_wrapped(|ui| {
            ui.strong(t.choisir_langue);
            ui.selectable_value(
                &mut self.atelier.langue,
                Some("original".into()),
                t.originale,
            );
            for code in LANGUES {
                let ok = g.as_ref().is_some_and(|g| g.lecture(Some(code)).is_some());
                ui.add_enabled_ui(ok, |ui| {
                    ui.selectable_value(
                        &mut self.atelier.langue,
                        Some(code.into()),
                        code.to_uppercase(),
                    )
                    .on_disabled_hover_text(t.langue_absente);
                });
            }
        });
        for code in LANGUES {
            let commencee = |e: &Etape| e.parcours.traductions.contains_key(code);
            if let Some(g) = &g
                && self.etapes.iter().any(commencee)
            {
                let rangs: Vec<_> = g.a_traduire(code).iter().map(|i| i + 1).collect();
                if !rangs.is_empty() {
                    ui.label((t.langue_attend)(&code.to_uppercase(), &rangs));
                }
            }
        }
        if let Some(g) = &g {
            for code in g.titres_a_traduire() {
                ui.label((t.titre_non_traduit)(&code.to_uppercase()));
            }
        }
        if !g.is_some_and(|g| g.lecture(self.atelier.langue.as_deref()).is_some()) {
            ui.label(t.manque_traduction);
        }
    }
    pub(super) fn export_pret(&self) -> bool {
        self.version_prete()
            && self.atelier.version.as_ref().is_none_or(|v| {
                !v.guide.multilingue() || v.guide.lecture(self.atelier.langue.as_deref()).is_some()
            })
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::{bibliotheque::Bibliotheque, composants::banc::Fenetre};
    use ccraft_coeur::ImageRvba;

    pub fn traduite(consigne: &str) -> Traduction {
        Traduction {
            application: "de".into(),
            consigne: consigne.into(),
            description: "Knopf".into(),
            ..Default::default()
        }
    }

    /// Un guide de trois étapes, gardé en révision ; les deux premières se lisent en allemand.
    pub struct Banc {
        pub dossier: PathBuf,
        pub configuration: Partage,
        pub inventaire: Inventaire,
        pub dialogue: Dialogue,
    }
    impl Banc {
        pub fn nouveau(nom: &str) -> Self {
            let nom = format!("ccraft-langues-{}-{nom}", std::process::id());
            let dossier = std::env::temp_dir().join(nom);
            let _ = fs::remove_dir_all(&dossier);
            fs::create_dir_all(&dossier).unwrap();
            let b = Bibliotheque::a(dossier.join("images"));
            let configuration = Partage::depuis(Ok(dossier.join("prive/configuration.json")));
            for i in 1..=4 {
                let image = ImageRvba::new(48, 32, [60 * i, 90, 30, 255].repeat(48 * 32)).unwrap();
                let provenance = ccraft_coeur::Provenance {
                    date: format!("2026-11-19T14:0{i}:00+01:00"),
                    application: None,
                    fenetre: None,
                };
                let quand = ccraft_coeur::Horodatage::new(2026, 11, 19, 14, i, 0).unwrap();
                b.ranger(&image, quand, provenance, &Tampon::AUCUN).unwrap();
            }
            let inventaire = b.inventaire();
            let etapes: Vec<_> = (inventaire.captures.iter().take(3))
                .enumerate()
                .map(|(i, f)| {
                    let mut e = Etape::nouvelle(f.clone(), f.nom.clone());
                    e.legende = format!("Consigne {}", i + 1);
                    e
                })
                .collect();
            let mut banc = Self {
                dossier,
                configuration,
                inventaire,
                dialogue: Dialogue::new(etapes),
            };
            banc.garder(false);
            for i in 0..2 {
                banc.traduire(i, |_| {});
            }
            banc
        }
        /// Écrit une révision et la rouvre, comme l'application.
        pub fn garder(&mut self, valider: bool) {
            let v = self.enregistrer(valider).unwrap();
            self.dialogue.ouvrir_version(v, &self.inventaire);
        }
        pub fn enregistrer(&self, valider: bool) -> Result<versions::Version, String> {
            let version = self.dialogue.atelier.version.as_ref();
            versions::sauver(
                &self.configuration,
                "g".into(),
                version.map(|v| v.guide.revision.clone()),
                versions::Titre {
                    texte: "Notice".into(),
                    traductions: self.dialogue.titres.clone(),
                },
                &self.dialogue.etapes,
                None,
                valider,
            )
        }
        pub fn traduire(&mut self, rang: usize, changer: impl FnOnce(&mut Traduction)) {
            let e = &mut self.dialogue.etapes[rang];
            let mut t = traduite(&format!("Schritt {}", rang + 1));
            changer(&mut t);
            let s = e.suivi.as_mut().unwrap();
            assert!(t.valider("de", &s.info));
            e.parcours.traductions.insert("de".into(), t);
            s.info.parcours = e.parcours.clone();
        }
    }
    impl Drop for Banc {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dossier);
        }
    }

    /// La rédaction allemande de la première étape, telle que l'atelier la montre.
    fn redaction<'a>(
        etapes: &'a [Etape],
        p: &'a mut Parcours,
        mut restants: impl FnMut(&mut egui::Ui, &ccraft_coeur::guide::Etape) + 'a,
    ) -> impl FnMut(&mut egui::Ui) + 'a {
        let mut edition = Edition {
            langue: LANGUES.iter().position(|c| *c == "de").unwrap(),
            ..Default::default()
        };
        let mut entieres = None;
        let mut titres = BTreeMap::new();
        let inventaire = Inventaire::default();
        move |ui| {
            let entour = Entour {
                titre: "Notice",
                titres: &mut titres,
                inventaire: &inventaire,
                entieres: super::super::revision::entieres(&mut entieres, ui.ctx()),
                restants: &mut restants,
            };
            edition.editer(ui, etapes, 0, p, entour);
        }
    }

    /// #307 : le titre se traduit dans l'atelier, se garde avec la révision, et sort traduit.
    /// Tant qu'il ne l'est pas, on le dit avant l'export.
    #[test]
    fn le_titre_se_traduit_dans_l_atelier_et_sort_traduit() {
        let t = &tr().lecture_guide;
        let mut b = Banc::nouveau("titre");
        b.traduire(2, |_| {});
        b.garder(false);
        let signal = (t.titre_non_traduit)("DE");
        let signale = |b: &mut Banc| {
            let mut f = Fenetre::nouvelle();
            f.passe(vec![], |ui| b.dialogue.choisir_langue(ui));
            f.affiche(&signal)
        };
        assert!(signale(&mut b));

        b.dialogue.atelier.parcours = Some(Default::default());
        let mut f = Fenetre::nouvelle();
        {
            let (d, inventaire, c) = (&mut b.dialogue, &b.inventaire, &b.configuration);
            let mut contenu = |ui: &mut egui::Ui| {
                d.suivre_parcours(ui.ctx(), inventaire, c);
            };
            f.passe(vec![], &mut contenu);
            f.cliquer(t.langues, &mut contenu);
            for _ in 0..10 {
                f.passe(vec![], &mut contenu);
            }
            f.cliquer("DE ✓", &mut contenu);
            f.passe(vec![], &mut contenu);
            assert!(f.affiche("Notice"), "le titre d'origine se lit à côté");
            // Le champ est sous son intitulé et le texte d'origine.
            let origine = f.texte("Notice").place;
            f.cliquer_a(origine.left_bottom() + egui::vec2(20., 14.), &mut contenu);
            f.passe(vec![egui::Event::Text("Anleitung".into())], &mut contenu);
            f.passe(vec![], &mut contenu);
            assert!(f.affiche(t.titre_a_revoir));
            f.cliquer(t.valider_titre, &mut contenu);
            f.passe(vec![], &mut contenu);
            assert!(f.affiche(t.titre_valide));
        }
        assert!(!signale(&mut b));
        b.dialogue.atelier.parcours = None;
        b.garder(false);
        for e in &mut b.dialogue.etapes {
            assert!(e.suivi.as_mut().unwrap().info.valider());
        }
        b.garder(true);
        assert!(b.dialogue.version_prete());
        let version = b.dialogue.atelier.version.as_ref().unwrap();
        let lecture = version.guide.lecture(Some("de")).unwrap();
        assert!(lecture.plan.texte.starts_with("# Anleitung\n"));

        // Retouché après la validation, le guide n'est plus celui qu'on a validé.
        b.dialogue.titres.get_mut("de").unwrap().texte.push('!');
        assert!(!b.dialogue.version_prete());
        assert!(signale(&mut b));
    }

    /// 119.3 : une langue grisée dit quelle étape l'attend.
    #[test]
    fn une_langue_incomplete_nomme_ses_etapes() {
        let mut b = Banc::nouveau("nommer");
        let mut f = Fenetre::nouvelle();
        f.passe(vec![], |ui| b.dialogue.choisir_langue(ui));
        let attendu = "DE attend l’étape 3.";
        assert!(f.textes.iter().any(|t| t.texte == attendu));
        b.traduire(2, |_| {});
        f.passe(vec![], |ui| b.dialogue.choisir_langue(ui));
        assert!(!f.textes.iter().any(|t| t.texte.starts_with("DE attend")));
    }

    /// 119.6 : l'écran allemand se choisit dans la bibliothèque, à la souris, et ne devient pas
    /// une étape. La révision le garde avec elle, l'allemand seul le montre.
    #[test]
    fn une_langue_montre_sa_capture_sans_etape_de_plus() {
        let t = &tr().lecture_guide;
        let mut b = Banc::nouveau("ecran");
        let autre = b.inventaire.captures[3].clone();
        b.dialogue.atelier.parcours = Some(Default::default());
        let mut f = Fenetre::nouvelle();
        {
            let (d, inventaire, c) = (&mut b.dialogue, &b.inventaire, &b.configuration);
            let mut contenu = |ui: &mut egui::Ui| {
                d.suivre_parcours(ui.ctx(), inventaire, c);
            };
            f.passe(vec![], &mut contenu);
            f.cliquer(t.langues, &mut contenu);
            for _ in 0..10 {
                f.passe(vec![], &mut contenu);
            }
            f.cliquer("DE ✓", &mut contenu);
            f.cliquer(t.choisir_image, &mut contenu);
            f.cliquer(&autre.nom, &mut contenu);
            f.passe(vec![], &mut contenu);
            assert!(f.affiche(&(t.image_propre)(&autre.nom)));
            assert!(f.affiche(t.revoir), "l'accord portait sur l'autre image");
            f.cliquer(t.confirmer_traduction, &mut contenu);
        }
        b.traduire(2, |_| {});
        b.garder(false);
        for e in &mut b.dialogue.etapes {
            assert!(e.suivi.as_mut().unwrap().info.valider());
        }
        b.garder(true);
        // La révision a sa copie : la capture peut quitter la bibliothèque.
        fs::remove_file(&autre.document).unwrap();
        fs::remove_file(&autre.visible).unwrap();
        assert!(b.dialogue.version_prete());

        let d = &b.dialogue;
        let version = d.atelier.version.as_ref().unwrap();
        let images = versions::images_validees(&d.etapes, &b.configuration).unwrap();
        let rouge = |langue: &str| -> Vec<u8> {
            let l = version.guide.lecture(Some(langue)).unwrap();
            assert_eq!(l.plan.images.len(), 3);
            (l.images.iter())
                .map(|i| {
                    let lue = super::super::parcours::illustration(&version.dossier, i).unwrap();
                    let png = ccraft_coeur::decoder_png(&images[&i.dossier]).unwrap();
                    assert_eq!(png.image.octets(), lue.octets());
                    lue.pixel(0, 0)[0]
                })
                .collect()
        };
        // Les captures se rangent de la plus récente à la plus ancienne.
        assert_eq!(rouge("original"), [240, 180, 120]);
        assert_eq!(rouge("de"), [60, 180, 120]);

        // Son fichier perdu, l'étape le dit au lieu de montrer une autre image.
        let dossier = version.dossier.clone();
        fs::remove_file(dossier.join(&d.etapes[0].id).join("de/rendu.png")).unwrap();
        let guide = version.guide.clone();
        let relue = versions::Version {
            dossier,
            guide,
            liens: vec![],
        };
        b.dialogue.ouvrir_version(relue, &b.inventaire);
        let suivi = b.dialogue.etapes[0].suivi.as_ref().unwrap();
        assert_eq!(
            suivi.incident,
            Some(ccraft_coeur::guide::Motif::InstantaneInvalide)
        );
        assert!(!b.dialogue.version_prete());
    }

    /// 119.6 : l'alerte demande une autre image. L'auteur l'a choisie : elle se tait.
    #[test]
    fn l_alerte_cesse_quand_la_langue_a_son_image() {
        let mut b = Banc::nouveau("alerte");
        let lues = |b: &Banc| {
            let mut f = Fenetre::nouvelle();
            let mut n = 0;
            let mut p = b.dialogue.etapes[0].parcours.clone();
            let mut contenu = redaction(&b.dialogue.etapes, &mut p, |_, _| n += 1);
            f.cliquer(tr().lecture_guide.langues, &mut contenu);
            for _ in 0..10 {
                f.passe(vec![], &mut contenu);
            }
            drop(contenu);
            n
        };
        assert!(lues(&b) > 0);
        let autre = &b.dialogue.etapes[1].suivi.as_ref().unwrap().info;
        let reference = ccraft_coeur::guide::parcours::Reference::de(autre);
        b.traduire(0, |t| t.illustration = Some(reference));
        assert_eq!(lues(&b), 0);
    }

    fn une_etape() -> Etape {
        let info: ccraft_coeur::guide::Etape = serde_json::from_value(serde_json::json!({
            "id": "a", "nom": "a", "legende": "", "source": "@revision",
            "capture": { "origine": "", "document": null, "rendu": "", "masques": 0 },
            "etat": "a_revoir", "approbation": null, "masque_verifie": null,
            "conflit": false, "ajout": null, "zone": null
        }))
        .unwrap();
        let fiche = versions::representation(Path::new(""), "a", true, None);
        let mut etape = Etape::nouvelle(fiche, "a".into());
        etape.suivi = Some(versions::Suivi {
            info,
            incident: None,
            numerotee: false,
        });
        etape
    }

    /// 119.3 : le second clic d'un double-clic tombe où était le premier. Il ne doit pas y
    /// trouver le retrait, et le retrait demande une réponse.
    #[test]
    fn valider_deux_fois_ne_retire_pas_la_traduction() {
        let t = &tr().lecture_guide;
        let etape = une_etape();
        let mut p = Parcours::default();
        let ecrite = ccraft_coeur::guide::langues::Traduction {
            application: "de".into(),
            consigne: "Klicke".into(),
            description: "Knopf".into(),
            ..Default::default()
        };
        p.traductions.insert("de".into(), ecrite);
        let mut f = Fenetre::nouvelle();
        let mut contenu = redaction(std::slice::from_ref(&etape), &mut p, |_, _| {});
        f.cliquer(t.langues, &mut contenu);
        for _ in 0..10 {
            f.passe(vec![], &mut contenu);
        }
        let ici = f.texte(t.confirmer_traduction).place.center();
        f.cliquer(t.confirmer_traduction, &mut contenu);
        f.passe(vec![], &mut contenu);
        assert!(f.affiche(t.relu));
        f.cliquer_a(ici, &mut contenu);
        f.passe(vec![], &mut contenu);
        assert!(f.affiche(t.relu), "la traduction a disparu");
        // Retirer pose sa question ; y renoncer garde tout, y répondre retire.
        f.cliquer(t.enlever, &mut contenu);
        f.passe(vec![], &mut contenu);
        assert!(f.affiche(t.relu), "retirée sans question");
        f.cliquer(t.enlever_non, &mut contenu);
        assert!(f.affiche(t.relu) && !f.affiche(t.enlever_question));
        f.cliquer(t.enlever, &mut contenu);
        f.cliquer(t.enlever_oui, &mut contenu);
        assert!(f.affiche(t.traduire));
    }

    /// L'état de chaque langue tient dans un signe : la police doit l'avoir, sinon « à
    /// traduire » n'est plus qu'un carré vide.
    #[test]
    fn l_etat_de_chaque_langue_se_montre_par_un_signe_de_la_police() {
        fn lire(forme: &egui::Shape, vers: &mut Vec<String>) {
            match forme {
                egui::Shape::Text(t) => vers.push(t.galley.text().to_owned()),
                egui::Shape::Vec(formes) => formes.iter().for_each(|f| lire(f, vers)),
                _ => {}
            }
        }
        let etape = une_etape();
        let mut parcours = Parcours::default();
        parcours
            .traductions
            .insert(LANGUES[0].into(), Default::default());

        let ctx = egui::Context::default();
        apparence::installer(&ctx);
        let mut contenu = redaction(std::slice::from_ref(&etape), &mut parcours, |_, _| {});
        let mut vus = vec![];
        // Le titre s'ouvre au clic : une passe pour le trouver, trois pour le presser.
        let mut clic = None;
        for passe in 0..12 {
            let evenements = match (passe, clic) {
                (1, Some(p)) => vec![egui::Event::PointerMoved(p)],
                (2 | 3, Some(pos)) => vec![egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: passe == 2,
                    modifiers: Default::default(),
                }],
                _ => vec![],
            };
            let entree = egui::RawInput {
                time: Some(f64::from(passe) * 0.2),
                events: evenements,
                ..Default::default()
            };
            let mut sortie = ctx.run_ui(entree, |ui| {
                let debut = ui.next_widget_position();
                contenu(ui);
                clic.get_or_insert(debut + egui::Vec2::new(40., 10.));
            });
            sortie.textures_delta.clear();
            vus.clear();
            for f in &sortie.shapes {
                lire(&f.shape, &mut vus);
            }
        }
        let police = egui::FontId::proportional(14.);
        for code in LANGUES {
            let code = code.to_uppercase();
            let bouton = vus.iter().find(|v| v.starts_with(&format!("{code} ")));
            let bouton = bouton.unwrap_or_else(|| panic!("{code} manque : {vus:?}"));
            let absents: String = bouton
                .chars()
                .filter(|c| !ctx.fonts_mut(|f| f.has_glyph(&police, *c)))
                .collect();
            assert_eq!(absents, "", "{bouton}");
        }
    }
}
