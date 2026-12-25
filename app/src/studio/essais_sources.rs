//! Les sources d'une composition, langue par langue et sur le disque : la cible qui manque dans
//! une langue, le fichier qu'une capture a déjà, et ce qu'on annote après l'avoir liée.
#[cfg(test)]
mod tests {
    use super::super::{
        essais::tests::{Table, autour, avec_un_detail, cible_de, point_de_la_source, zone},
        *,
    };

    /// Une langue sans cible : le tracé la lui donne. Il ne déplace rien, et l'autre langue
    /// garde la sienne.
    #[test]
    fn une_langue_sans_cible_se_trace() {
        let t = &tr().studio;
        for (local, guide) in [(false, true), (true, true), (false, false)] {
            let mut f = Table::avec(1);
            let parent = f.blocs()[0];
            let charte = &mut f.a.projet.actuel.charte;
            (charte.coins, charte.bord) = (0, 0);
            f.choisir(&[parent]);
            f.cliquer(t.detail);
            let detail = *f.a.selection.first().unwrap();
            let en_francais = cible_de(&f, detail);
            f.a.langue = 1;
            f.a.invalider();
            f.choisir(&[detail]);
            (f.a.local, f.a.guide) = (local, guide);
            let avant = f.places();
            f.cliquer(t.tracer);
            let [a, m, b] = [(90., 60.), (60., 50.), (30., 20.)]
                .map(|(x, y)| point_de_la_source(&f, parent, x, y));
            f.poser(&[a, m, b]);
            assert_eq!(f.places(), avant, "le tracé a déplacé la capture");
            let s = &f.a.projet.actuel;
            let bloc = s.pages[0].blocs.iter().find(|b| b.id == detail).unwrap();
            let cible = s.cible(&f.a.cle(), bloc).expect("aucune cible en anglais");
            assert!(autour(cible, zone(30, 20, 60, 40)), "{cible:?}");
            f.a.langue = 0;
            assert_eq!(cible_de(&f, detail), en_francais);
        }
    }

    /// La cible d'une autre langue se cherche dans la capture de celle-ci : les deux extraits se
    /// voient, un geste la place, et rien n'est tenu pour vérifié.
    #[test]
    fn une_langue_sans_cible_part_de_celle_d_une_autre() {
        let t = &tr().studio;
        let (mut f, dossier, [parent, detail]) = avec_un_detail("langue");
        // Cadré en français seulement, comme le fait « Ajouter un détail ».
        let bloc = &mut f.a.projet.actuel.pages[0].blocs[1];
        bloc.contenus[0].langue = "fr".into();
        f.a.langue = 1;
        let ctx = f.ctx.clone();
        f.a.charger(&ctx, Fichier::Localiser(parent), &dossier.join("apres.png"))
            .unwrap();
        f.choisir(&[detail]);
        f.passe(vec![]);
        assert!(f.montre("Cible en fr"), "{:?}", f.textes());
        assert!(f.montre(t.cible_proposee), "{:?}", f.textes());
        let sans = |f: &Table| {
            let s = &f.a.projet.actuel;
            let bloc = s.pages[0].blocs.iter().find(|b| b.id == detail).unwrap();
            s.cible(&f.a.cle(), bloc).is_none()
        };
        assert!(sans(&f), "une proposition ne change rien");
        f.cliquer(t.cible_reprendre);
        let trouvee = cible_de(&f, detail);
        assert!(autour(trouvee, zone(110, 95, 60, 40)), "{trouvee:?}");
        assert!(!f.montre("Cible en fr"), "la recherche est close");
        let bloc = &f.a.projet.actuel.pages[0].blocs[1];
        assert!(!bloc.contenu("en").unwrap().confirme, "reste à vérifier");
        f.a.langue = 0;
        assert_eq!(cible_de(&f, detail), zone(30, 20, 60, 40));
        // Annuler rend la proposition.
        f.a.projet.actuel.pages[0].blocs[1]
            .contenus
            .retain(|c| c.langue != "en");
        f.a.langue = 1;
        f.a.actualiser();
        f.choisir(&[detail]);
        f.passe(vec![]);
        assert!(f.montre("Cible en fr"), "{:?}", f.textes());
        let _ = std::fs::remove_dir_all(dossier);
    }

    fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ccraft-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    /// Écrit à côté de `png` le document que l'éditeur y range, avec un masque.
    fn annoter(png: &Path) -> PathBuf {
        let octets = std::fs::read(png).unwrap();
        let nom = png.file_name().unwrap().to_str().unwrap();
        let (mut d, _) = Document::nouveau(nom, &octets).unwrap();
        d.annotations.push(ccraft_coeur::Annotation::Masque {
            zone: ccraft_coeur::ZoneMasque::Rectangle(zone(30, 20, 60, 40)),
            motif: ccraft_coeur::GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        });
        let chemin = png.with_extension("json");
        std::fs::write(&chemin, d.ecrire()).unwrap();
        chemin
    }

    /// Un PNG lié, puis annoté : la source a changé, elle n'est pas absente. Le Studio le voit
    /// sans qu'on rouvre la composition, n'exporte plus l'image sans son masque, et remplacer la
    /// source par le même fichier lie son document.
    #[test]
    fn un_png_annote_apres_coup_a_change() {
        let (mut f, dir, [parent, _]) = avec_un_detail("annotee-apres");
        let png = dir.join("avant.png");
        f.valider();
        let document = annoter(&png);
        assert_ne!(f.a.dates(), f.a.signatures, "l'annotation passe inaperçue");
        f.a.actualiser();
        let s = &f.a.projet.actuel;
        let id = s.pages[0].blocs[0]
            .contenu("fr")
            .unwrap()
            .ressource
            .unwrap();
        assert_eq!(s.assurer(id, &f.a.images).err(), Some(Incident::Changement));
        f.passe(vec![]);
        assert!(f.montre(tr().studio.change), "{:?}", f.textes());
        let ctx = f.ctx.clone();
        f.a.charger(&ctx, Fichier::Remplacer(id), &png).unwrap();
        let s = &f.a.projet.actuel;
        let r = s.ressources.iter().find(|r| r.id == id).unwrap();
        assert_eq!(r.chemin, document.canonicalize().unwrap());
        let image = &s.assurer(id, &f.a.images).unwrap().image;
        assert_eq!(image.pixel(50, 40), [0, 0, 0, 255], "le masque manque");
        // Et l'ajouter de nouveau le prend de même.
        f.a.charger(&ctx, Fichier::Ajouter(Usage::Capture), &png)
            .unwrap();
        assert!(f.blocs().contains(&parent));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Une source en mémoire : « Enregistrer sous… » le dit sans faire choisir un fichier pour
    /// rien, et propose d'enregistrer la capture. Liée, la composition s'enregistre, son
    /// historique compris.
    #[test]
    fn une_source_en_memoire_se_lie_une_fois_enregistree() {
        let t = &tr().studio;
        let dir = dossier("en-memoire");
        let png = dir.join("prise.png");
        std::fs::write(
            &png,
            ccraft_coeur::encoder_png(&super::super::essais::tests::image(320, 200, 60, None))
                .unwrap(),
        )
        .unwrap();
        let ouvert = crate::fichiers::ouvrir(&png).unwrap();
        let c = Partage::depuis(Err("pas de configuration".into()));
        let mut f = Table::avec(0);
        f.a = Atelier::editeur(&ouvert.document, &ouvert.origine, None, &c, false).unwrap();
        f.passe(vec![]);
        let mut n = f.a.projet.actuel.clone();
        n.nom = "essai".into();
        f.a.projet.modifier(n);
        f.a.modifie = true;
        f.cliquer(t.sauver);
        assert!(f.a.dialogue.is_none(), "un fichier se choisirait pour rien");
        assert!(f.montre(t.non_enregistre), "{:?}", f.textes());
        f.cliquer(t.enregistrer_la_source);
        assert!(f.a.attend_sa_source());
        // Refusé ou annulé, rien ne bouge et le Studio le dit.
        f.a.lier_la_source(None);
        f.passe(vec![]);
        assert!(!f.a.attend_sa_source() && f.montre(t.source_non_enregistree));
        // Un autre fichier n'est pas la capture.
        let autre = dir.join("autre.png");
        std::fs::write(
            &autre,
            ccraft_coeur::encoder_png(&super::super::essais::tests::image(320, 200, 90, None))
                .unwrap(),
        )
        .unwrap();
        f.a.lier_la_source(Some(&autre));
        assert!(f.a.en_memoire());
        f.a.lier_la_source(Some(&png));
        f.passe(vec![]);
        assert!(
            !f.a.en_memoire() && f.montre(t.source_liee),
            "{:?}",
            f.textes()
        );
        assert!(!f.montre(t.enregistrer_la_source));
        let ctx = f.ctx.clone();
        let studio = dir.join("essai.json");
        f.a.charger(&ctx, Fichier::Sauver, &studio).unwrap();
        assert!(!f.a.modifie);
        let (p, racine) = disque::ouvrir(&studio).unwrap();
        assert_eq!(p.passe.len(), 1);
        assert_eq!(disque::charger_tout(&p.actuel, &racine).len(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Le fond manquant se nomme, avec son fichier, au lieu d'un « #0 » que rien n'explique. Une
    /// capture manquante dit laquelle.
    #[test]
    fn une_source_absente_se_nomme() {
        let t = &tr().studio;
        let (mut f, dir, [parent, _]) = avec_un_detail("fond-absent");
        f.a.projet.actuel.pages[0].blocs.pop();
        let papier = dir.join("papier.png");
        std::fs::copy(dir.join("apres.png"), &papier).unwrap();
        let ctx = f.ctx.clone();
        f.a.charger(&ctx, Fichier::Ajouter(Usage::Papier), &papier)
            .unwrap();
        for (fichier, qui) in [
            (papier, t.fond.to_owned()),
            (dir.join("avant.png"), format!("{} #{parent}", t.capture)),
        ] {
            let garde = std::fs::read(&fichier).unwrap();
            std::fs::remove_file(&fichier).unwrap();
            f.a.actualiser();
            f.passe(vec![]);
            let nom = fichier.file_name().unwrap().to_str().unwrap();
            let dit = format!("{qui} · {nom} · {}", t.source);
            assert!(f.montre(&dit), "« {dit} » absent : {:?}", f.textes());
            std::fs::write(&fichier, garde).unwrap();
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Un nom que la composition n'accepte pas dit la règle, le temps qu'on le tape.
    #[test]
    fn un_nom_refuse_dit_la_regle() {
        let regle = tr().studio.regle_du_nom;
        let mut f = Table::avec(1);
        f.passe(vec![]);
        let nom = f.a.projet.actuel.nom.clone();
        f.cliquer(&nom);
        assert!(!f.montre(regle));
        for refuse in ["é", " ", "'"] {
            f.passe(vec![egui::Event::Text(refuse.into())]);
            f.passe(vec![]);
            assert_eq!(f.a.projet.actuel.nom, nom);
            assert!(f.montre(regle), "{refuse:?} refusé sans un mot");
        }
        f.passe(vec![egui::Event::Text("2".into())]);
        f.passe(vec![]);
        assert_ne!(f.a.projet.actuel.nom, nom);
        assert!(!f.montre(regle));
    }

    /// Deux zones qui se ressemblent portent chacune un numéro, le même sur la capture et dans
    /// le panneau.
    #[test]
    fn deux_propositions_se_distinguent() {
        let t = &tr().studio;
        let (mut f, dir, [parent, detail]) = avec_un_detail("jumelles");
        let charte = &mut f.a.projet.actuel.charte;
        (charte.coins, charte.bord) = (0, 0);
        let motif = super::super::essais::tests::image(320, 200, 60, Some(zone(30, 20, 60, 40)));
        let mut pixels = motif.octets().to_vec();
        for y in 0..40 {
            let de = 4 * ((20 + y) * 320 + 30);
            let vers = 4 * ((120 + y) * 320 + 200);
            pixels.copy_within(de..de + 60 * 4, vers);
        }
        let jumelles = ImageRvba::new(320, 200, pixels).unwrap();
        let png = dir.join("jumelles.png");
        std::fs::write(&png, ccraft_coeur::encoder_png(&jumelles).unwrap()).unwrap();
        let ctx = f.ctx.clone();
        let id = f.a.projet.actuel.ressources[0].id;
        f.a.charger(&ctx, Fichier::Remplacer(id), &png).unwrap();
        f.choisir(&[detail]);
        f.passe(vec![]);
        for n in ["1", "2"] {
            assert!(f.montre(&format!("{} · {n}", t.cible_apres)));
            let sur_la_capture = |z: RectPx| {
                let p = point_de_la_source(&f, parent, z.x as f32, z.y as f32);
                (f.peints.iter()).any(|(s, r)| s == n && r.distance_to_pos(p) < 12.)
            };
            let places = [zone(30, 20, 60, 40), zone(200, 120, 60, 40)];
            assert_eq!(places.into_iter().filter(|z| sur_la_capture(*z)).count(), 1);
        }
        let _ = std::fs::remove_dir_all(dir);
    }
}
