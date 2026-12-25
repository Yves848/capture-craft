//! Les outils de classement maniés dans la fenêtre : ce qui s'y lit, ce qui s'y clique, et
//! ce qui part vraiment à la corbeille.
#[cfg(test)]
pub(in crate::gestionnaire) mod tests {
    use super::super::*;
    use crate::gestionnaire::tests::{dossier, lire, ranger};

    /// Une corbeille qui retire vraiment les fichiers, et refuse après `reste` réussites.
    #[derive(Clone)]
    pub struct Panier {
        dossier: PathBuf,
        jetes: Arc<AtomicUsize>,
        reste: Arc<AtomicUsize>,
    }
    impl Panier {
        fn sous(racine: &Path) -> Self {
            let dossier = racine.with_extension("panier");
            let _ = std::fs::remove_dir_all(&dossier);
            std::fs::create_dir_all(&dossier).unwrap();
            Self {
                dossier,
                jetes: Arc::default(),
                reste: Arc::new(AtomicUsize::new(usize::MAX)),
            }
        }
    }
    impl Panier {
        pub fn jetes(&self) -> usize {
            self.jetes.load(Ordering::Relaxed)
        }
        fn refuser_apres(&self, n: usize) {
            self.reste.store(n, Ordering::Relaxed);
        }
    }
    impl Corbeille for Panier {
        fn jeter(&self, chemin: &Path) -> Result<(), String> {
            let Some(reste) = self.reste.load(Ordering::Relaxed).checked_sub(1) else {
                return Err("fichier verrouillé".into());
            };
            self.reste.store(reste, Ordering::Relaxed);
            let n = self.jetes.fetch_add(1, Ordering::Relaxed);
            std::fs::rename(chemin, self.dossier.join(n.to_string())).map_err(|e| e.to_string())
        }
    }

