//! Les modèles d'un projet, du bouton au fichier (ADR 0082) : ce qui s'écrit, ce qui ne
//! s'écrit pas, et ce que l'écran en dit.
#[cfg(test)]
mod tests {
    use super::super::{
        essais::tests::{Table, image, source, titre},
        rangement::{Modele, Rayon, Refus},
        *,
    };
    use std::fs;

    /// Une bibliothèque jetable.
    struct Biblio(PathBuf);
    impl Biblio {
        fn nouvelle(nom: &str) -> Self {
            let d = std::env::temp_dir().join(format!("ccraft-k-{nom}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            fs::create_dir_all(&d).unwrap();
            Self(d)
        }
        fn rayon(&self, projet: &str) -> Rayon {
            Rayon {
                racine: self.0.clone(),
                projet: projet.into(),
            }
        }
        fn lire(&self, projet: &str) -> Vec<Modele> {
            self.rayon(projet).lire().unwrap()
        }
        fn noms(&self, projet: &str) -> Vec<String> {
            self.lire(projet).into_iter().map(|m| m.nom).collect()
        }
        /// Tout ce que contient la bibliothèque, chemins et octets.
        fn tout(&self) -> Vec<(PathBuf, Vec<u8>)> {
            let mut vus = vec![];
            let mut a_lire = vec![self.0.clone()];
            while let Some(d) = a_lire.pop() {
                for e in fs::read_dir(d).unwrap() {
                    let p = e.unwrap().path();
                    if p.is_dir() {
                        vus.push((p.clone(), vec![]));
                        a_lire.push(p);
                    } else {
                        // Windows refuse de lire un verrou tenu. Il est vide, un modèle ne l'est pas.
                        vus.push((p.clone(), fs::read(&p).unwrap_or_default()));
                    }
                }
            }
            vus.sort();
            vus
        }
    }
    impl Drop for Biblio {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    /// Une fenêtre du Studio sur le projet `projet`, l'onglet Charte ouvert.
    fn fenetre(b: &Biblio, projet: &str, captures: usize) -> Table {
        let mut f = Table::avec(captures);
        f.a.bibliotheque = Some(b.0.clone());
        f.a.projet.actuel.projet = projet.into();
        f.a.panneau = Panneau::Charte;
        f.passe(vec![]);
        f.passe(vec![]);
        f
    }
    impl Table {
        /// Remplace le contenu du champ que suit le libellé `nom`.
        fn taper(&mut self, nom: &str, texte: &str) {
            self.passe(vec![]);
            let ou = self.peints.iter().rev().find(|(t, _)| t == nom);
            let ou = ou.unwrap_or_else(|| panic!("« {nom} » absent : {:?}", self.textes()));
            self.poser(&[ou.1.right_center() + Vec2::new(40., 0.)]);
            let touche = egui::Event::Key {
                key: egui::Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            };
            self.passe(vec![touche]);
            self.passe(vec![egui::Event::Text(texte.into())]);
        }
        fn ranger(&mut self, nom: &str, categorie: &str) {
            let t = &tr().studio;
            self.cliquer(t.modele_ranger);
            self.taper(t.nom, nom);
            self.taper(t.categorie, categorie);
            self.cliquer(t.modele_ranger);
            self.passe(vec![]);
        }
    }
    const VERT: Couleur = Couleur {
        r: 20,
        v: 160,
        b: 90,
        a: 255,
    };

    /// Ranger, retrouver après un redémarrage, puis en tirer une composition : la charte et la
    /// mise en page suivent, et rien de l'annonce qui les a inspirées n'est dans le fichier.
    #[test]
    fn un_modele_se_range_se_retrouve_et_ressert_sans_rien_emporter() {
        let t = &tr().studio;
        let b = Biblio::nouvelle("cycle");
        let mut f = fenetre(&b, "Acme", 2);
        assert!(f.montre(t.modeles) && f.montre(t.aucun_modele));
        assert!(b.tout().is_empty(), "regarder n'écrit rien");
        let s = &mut f.a.projet.actuel;
        s.nom = "annonce-secrete".into();
        s.charte.couleurs[0] = VERT;
        s.charte.fond = Fond::Uni;
        s.ajouter(0, Nature::Titre, titre("Rachat de Globex"));
        s.pages[0].blocs[0].adresse = "intranet.test".into();
        s.pages[0].blocs[0].contenus[0].alternatif = "Marge nette".into();
        s.ressources[0].chemin = "/dossier/prive/vue.png".into();
        f.valider();
        let ancienne = f.a.projet.actuel.clone();
        f.a.projet.modifier(Composition {
            nom: "suivante".into(),
            ..ancienne
        });
        f.valider();
        f.a.modifie = true;
        f.a.signatures = f.a.dates();
        let avant = f.a.projet.clone();
        f.ranger("annonce", "lancements");
        assert!(f.a.projet == avant, "l'annonce ne change pas");
        assert!(f.a.modifie && f.valides() == 6);
        let [m] = &b.lire("Acme")[..] else {
            panic!("{:?}", b.noms("Acme"))
        };
        let fin = Path::new(".classement/modeles/Acme/lancements/annonce.json");
        assert_eq!(m.chemin, b.0.join(fin));
        let ecrit = fs::read_to_string(&m.chemin).unwrap();
        for secret in [
            "Globex",
            "intranet",
            "Marge",
            "/dossier",
            "vue.png",
            "secrete",
            "suivante",
            &avant.actuel.ressources[0].empreinte,
        ] {
            assert!(!ecrit.contains(secret), "{secret} : {ecrit}");
        }
        let lu = Projet::lire(&ecrit).unwrap();
        assert!(lu.passe.is_empty() && lu.futur.is_empty());
        for attendu in ["lancements", "annonce", &(t.revision)(1)] {
            assert!(f.montre(attendu), "{attendu} : {:?}", f.textes());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let droits = |p: &Path| fs::metadata(p).unwrap().permissions().mode() & 0o077;
            assert_eq!([&m.chemin, m.chemin.parent().unwrap()].map(droits), [0, 0]);
        }

        // Une autre fenêtre, plus tard.
        let fichiers = b.tout();
        let mut f = fenetre(&b, "Acme", 1);
        assert!(f.montre("annonce"), "{:?}", f.textes());
        f.cliquer(t.modele_utiliser);
        let s = &f.a.projet.actuel;
        assert_eq!((s.projet.as_str(), s.nom.as_str()), ("Acme", "visuel"));
        assert_eq!((s.modele.as_str(), s.revision_modele), ("annonce", 1));
        assert_eq!(s.charte, avant.actuel.charte);
        let natures = |s: &Composition| -> Vec<_> {
            s.pages[0]
                .blocs
                .iter()
                .map(|b| (b.nature, b.cadre))
                .collect()
        };
        assert_eq!(natures(s), natures(&avant.actuel));
        assert!(s.ressources.is_empty());
        assert!(
            f.a.projet.passe.is_empty(),
            "l'ancienne n'est pas dans l'historique"
        );
        assert!(!f.a.modifie);
        f.a.projet.actuel.charte.marge += 5;
        assert_eq!(b.tout(), fichiers, "utiliser un modèle ne l'écrit pas");
    }

    /// Le modèle change par un geste exprès, et sa révision le dit. L'annonce déjà validée
    /// garde sa charte, sa révision et ses accords.
    #[test]
    fn modifier_un_modele_ne_touche_pas_ce_qui_en_est_sorti() {
        let t = &tr().studio;
        let b = Biblio::nouvelle("revision");
        let vue = b.0.join("vue.png");
        fs::write(
            &vue,
            ccraft_coeur::encoder_png(&image(320, 200, 9, None)).unwrap(),
        )
        .unwrap();
        fenetre(&b, "Acme", 1).ranger("annonce", "");
        let mut f = fenetre(&b, "Acme", 0);
        f.cliquer(t.modele_utiliser);
        let (ctx, id) = (f.ctx.clone(), f.a.projet.actuel.pages[0].blocs[0].id);
        f.a.charger(&ctx, Fichier::Localiser(id), &vue).unwrap();
        f.a.projet.actuel.langues = vec!["fr".into()];
        f.a.projet.actuel.pages[0].blocs[0].contenus[0].confirme = true;
        f.valider();
        let production = b.0.join("production.json");
        f.a.charger(&ctx, Fichier::Sauver, &production).unwrap();
        let livree = fs::read(&production).unwrap();

        let mut g = fenetre(&b, "Acme", 0);
        g.cliquer(t.modele_modifier);
        g.passe(vec![]);
        assert!(
            g.montre(&(t.modele_ouvert)("annonce", 1)),
            "{:?}",
            g.textes()
        );
        g.a.projet.actuel.charte.couleurs[0] = VERT;
        g.passe(vec![]);
        g.cliquer(t.modele_enregistrer);
        g.passe(vec![]);
        let m = &b.lire("Acme")[0];
        assert_eq!(m.revision(), 2);
        assert_eq!(m.composition.as_ref().unwrap().charte.couleurs[0], VERT);
        assert!(g.montre(&(t.modele_ouvert)("annonce", 2)));
        assert!(!g.a.modifie, "tout est dans le modèle");
        // Sans changement, pas de révision de plus.
        assert_eq!(
            b.rayon("Acme")
                .reviser(m, &g.a.projet.actuel)
                .unwrap()
                .revision(),
            2
        );
        // Un essai de texte n'y entre pas : la fenêtre le garde pour non enregistré.
        g.a.projet.actuel.ajouter(0, Nature::Titre, titre("Essai"));
        g.passe(vec![]);
        g.cliquer(t.modele_enregistrer);
        g.passe(vec![]);
        assert_eq!(b.lire("Acme")[0].revision(), 3);
        assert!(g.a.modifie, "fermer perdrait le texte sans le dire");

        assert!(fs::read(&production).unwrap() == livree);
        let mut f = fenetre(&b, "Acme", 0);
        f.a.charger(&ctx, Fichier::Ouvrir, &production).unwrap();
        let s = &f.a.projet.actuel;
        assert_eq!((s.modele.as_str(), s.revision_modele), ("annonce", 1));
        assert_ne!(s.charte.couleurs[0], VERT);
        assert_eq!(f.valides(), 3);
    }

    /// Un nom déjà pris se refuse et se dit, dans une autre casse ou une autre catégorie
    /// aussi : une production ne retient que le nom. Dupliquer en trouve un libre.
    #[test]
    fn un_nom_deja_pris_n_ecrase_rien() {
        let t = &tr().studio;
        let b = Biblio::nouvelle("noms-pris");
        let mut f = fenetre(&b, "Acme", 1);
        f.ranger("annonce", "");
        let avant = b.tout();
        f.a.projet.actuel.charte.marge += 9;
        for (nom, categorie) in [("annonce", ""), ("Annonce", ""), ("ANNONCE", "")] {
            f.ranger(nom, categorie);
            assert!(f.montre(t.modele_pris), "{nom} : {:?}", f.textes());
            assert_eq!(b.tout(), avant, "{nom}");
            f.cliquer(t.modele_renoncer);
        }
        f.ranger("annonce", "salons");
        assert!(f.montre(t.modele_pris));
        assert_eq!(b.noms("Acme"), ["annonce"]);
        f.cliquer(t.modele_renoncer);
        f.cliquer(t.copier);
        f.cliquer(t.copier);
        assert_eq!(b.noms("Acme"), ["annonce", "annonce-2", "annonce-3"]);
        assert!(b.tout().iter().any(|f| avant.contains(f)));

        // Renommer passe par la même règle, sans toucher au contenu.
        let r = b.rayon("Acme");
        let [un, deux, _] = &b.lire("Acme")[..] else {
            panic!()
        };
        assert_eq!(r.classer(deux, "ANNONCE", "").err(), Some(Refus::Pris));
        let n = r.classer(deux, "Salon", "salons").unwrap();
        assert_eq!(
            (n.nom.as_str(), n.empreinte),
            ("Salon", deux.empreinte.clone())
        );
        assert_eq!(n.composition.unwrap().modele, "Salon");
        // La casse seule se change ; une catégorie déjà là se reprend comme elle s'écrit.
        let n = r.classer(un, "Annonce", "SALONS").unwrap();
        assert_eq!(n.chemin.parent().unwrap().file_name().unwrap(), "salons");
        // La dernière sortie d'une catégorie l'emporte avec elle.
        for m in b.lire("Acme") {
            r.classer(&m, &m.nom, "").unwrap();
        }
        let vus: Vec<_> = b
            .lire("Acme")
            .into_iter()
            .map(|m| (m.nom, m.categorie))
            .collect();
        let seul = |n: &str| (n.to_owned(), None);
        assert_eq!(vus, [seul("Annonce"), seul("annonce-3"), seul("Salon")]);
        assert!(!b.0.join(".classement/modeles/Acme/salons").exists());
        // Cinquante-six caractères, le plus long des noms admis.
        let long = "a".repeat(56);
        r.ranger(&f.a.projet.actuel, &long, "").unwrap();
        let m = b.lire("Acme").into_iter().find(|m| m.nom == long).unwrap();
        r.dupliquer(&m).unwrap();
        assert!(b.noms("Acme").contains(&format!("{}-2", "a".repeat(54))));
    }

    /// Deux fenêtres modifient le même modèle : la seconde l'apprend, et n'écrit pas par-dessus.
    #[test]
    fn ce_qu_une_autre_fenetre_a_change_se_voit() {
        let t = &tr().studio;
        let b = Biblio::nouvelle("deux-fenetres");
        fenetre(&b, "Acme", 1).ranger("annonce", "");
        let ouvrir = || {
            let mut f = fenetre(&b, "Acme", 0);
            f.cliquer(t.modele_modifier);
            f.passe(vec![]);
            f
        };
        let (mut f, mut g) = (ouvrir(), ouvrir());
        let lu = b.lire("Acme").remove(0);
        g.a.projet.actuel.charte.couleurs[0] = VERT;
        f.a.projet.actuel.charte.marge += 9;
        f.passe(vec![]);
        g.passe(vec![]);
        g.cliquer(t.modele_enregistrer);
        g.passe(vec![]);
        let avant = b.tout();
        // `f` n'a pas encore relu le dossier.
        let r = b.rayon("Acme");
        let a_moi = &f.a.projet.actuel;
        assert_eq!(r.reviser(&lu, a_moi).err(), Some(Refus::Change));
        assert_eq!(r.dupliquer(&lu).err(), Some(Refus::Change));
        assert_eq!(r.classer(&lu, "autre", "").err(), Some(Refus::Change));
        assert_eq!(b.tout(), avant);
        std::thread::sleep(Duration::from_millis(800));
        f.passe(vec![]);
        f.passe(vec![]);
        assert!(f.montre(t.modele_change), "{:?}", f.textes());
        assert!(f.montre(&(t.revision)(2)) && !f.montre(t.modele_enregistrer));
        // Son travail n'est pas perdu pour autant.
        f.ranger("la-mienne", "");
        assert_eq!(b.noms("Acme"), ["annonce", "la-mienne"]);

        // Pendant qu'une instance écrit, l'autre attend son tour au lieu de croiser.
        let avant = b.tout();
        let tenu = crate::catalogue::verrou(&b.0.join(".classement"), "modeles.ecriture").unwrap();
        assert_eq!(r.ranger(a_mienne(&f), "x", "").err(), Some(Refus::Occupe));
        assert_eq!(b.tout(), avant);
        drop(tenu);
        r.ranger(a_mienne(&f), "x", "").unwrap();
    }
    fn a_mienne(f: &Table) -> &Composition {
        &f.a.projet.actuel
    }

    /// Aucun nom ne sort du dossier, sur aucun des trois systèmes.
    #[test]
    fn un_nom_ne_mene_nulle_part_ailleurs() {
        let t = &tr().studio;
        let b = Biblio::nouvelle("noms");
        let mut f = fenetre(&b, "Acme", 1);
        let s = f.a.projet.actuel.clone();
        let r = b.rayon("Acme");
        let long = "a".repeat(57);
        for nom in ["", "..", "../x", "a/b", r"a\b", "CON", "nul", "été", &long] {
            assert_eq!(r.ranger(&s, nom, "").err(), Some(Refus::Nom), "{nom}");
            if !nom.is_empty() {
                assert_eq!(r.ranger(&s, "x", nom).err(), Some(Refus::Nom), "{nom}");
            }
        }
        for projet in ["..", "a/b", "CON", "com1"] {
            let r = b.rayon(projet);
            assert_eq!(r.ranger(&s, "x", "").err(), Some(Refus::Projet), "{projet}");
        }
        assert!(b.tout().is_empty());
        // À l'écran, le refus vient avant le clic, avec sa raison.
        f.ranger("Été", "");
        assert!(
            f.montre(t.modele_nom) && b.tout().is_empty(),
            "{:?}",
            f.textes()
        );

        // `Acme` et `acme` ne font qu'un dossier sous macOS et Windows : partout, alors.
        r.ranger(&s, "un", "").unwrap();
        b.rayon("ACME").ranger(&s, "deux", "").unwrap();
        assert_eq!(b.noms("acme"), ["deux", "un"]);
        let projets = fs::read_dir(b.0.join(".classement/modeles")).unwrap();
        assert_eq!(projets.count(), 1);
        #[cfg(unix)]
        {
            // Un lien posé à la place du projet ne mène pas l'écriture dehors.
            let dehors = Biblio::nouvelle("dehors");
            let lien = b.0.join(".classement/modeles/Globex");
            std::os::unix::fs::symlink(&dehors.0, lien).unwrap();
            let globex = b.rayon("Globex");
            assert_eq!(globex.ranger(&s, "x", "").err(), Some(Refus::Disque));
            assert_eq!(globex.lire().err(), Some(Refus::Disque));
            assert!(dehors.tout().is_empty());
        }
        // Un partage débranché n'est pas un projet sans modèle.
        let absente = Rayon {
            racine: b.0.join("ailleurs"),
            projet: "Acme".into(),
        };
        assert_eq!(absente.lire().err(), Some(Refus::Bibliotheque));
        assert_eq!(absente.ranger(&s, "x", "").err(), Some(Refus::Bibliotheque));
        assert!(!absente.racine.exists());
    }

    /// Sous le profil Confidentiel, rien ne s'écrit, pas même un dossier ou un verrou, et
    /// l'écran dit pourquoi. Un modèle déjà rangé peut servir.
    #[test]
    fn le_profil_confidentiel_n_ecrit_aucun_modele() {
        let t = &tr().studio;
        let b = Biblio::nouvelle("confidentiel");
        let mut f = fenetre(&b, "Acme", 1);
        f.a.prive = true;
        f.passe(vec![]);
        assert!(f.montre(t.modele_prive), "{:?}", f.textes());
        f.cliquer(t.modele_ranger);
        f.passe(vec![]);
        assert!(!f.montre(t.modele_sans_contenu), "le bouton ne répond pas");
        assert!(b.tout().is_empty());

        fenetre(&b, "Acme", 1).ranger("annonce", "");
        let avant = b.tout();
        let mut f = fenetre(&b, "Acme", 1);
        f.a.prive = true;
        for geste in [t.modele_modifier, t.copier, t.modele_classer] {
            f.cliquer(geste);
            f.passe(vec![]);
            assert!(!f.montre(&(t.modele_ouvert)("annonce", 1)), "{geste}");
            assert!(!f.montre(t.accepter), "{geste}");
        }
        f.cliquer(t.modele_utiliser);
        assert_eq!(f.a.projet.actuel.modele, "annonce");
        assert_eq!(b.tout(), avant);

        // Le profil choisi pendant la frappe arrête l'écriture au dernier moment.
        let mut f = fenetre(&b, "Acme", 1);
        f.cliquer(t.modele_ranger);
        f.taper(t.nom, "autre");
        f.a.prive = true;
        f.cliquer(t.modele_ranger);
        f.passe(vec![]);
        assert_eq!(b.tout(), avant);
    }

    /// Un fichier que cette version ne lit pas se montre, dit pourquoi, et reste tel quel. Les
    /// autres modèles se voient toujours.
    #[test]
    fn un_modele_illisible_n_en_cache_aucun_autre() {
        let t = &tr().studio;
        let b = Biblio::nouvelle("illisible");
        fenetre(&b, "Acme", 1).ranger("annonce", "");
        let d = b.0.join(".classement/modeles/Acme");
        let futur = fs::read_to_string(d.join("annonce.json")).unwrap();
        let futur = futur.replace("\"version\": 1", "\"version\": 2");
        fs::write(d.join("futur.json"), futur).unwrap();
        fs::write(d.join("casse.json"), "{ pas du json").unwrap();
        fs::write(d.join("copie (2).json"), "").unwrap();
        fs::write(d.join("._annonce.json"), "macOS").unwrap();
        fs::write(d.join("annonce.12-34.tmp"), "écriture interrompue").unwrap();
        let avant = b.tout();
        let mut f = fenetre(&b, "Acme", 1);
        for nom in ["annonce", "futur", "casse", "copie (2)"] {
            assert!(f.montre(nom), "{nom} : {:?}", f.textes());
        }
        let nombre = |f: &Table, texte| f.textes().iter().filter(|t| **t == texte).count();
        assert_eq!(nombre(&f, t.modele_illisible), 3);
        assert_eq!(nombre(&f, t.modele_utiliser), 1);
        assert_eq!(b.noms("Acme").len(), 4);
        // Son nom reste pris : on ne l'écrase pas en rangeant.
        f.ranger("futur", "");
        assert!(f.montre(t.modele_pris));
        assert_eq!(b.tout(), avant);
    }

    /// Un fichier posé à la main dans le dossier peut être une composition entière : ce qu'elle
    /// contient ne passe ni dans la vignette ni dans une composition neuve.
    #[test]
    fn une_composition_posee_la_ne_livre_pas_son_contenu() {
        let t = &tr().studio;
        let b = Biblio::nouvelle("pose");
        fenetre(&b, "Acme", 1).ranger("annonce", "");
        let mut f = fenetre(&b, "Acme", 1);
        let s = &mut f.a.projet.actuel;
        s.ajouter(0, Nature::Titre, titre("Rachat de Globex"));
        s.ressources[0].chemin = "/dossier/prive/vue.png".into();
        let entiere = serde_json::to_string(&f.a.projet).unwrap();
        let d = b.0.join(".classement/modeles/Acme");
        fs::write(d.join("a-la-main.json"), &entiere).unwrap();
        let mut f = fenetre(&b, "Acme", 0);
        f.cliquer(t.modele_utiliser);
        let neuve = serde_json::to_string(&f.a.projet).unwrap();
        assert!(neuve.contains("a-la-main"), "{neuve}");
        assert!(!neuve.contains("Globex") && !neuve.contains("/dossier"));
        b.rayon("Acme").dupliquer(&b.lire("Acme")[0]).unwrap();
        let copie = fs::read_to_string(d.join("a-la-main-2.json")).unwrap();
        assert!(!copie.contains("Globex") && !copie.contains("/dossier"));
    }

    /// Deux projets de la bibliothèque, dont le nom porte une espace, ne partagent ni liste ni
    /// charte ; sans projet non plus.
    #[test]
    fn chaque_projet_ne_voit_que_ses_modeles() {
        let b = Biblio::nouvelle("projets");
        let configuration = Partage::depuis(Ok(b.0.join("configuration.json")));
        let ouvrir = |projet: Option<&str>| {
            let choisi = projet.map(str::to_owned);
            configuration.choisir_le_projet(choisi).unwrap();
            let mut f = Table::avec(1);
            f.a = Atelier::vide(&configuration, false);
            let s = source(&image(320, 200, 9, None));
            f.a.ajouter(PathBuf::new(), s, Usage::Capture);
            for v in &mut f.a.projet.actuel.formats {
                (v.largeur, v.hauteur) = (v.largeur / 6, v.hauteur / 6);
            }
            f.a.modifie = false;
            f.a.panneau = Panneau::Charte;
            f.a.bibliotheque = Some(b.0.clone());
            f.passe(vec![]);
            f
        };
        let projets = [Some("Client A"), Some("Client B"), Some("Acme"), None];
        for (i, p) in projets.into_iter().enumerate() {
            let mut f = ouvrir(p);
            f.a.projet.actuel.charte.marge = 100 + i as u32;
            f.ranger(&format!("modele-{i}"), "");
        }
        for (i, p) in projets.into_iter().enumerate() {
            let mut f = ouvrir(p);
            f.passe(vec![]);
            let noms: Vec<_> = f
                .textes()
                .iter()
                .filter(|t| t.starts_with("modele-"))
                .map(|t| t.to_string())
                .collect();
            assert_eq!(noms, [format!("modele-{i}")], "{p:?}");
            f.cliquer(tr().studio.modele_utiliser);
            assert_eq!(f.a.projet.actuel.charte.marge, 100 + i as u32);
        }
        assert!(b.0.join(".classement/modeles/Acme/modele-2.json").is_file());
        assert!(
            b.0.join(".classement/modeles/local/modele-3.json")
                .is_file()
        );
    }

    /// Une composition non enregistrée ne cède pas la place à un modèle.
    #[test]
    fn un_travail_non_enregistre_ne_se_remplace_pas() {
        let t = &tr().studio;
        let b = Biblio::nouvelle("en-cours");
        fenetre(&b, "Acme", 1).ranger("annonce", "");
        let mut f = fenetre(&b, "Acme", 1);
        f.a.modifie = true;
        let avant = f.a.projet.clone();
        for geste in [t.modele_utiliser, t.modele_modifier] {
            f.cliquer(geste);
            f.passe(vec![]);
        }
        assert!(f.a.projet == avant && f.montre(t.modele_en_attente));
    }

    /// Mettre une capture à la corbeille ou la déplacer laisse les modèles où ils sont, et la
    /// bibliothèque ne les prend ni pour des captures ni pour un projet.
    #[test]
    fn la_bibliotheque_laisse_les_modeles_a_leur_place() {
        let b = Biblio::nouvelle("corbeille");
        let biblio = crate::bibliotheque::Bibliotheque::a(b.0.clone());
        let quand = ccraft_coeur::Horodatage::new(2026, 11, 19, 14, 5, 0).unwrap();
        let provenance = ccraft_coeur::Provenance {
            date: "2026-11-19T14:05:00+01:00".into(),
            application: None,
            fenetre: None,
        };
        let tampon = crate::configuration::Tampon::AUCUN;
        let vue = image(320, 200, 60, None);
        biblio.ranger(&vue, quand, provenance, &tampon).unwrap();
        fenetre(&b, "Acme", 1).ranger("annonce", "");
        let modeles = || -> Vec<_> {
            let mut v = b.tout();
            v.retain(|(p, _)| p.to_string_lossy().contains("modeles"));
            v
        };
        let avant = modeles();
        let vu = biblio.inventaire();
        assert_eq!((vu.captures.len(), vu.echecs.len()), (1, 0));
        assert_eq!(vu.projets, Vec::<String>::new());
        let registre = crate::catalogue::lire(&b.0).unwrap();
        let f = crate::catalogue::Fichiers::de(&b.0, &vu.captures[0].visible).unwrap();
        let bilan = crate::catalogue::bilan(&b.0, &registre, &f).unwrap();
        assert!(!bilan.bloque());
        for p in &bilan.chemins {
            assert!(!p.to_string_lossy().contains("modeles"), "{p:?}");
        }
        biblio.deplacer(&vu.captures[0], Some("Acme")).unwrap();
        assert_eq!(modeles(), avant);
    }
}