    /// La fenêtre de la bibliothèque, peinte dans 1 400 × 1 600 points.
    pub struct Fenetre {
        pub ctx: egui::Context,
        pub g: Gestionnaire,
        pub racine: PathBuf,
        pub panier: Panier,
        pub peints: Vec<(String, egui::Rect)>,
    }
    impl Fenetre {
        pub fn sur(racine: PathBuf) -> Self {
            let ctx = egui::Context::default();
            apparence::installer(&ctx);
            let configuration = Partage::depuis(Err("pas de configuration".into()));
            let mut g = Gestionnaire::new(&ctx, &racine, configuration);
            let panier = Panier::sous(&racine);
            g.corbeille = Box::new(panier.clone());
            lire(&mut g);
            Self {
                ctx,
                g,
                racine,
                panier,
                peints: vec![],
            }
        }
        pub fn passe(&mut self, evenements: Vec<egui::Event>) {
            self.passe_de(evenements, false);
        }
        /// Le bouton de fermeture de la fenêtre. Rend vrai si elle se ferme.
        pub fn fermer(&mut self) -> bool {
            self.passe_de(vec![], true)
        }
        fn passe_de(&mut self, evenements: Vec<egui::Event>, fermer: bool) -> bool {
            let mut entree = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1400., 1600.),
                )),
                events: evenements,
                ..Default::default()
            };
            if fermer {
                let fenetre = entree.viewports.entry(entree.viewport_id).or_default();
                fenetre.events.push(egui::ViewportEvent::Close);
            }
            let mut ouverte = true;
            let mut sortie = self.ctx.run_ui(entree, |ui| {
                ouverte = self.g.afficher(ui);
            });
            sortie.textures_delta.clear();
            fn textes(forme: &egui::Shape, vers: &mut Vec<(String, egui::Rect)>) {
                match forme {
                    egui::Shape::Text(t) => {
                        vers.push((t.galley.text().to_owned(), t.visual_bounding_rect()))
                    }
                    egui::Shape::Vec(v) => v.iter().for_each(|f| textes(f, vers)),
                    _ => {}
                }
            }
            self.peints.clear();
            for f in &sortie.shapes {
                textes(&f.shape, &mut self.peints);
            }
            !ouverte
        }
        pub fn montre(&self, morceau: &str) -> bool {
            self.peints.iter().any(|(t, _)| t.contains(morceau))
        }
        /// Clique le premier texte qui contient `morceau`, puis relit la bibliothèque.
        pub fn cliquer(&mut self, morceau: &str) {
            self.cliquer_ou(morceau, |places| places.next());
        }
        pub fn cliquer_le_dernier(&mut self, morceau: &str) {
            self.cliquer_ou(morceau, |places| places.last());
        }
        fn cliquer_ou(
            &mut self,
            morceau: &str,
            choisir: impl Fn(&mut dyn Iterator<Item = egui::Pos2>) -> Option<egui::Pos2>,
        ) {
            self.passe(vec![]);
            self.passe(vec![]);
            let mut places = (self.peints.iter())
                .filter(|(t, _)| t.contains(morceau))
                .map(|(_, r)| r.center());
            let pos = choisir(&mut places)
                .unwrap_or_else(|| panic!("« {morceau} » absent : {:?}", self.textes()));
            let bouton = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            self.passe(vec![egui::Event::PointerMoved(pos)]);
            self.passe(vec![bouton(true)]);
            self.passe(vec![bouton(false)]);
            lire(&mut self.g);
            self.passe(vec![]);
        }
        pub fn textes(&self) -> Vec<&str> {
            self.peints.iter().map(|(t, _)| t.as_str()).collect()
        }
        pub fn choisir(&mut self, v: &Path) {
            self.g.choisies = vec![v.to_owned()];
            self.passe(vec![]);
        }
        /// Suppr sur la capture, puis la confirmation si la fenêtre la demande.
        pub fn supprimer(&mut self, v: &Path) {
            self.choisir(v);
            self.g.faire(Geste::Jeter);
            lire(&mut self.g);
            self.passe(vec![]);
            if v.exists() && self.montre(tr().classement.corbeille) {
                self.cliquer(tr().classement.corbeille);
            }
        }
        pub fn finir(self) {
            let _ = std::fs::remove_dir_all(&self.racine);
            let _ = std::fs::remove_dir_all(&self.panier.dossier);
        }
    }

    /// Ajoute une flèche au document, comme un enregistrement de l'éditeur : la version d'avant
    /// et celle d'après entrent au registre.
    pub fn annoter(r: &Path, v: &Path) {
        let f = Fichiers::de(r, v).unwrap();
        catalogue::observer(r, &f, false).unwrap();
        let mut d =
            ccraft_coeur::Document::lire(&std::fs::read_to_string(&f.chemins[2]).unwrap()).unwrap();
        d.annotations.push(ccraft_coeur::Annotation::Fleche {
            de: ccraft_coeur::Point::new(0., 0.),
            vers: ccraft_coeur::Point::new(3., 2.),
            trace: ccraft_coeur::Trace {
                couleur: ccraft_coeur::Couleur::opaque(220, 30, 30),
                epaisseur: 1.,
            },
            milieu: None,
            double: false,
            profil: Default::default(),
            ombre: false,
        });
        std::fs::write(&f.chemins[2], d.ecrire()).unwrap();
        catalogue::observer(r, &f, false).unwrap();
    }
    fn lire_le_texte(r: &Path) {
        for fiche in Bibliotheque::a(r.to_owned()).inventaire().captures {
            bibliotheque::lire_le_texte(&fiche, &mut |_: &ccraft_coeur::ImageRvba| {
                Ok(ccraft_coeur::TexteReconnu::ranger([
                    ccraft_coeur::LigneLue {
                        texte: "Jeton".into(),
                        cadre: [0., 0., 3., 3.],
                        mots: vec![],
                    },
                ]))
            })
            .unwrap();
        }
    }

    /// ADR 0014 : une suppression interrompue se reprend, et reprend ce qui reste — dans la
    /// fenêtre, à quelque fichier qu'elle se soit arrêtée, annotée ou non.
    #[test]
    fn une_suppression_interrompue_se_reprend_dans_la_fenetre() {
        for annotee in [false, true] {
            for reussis in 0..4 {
                let r = dossier(&format!("reprise-{annotee}-{reussis}"));
                let v = ranger(&Bibliotheque::a(r.clone()), 5, "Terminal");
                lire_le_texte(&r);
                if annotee {
                    annoter(&r, &v);
                }
                let cas = format!("annotée {annotee}, {reussis} fichiers partis");
                let mut f = Fenetre::sur(r);
                f.panier.refuser_apres(reussis);
                f.supprimer(&v);
                assert_eq!(f.panier.jetes(), reussis, "{cas}");
                assert!(v.is_file(), "{cas} : l'image visible part en dernier");
                f.panier.refuser_apres(usize::MAX);
                f.supprimer(&v);
                assert_eq!(f.panier.jetes(), 4, "{cas} : {:?}", f.textes());
                let i = f.g.inventaire.as_ref().unwrap();
                assert!(i.captures.is_empty() && i.orphelines.is_empty(), "{cas}");
                f.finir();
            }
        }
    }

    /// La version que l'annotation remplace d'elle-même n'est gardée nulle part : elle ne retient
    /// pas la capture. Une version que quelqu'un a conservée la retient.
    #[test]
    fn annoter_ne_ferme_pas_la_corbeille_conserver_une_version_si() {
        let r = dossier("versions-et-corbeille");
        let b = Bibliotheque::a(r.clone());
        let (annotee, gardee) = (ranger(&b, 5, "Terminal"), ranger(&b, 6, "Mail"));
        annoter(&r, &annotee);
        catalogue::observer(&r, &Fichiers::de(&r, &gardee).unwrap(), true).unwrap();
        annoter(&r, &gardee);
        let mut f = Fenetre::sur(r);
        f.supprimer(&gardee);
        assert_eq!(f.panier.jetes(), 0);
        assert!(gardee.is_file());
        f.supprimer(&annotee);
        assert_eq!(f.panier.jetes(), 3, "{:?}", f.textes());
        assert!(!annotee.exists());
        f.finir();
    }

    pub fn lier(r: &Path, v: &Path, document: PathBuf) {
        let f = Fichiers::de(r, v).unwrap();
        let version = catalogue::Index::default().mettre_a_jour(&f, false).version;
        let usage = Usage {
            document,
            lieu: "3".into(),
            genre: Lien::Guide,
            version,
            approuve: None,
        };
        catalogue::rattacher(r, &f, usage).unwrap();
    }

    /// Chaque blocage dit son motif, et rien d'autre que lui.
    #[test]
    fn le_bilan_nomme_ce_qui_retient_la_capture() {
        let r = dossier("motifs");
        let b = Bibliotheque::a(r.clone());
        let noms = [
            "Favorite", "Pile", "Autre", "Version", "Rompu", "Usage", "Voisin",
        ];
        let v: Vec<_> = (0u8..).zip(noms).map(|(n, a)| ranger(&b, n, a)).collect();
        let fichiers = |v: &Path| Fichiers::de(&r, v).unwrap();
        catalogue::modifier(&r, |reg| {
            reg.suivi(&fichiers(&v[0]).cle).infos.favori = true;
            reg.empiler(&[&v[1], &v[2]].map(|v| reg.identite(&fichiers(v).cle)));
            Ok(())
        })
        .unwrap();
        catalogue::observer(&r, &fichiers(&v[3]), true).unwrap();
        lier(&r, &v[4], r.join("parti.json"));
        let guide = r.join("guide.json");
        std::fs::write(&guide, b"{}").unwrap();
        lier(&r, &v[5], guide);
        std::fs::write(v[6].with_extension("json"), b"{}").unwrap();
        let t = &tr().classement;
        let attendus = [
            (&v[0], t.motif_favorite),
            (&v[2], t.motif_pile),
            (&v[3], t.motif_version),
            (&v[4], t.motif_lien),
            (&v[5], t.motif_utilisee),
            (&v[6], t.motif_voisin),
        ];
        let mut f = Fenetre::sur(r.clone());
        f.g.classement.deplie = true;
        f.g.invalidation();
        for (capture, motif) in attendus {
            f.supprimer(capture);
            assert!(capture.is_file());
            for (_, m) in attendus {
                assert_eq!(f.montre(m), m == motif, "{motif} : {:?}", f.textes());
            }
        }
        assert_eq!(f.panier.jetes(), 0);
        f.finir();
    }

    /// Un lien rompu se retire après confirmation, et rend sa liberté à la capture. Un lien
    /// vers un document présent ne se retire pas : il l'utilise encore.
    #[test]
    fn un_lien_rompu_se_retire_un_lien_vivant_non() {
        let r = dossier("lien-rompu");
        let v = ranger(&Bibliotheque::a(r.clone()), 5, "Terminal");
        let guide = r.join("guide.json");
        std::fs::write(&guide, b"{}").unwrap();
        lier(&r, &v, guide.clone());
        let mut f = Fenetre::sur(r.clone());
        f.choisir(&v);
        f.g.classement.outil = Some(Outil::Suivi);
        f.passe(vec![]);
        let t = &tr().classement;
        assert!(!f.montre(t.detacher), "le guide l'utilise encore");
        std::fs::remove_file(&guide).unwrap();
        f.cliquer(t.detacher);
        let liens = || {
            catalogue::lire(&r)
                .unwrap()
                .fiches
                .values()
                .next()
                .unwrap()
                .usages
                .len()
        };
        assert_eq!(liens(), 1, "rien avant la confirmation");
        // Le document revient entre-temps : le lien reste.
        std::fs::write(&guide, b"{}").unwrap();
        f.passe(vec![]);
        assert!(!f.montre(t.detacher_confirmer));
        std::fs::remove_file(&guide).unwrap();
        f.cliquer(t.detacher);
        f.cliquer(t.detacher_confirmer);
        assert_eq!(liens(), 0);
        f.supprimer(&v);
        assert_eq!(f.panier.jetes(), 3, "{:?}", f.textes());
        f.finir();
    }

    /// Une version conservée se libère d'un geste ; son image part à la corbeille.
    #[test]
    fn une_version_conservee_se_libere() {
        let r = dossier("version-liberee");
        let v = ranger(&Bibliotheque::a(r.clone()), 5, "Terminal");
        catalogue::observer(&r, &Fichiers::de(&r, &v).unwrap(), true).unwrap();
        annoter(&r, &v);
        let mut f = Fenetre::sur(r);
        f.choisir(&v);
        f.g.classement.outil = Some(Outil::Suivi);
        f.cliquer(tr().classement.liberer);
        assert_eq!(f.panier.jetes(), 1);
        assert!(!f.montre(tr().classement.liberer));
        f.supprimer(&v);
        assert_eq!(f.panier.jetes(), 4, "{:?}", f.textes());
        f.finir();
    }

    /// Une capture annotée dont l'image visible a disparu n'est retenue par rien d'autre que ses
    /// vraies protections : ses originaux partent, et sa fiche avec eux.
    #[test]
    fn les_originaux_d_une_capture_annotee_partent_aussi() {
        let r = dossier("orpheline-annotee");
        let b = Bibliotheque::a(r.clone());
        let (libre, liee) = (ranger(&b, 5, "Terminal"), ranger(&b, 6, "Mail"));
        let guide = r.join("guide.json");
        std::fs::write(&guide, b"{}").unwrap();
        annoter(&r, &libre);
        lier(&r, &liee, guide);
        std::fs::remove_file(&libre).unwrap();
        std::fs::remove_file(&liee).unwrap();
        let mut f = Fenetre::sur(r.clone());
        f.g.faire(Geste::JeterLesOrphelines);
        lire(&mut f.g);
        assert_eq!(f.panier.jetes(), 2);
        assert_eq!(f.g.inventaire.as_ref().unwrap().orphelines.len(), 1);
        assert_eq!(catalogue::lire(&r).unwrap().fiches.len(), 1);
        f.finir();
    }

    /// Le pied compte ce que la grille montre, dès qu'un filtre joue : favoris, critère ou
    /// texte, dans la fenêtre comme dans le tiroir.
    #[test]
    fn le_compteur_suit_les_filtres() {
        let r = dossier("compteur");
        let b = Bibliotheque::a(r.clone());
        let v = ranger(&b, 5, "Terminal");
        ranger(&b, 6, "Mail");
        ranger(&b, 7, "Notes");
        let mut f = Fenetre::sur(r.clone());
        let t = &tr().bibliotheque;
        let compte = |n| format!("{}{}", (t.nombre_de_captures)(3), (t.affichees)(n));
        f.passe(vec![]);
        assert!(f.montre(&(t.nombre_de_captures)(3)) && !f.montre(&compte(3)));
        f.cliquer(tr().classement.favoris);
        assert!(f.montre(&compte(0)), "{:?}", f.textes());
        catalogue::modifier(&r, |reg| {
            reg.suivi(&Fichiers::de(&r, &v).unwrap().cle).infos.favori = true;
            Ok(())
        })
        .unwrap();
        f.g.relire();
        lire(&mut f.g);
        f.passe(vec![]);
        assert!(f.montre(&compte(1)), "{:?}", f.textes());
        f.g.forme = Forme::Tiroir;
        assert_eq!(
            f.g.nombre_montre(f.g.inventaire.as_ref().unwrap()),
            compte(1)
        );
        f.finir();
    }

    fn regle(nom: &str, projet: &str, active: bool) -> Regle {
        Regle {
            nom: nom.into(),
            test: Criteres::default(),
            faire: Modification {
                projet: Some(projet.into()),
                ..Default::default()
            },
            active,
        }
    }
    fn poser_les_regles(r: &Path, regles: [Regle; 3]) {
        catalogue::modifier(r, |reg| {
            reg.regles = regles.into();
            Ok(())
        })
        .unwrap();
    }

    /// Deux règles contraires sur une même capture : le bilan les nomme, avec leur rang.
    #[test]
    fn un_conflit_nomme_ses_regles() {
        let r = dossier("conflit-nomme");
        let v = ranger(&Bibliotheque::a(r.clone()), 5, "Terminal");
        let regles = [
            regle("Incidents", "Support", true),
            regle("Dormante", "Archive", false),
            regle("Clients", "Vente", true),
        ];
        poser_les_regles(&r, regles);
        let mut f = Fenetre::sur(r);
        f.choisir(&v);
        f.g.classement.outil = Some(Outil::Classer);
        f.passe(vec![]);
        f.g.simuler(true);
        f.passe(vec![]);
        assert!(f.montre("1. Incidents, 3. Clients"), "{:?}", f.textes());
        assert!(!f.montre("Dormante"));
        f.finir();
    }

    /// Une règle réactivée garde son rang : l'ordre affiché est celui que la personne a choisi.
    #[test]
    fn une_regle_reactivee_garde_son_rang() {
        let r = dossier("rang-garde");
        let v = ranger(&Bibliotheque::a(r.clone()), 5, "Terminal");
        let regles = [
            regle("Première", "Support", false),
            regle("Deuxième", "Vente", true),
            regle("Troisième", "Vente", true),
        ];
        poser_les_regles(&r, regles);
        let mut f = Fenetre::sur(r.clone());
        f.choisir(&v);
        f.g.classement.outil = Some(Outil::Classer);
        let t = &tr().classement;
        f.cliquer(t.regles);
        for _ in 0..30 {
            f.passe(vec![]);
        }
        // La seule règle éteinte porte « Activer » ; sa simulation nomme les deux autres.
        f.cliquer(t.activer);
        assert!(
            f.montre("1. Première, 2. Deuxième, 3. Troisième"),
            "{:?}",
            f.textes()
        );
        f.cliquer_le_dernier(t.activer);
        let reg = catalogue::lire(&r).unwrap();
        let noms: Vec<_> = reg
            .regles
            .iter()
            .map(|g| (g.nom.as_str(), g.active))
            .collect();
        assert_eq!(
            noms,
            [("Première", true), ("Deuxième", true), ("Troisième", true)]
        );
        f.finir();
    }

    /// À la prise, deux règles contraires laissent la capture où elle est, et la prise le dit.
    /// Une règle qui s'applique n'a rien à dire.
    #[test]
    fn une_prise_dit_les_regles_qui_se_contredisent() {
        let r = dossier("conflit-a-la-prise");
        let b = Bibliotheque::a(r.clone());
        let entree = |v: PathBuf| bibliotheque::entree_de_l_image(&v);
        std::fs::create_dir_all(&r).unwrap();
        let mut regles = [
            regle("Incidents", "Support", true),
            regle("Dormante", "Archive", false),
            regle("Clients", "Vente", true),
        ];
        poser_les_regles(&r, regles.clone());
        let v = ranger(&b, 5, "Terminal");
        assert!(v.starts_with(r.join("2026-11")), "{v:?}");
        let dit = b.regles_sans_effet(&entree(v)).unwrap();
        assert!(dit.contains("1. Incidents, 3. Clients"), "{dit}");
        regles[2].active = false;
        poser_les_regles(&r, regles);
        let v = ranger(&b, 6, "Terminal");
        assert!(v.starts_with(r.join("Support")), "{v:?}");
        assert_eq!(b.regles_sans_effet(&entree(v)), None);
        let _ = std::fs::remove_dir_all(&r);
    }
}
