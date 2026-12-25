//! Le Studio manié dans sa fenêtre : ce qui s'y clique, ce qui s'y trace, et ce que les
//! visuels montrent ensuite dans chaque format et chaque langue.
#[cfg(test)]
pub(super) mod tests {
    use super::super::*;
    use std::collections::BTreeMap;

    /// L'atelier, peint dans 1 600 × 1 400 points.
    pub struct Table {
        pub ctx: egui::Context,
        pub a: Atelier,
        pub c: Partage,
        pub peints: Vec<(String, Rect)>,
        toile: Rect,
        traits: Vec<[Pos2; 2]>,
        cadres: Vec<Rect>,
    }
    pub fn image(l: u32, h: u32, teinte: u8, carre: Option<RectPx>) -> ImageRvba {
        let mut p = [teinte, 86, 142, 255].repeat((l * h) as usize);
        if let Some(z) = carre {
            // Un motif sans répétition : la recherche par voisinage a de quoi s'accrocher.
            for y in 0..z.hauteur {
                for x in 0..z.largeur {
                    let i = 4 * ((z.y + y) * l + z.x + x) as usize;
                    p[i] = (x * 7 + y * 3) as u8;
                    p[i + 1] = (x * y) as u8;
                    p[i + 2] = if (x / 5 + y / 7) % 2 == 0 { 230 } else { 20 };
                }
            }
        }
        ImageRvba::new(l, h, p).unwrap()
    }
    pub fn source(image: &ImageRvba) -> Source {
        Source::png(&ccraft_coeur::encoder_png(image).unwrap()).unwrap()
    }
    pub fn titre(texte: &str) -> Option<Contenu> {
        Some(Contenu {
            texte: texte.into(),
            confirme: true,
            ..Default::default()
        })
    }
    impl Table {
        pub fn avec(captures: usize) -> Self {
            let ctx = egui::Context::default();
            apparence::installer(&ctx);
            let c = Partage::depuis(Err("pas de configuration".into()));
            let mut a = Atelier::vide(&c, false);
            for i in 0..captures {
                let s = source(&image(320, 200, 30 * i as u8, None));
                a.ajouter(PathBuf::new(), s, Usage::Capture);
            }
            // Petits visuels : chaque essai en rend des dizaines.
            let s = &mut a.projet.actuel;
            s.langues = vec!["fr".into(), "en".into()];
            for f in &mut s.formats {
                (f.largeur, f.hauteur) = (f.largeur / 3, f.hauteur / 3);
            }
            s.charte.marge = 20;
            s.charte.ecart = 12;
            s.charte.titre = 20;
            s.charte.legende = 14;
            a.selection.clear();
            Self {
                ctx,
                a,
                c,
                peints: vec![],
                toile: Rect::NOTHING,
                traits: vec![],
                cadres: vec![],
            }
        }
        pub fn passe(&mut self, evenements: Vec<egui::Event>) {
            let entree = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1600., 1400.))),
                events: evenements,
                ..Default::default()
            };
            let mut sortie = self.ctx.run_ui(entree, |ui| {
                self.a.afficher(ui, &self.c);
            });
            sortie.textures_delta.clear();
            self.peints.clear();
            self.traits.clear();
            self.cadres.clear();
            self.toile = Rect::NOTHING;
            let mut pile: Vec<_> = sortie.shapes.into_iter().map(|f| f.shape).collect();
            pile.reverse();
            while let Some(forme) = pile.pop() {
                match forme {
                    egui::Shape::Text(t) => {
                        let r = t.visual_bounding_rect();
                        self.peints.push((t.galley.text().to_owned(), r));
                    }
                    egui::Shape::Vec(v) => pile.extend(v.into_iter().rev()),
                    egui::Shape::LineSegment { points, .. } => self.traits.push(points),
                    egui::Shape::Mesh(m) if m.texture_id != egui::TextureId::default() => {
                        self.toile = self.toile.union(m.calc_bounds());
                    }
                    // Le panneau, à droite, a aussi ses images : les extraits d'une cible.
                    egui::Shape::Rect(r) if r.brush.is_some() => {
                        if r.rect.max.x < 1230. {
                            self.toile = self.toile.union(r.rect);
                        }
                    }
                    egui::Shape::Rect(r) if !r.stroke.is_empty() => self.cadres.push(r.rect),
                    _ => {}
                }
            }
        }
        pub fn montre(&self, morceau: &str) -> bool {
            self.peints.iter().any(|(t, _)| t.contains(morceau))
        }
        pub fn textes(&self) -> Vec<&str> {
            self.peints.iter().map(|(t, _)| t.as_str()).collect()
        }
        pub fn poser(&mut self, points: &[Pos2]) {
            let bouton = |pos, pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            let (premier, dernier) = (points[0], points[points.len() - 1]);
            self.passe(vec![egui::Event::PointerMoved(premier)]);
            self.passe(vec![bouton(premier, true)]);
            for p in &points[1..] {
                self.passe(vec![egui::Event::PointerMoved(*p)]);
            }
            self.passe(vec![bouton(dernier, false)]);
            self.passe(vec![]);
        }
        /// Clique le texte qui vaut exactement `texte`, ou l'un d'eux par son rang.
        pub fn cliquer(&mut self, texte: &str) {
            self.cliquer_le(texte, 0);
        }
        fn cliquer_le(&mut self, texte: &str, rang: usize) {
            self.passe(vec![]);
            self.passe(vec![]);
            let ou = self.peints.iter().filter(|(t, _)| t == texte).nth(rang);
            let ou = ou.unwrap_or_else(|| panic!("« {texte} » absent : {:?}", self.textes()));
            self.poser(&[ou.1.center()]);
        }
        pub fn choisir(&mut self, ids: &[Id]) {
            self.a.selection.clear();
            for &id in ids {
                self.a.selectionner(id, true);
            }
            self.passe(vec![]);
        }
        pub fn blocs(&self) -> Vec<Id> {
            let s = &self.a.projet.actuel;
            let p = &s.pages[self.a.page];
            p.blocs.iter().chain(&s.communs).map(|b| b.id).collect()
        }
        /// La place de chaque élément dans chaque visuel.
        pub fn places(&self) -> BTreeMap<(Cle, Id), RectPx> {
            let s = &self.a.projet.actuel;
            let mut v = BTreeMap::new();
            for k in s.cles() {
                for (b, z) in s.places(&k).unwrap() {
                    v.insert((k.clone(), b.id), z);
                }
            }
            v
        }
        fn ici(&self) -> BTreeMap<Id, RectPx> {
            let k = self.a.cle();
            let p = self.places().into_iter();
            p.filter(|((c, _), _)| *c == k)
                .map(|((_, id), z)| (id, z))
                .collect()
        }
        pub fn valider(&mut self) {
            let s = &mut self.a.projet.actuel;
            for k in s.cles() {
                s.approuver(&k, &self.a.images, true).unwrap();
            }
        }
        /// Les visuels qui signalent `incident`.
        pub fn signalent(&self, incident: Incident) -> Vec<Cle> {
            let s = &self.a.projet.actuel;
            let porte = |k: &Cle| {
                let r = s.rendre(k, &self.a.images).unwrap();
                r.alertes.iter().any(|(_, e)| *e == incident)
            };
            s.cles().into_iter().filter(porte).collect()
        }
        pub fn valides(&self) -> usize {
            let s = &self.a.projet.actuel;
            let v = |k: &Cle| s.rendre(k, &self.a.images).unwrap().valide;
            s.cles().iter().filter(|k| v(k)).count()
        }
    }

    /// Verrouiller fixe un élément là où il est, sans déplacer les autres, dans chaque format
    /// et chaque langue. Aucun visuel ne change : aucun accord n'est à redonner.
    #[test]
    fn verrouiller_ne_deplace_rien() {
        let t = &tr().studio;
        for selection in [1, 2] {
            let mut f = Table::avec(3);
            f.a.projet
                .actuel
                .ajouter(0, Nature::Titre, titre("Trois vues"));
            f.valider();
            let (avant, depart) = (f.places(), f.a.projet.actuel.clone());
            let ids = f.blocs();
            f.choisir(&ids[..selection]);
            f.cliquer(t.verrouiller);
            assert!(f.a.projet.actuel.pages[0].blocs[0].verrou);
            assert_eq!(f.places(), avant);
            assert_eq!(f.valides(), 6);
            // Une autre disposition range les autres, pas lui.
            f.choisir(&[]);
            f.cliquer(t.plan);
            f.cliquer(t.superposition);
            let apres = f.places();
            for (cle, z) in &avant {
                let fixe = ids[..selection].contains(&cle.1);
                assert_eq!(apres[cle] == *z, fixe || cle.1 == ids[3], "{cle:?}");
            }
            f.cliquer(t.grille);
            f.choisir(&ids[..selection]);
            f.cliquer(t.verrouiller);
            assert_eq!(f.places(), avant);
            assert_eq!(f.valides(), 6);
            assert!(!f.a.projet.actuel.pages[0].blocs[0].verrou);
            assert_eq!(
                f.a.projet
                    .actuel
                    .variantes
                    .iter()
                    .flat_map(|v| &v.corrections)
                    .count(),
                depart.variantes.iter().flat_map(|v| &v.corrections).count(),
                "le verrou ne laisse rien derrière lui"
            );
        }
    }

    /// Un format ou une langue de plus reprend ce qui est verrouillé, à sa place.
    #[test]
    fn une_variante_de_plus_garde_les_verrous() {
        let t = &tr().studio;
        let mut f = Table::avec(3);
        let ids = f.blocs();
        f.choisir(&ids[1..2]);
        f.cliquer(t.verrouiller);
        let avant = f.ici();
        f.choisir(&[]);
        f.cliquer(t.plan);
        f.cliquer(t.autres);
        assert_eq!(f.a.projet.actuel.formats.len(), 4);
        assert_eq!(f.ici(), avant);
        f.a.code = "de".into();
        let ajouter = f.a.projet.actuel.langues.len();
        f.cliquer_le(t.ajouter, 0);
        assert_eq!(f.a.projet.actuel.langues.len(), ajouter + 1);
        assert_eq!(f.ici(), avant);
    }

    /// Choisir Libre part de ce qu'on voit : rien ne saute, et rien ne se recouvre dans les
    /// autres formats.
    #[test]
    fn le_placement_libre_part_de_ce_qu_on_voit() {
        let t = &tr().studio;
        for local in [false, true] {
            let mut f = Table::avec(3);
            f.a.projet
                .actuel
                .ajouter(0, Nature::Titre, titre("Trois vues"));
            let (avant, tout) = (f.ici(), f.places());
            f.a.local = local;
            f.cliquer(t.plan);
            f.cliquer(t.libre);
            assert_eq!(f.ici(), avant, "{local}");
            assert_eq!(f.signalent(Incident::Collision), [], "{local}");
            if local {
                let ailleurs = |v: BTreeMap<(Cle, Id), RectPx>| -> Vec<_> {
                    v.into_iter()
                        .filter(|((k, _), _)| k.format != "paysage")
                        .collect()
                };
                assert_eq!(ailleurs(f.places()), ailleurs(tout));
            }
            // Régler un élément n'envoie pas les autres ailleurs.
            let mut f = Table::avec(3);
            let ids = f.blocs();
            let avant = f.ici();
            f.a.local = local;
            f.choisir(&ids[..1]);
            f.cliquer(t.centrer);
            let apres = f.ici();
            assert_ne!(apres[&ids[0]], avant[&ids[0]]);
            assert_eq!(
                (apres[&ids[1]], apres[&ids[2]]),
                (avant[&ids[1]], avant[&ids[2]])
            );
        }
    }

    /// Un élément mis sur toutes les pages reste à sa place, et les captures ne s'étalent pas
    /// dessous.
    #[test]
    fn un_titre_commun_reste_a_sa_place() {
        let t = &tr().studio;
        let mut f = Table::avec(2);
        let id =
            f.a.projet
                .actuel
                .ajouter(0, Nature::Titre, titre("Deux vues"));
        let avant = f.ici();
        f.choisir(&[id]);
        f.cliquer(t.commun);
        assert_eq!(f.a.projet.actuel.communs.len(), 1);
        assert_eq!(f.ici(), avant);
        assert_eq!(f.signalent(Incident::Collision), []);
    }

    /// Le verrou d'une seule déclinaison ne tient que dans celle-ci.
    #[test]
    fn un_verrou_local_ne_tient_que_dans_sa_variante() {
        let t = &tr().studio;
        let mut f = Table::avec(2);
        f.valider();
        let ids = f.blocs();
        let avant = f.places();
        f.a.local = true;
        f.choisir(&ids[..1]);
        f.cliquer(t.verrouiller);
        let s = &f.a.projet.actuel;
        assert!(
            !s.pages[0].blocs[0].verrou,
            "le verrou est resté dans la variante"
        );
        assert_eq!(s.variantes.iter().flat_map(|v| &v.corrections).count(), 1);
        assert_eq!(f.places(), avant);
        assert_eq!(f.valides(), 6);
        // Les flèches ne le déplacent plus ici, et le déplacent ailleurs.
        let fleche = || egui::Event::Key {
            key: egui::Key::ArrowRight,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        f.passe(vec![fleche()]);
        assert_eq!(f.places(), avant);
        f.a.format = 1;
        f.choisir(&ids[..1]);
        f.passe(vec![fleche()]);
        let k = f.a.cle();
        assert_eq!(
            f.places()[&(k.clone(), ids[0])].x,
            avant[&(k, ids[0])].x + 1
        );
        f.a.format = 0;
        f.choisir(&ids[..1]);
        f.cliquer(t.verrouiller);
        f.passe(vec![fleche()]);
        let k = f.a.cle();
        assert_eq!(
            f.places()[&(k.clone(), ids[0])].x,
            avant[&(k, ids[0])].x + 1
        );
    }

    /// Le centre de la cible, tel que l'aperçu la montre : un point de la capture est à
    /// l'échelle et à la place de l'image dessinée, habillage compris.
    pub fn point_de_la_source(f: &Table, parent: Id, x: f32, y: f32) -> Pos2 {
        let (l, h) = (320., 200.);
        let z = f.ici()[&parent];
        let k = f.toile.width() / 640.;
        // Sans habillage, l'image garde ses proportions au milieu de la place, moins un bord.
        let e = (z.largeur as f32 / l).min(z.hauteur as f32 / h);
        let milieu = Pos2::new(
            z.x as f32 + z.largeur as f32 / 2.,
            z.y as f32 + z.hauteur as f32 / 2.,
        );
        f.toile.min + (milieu + Vec2::new(x - l / 2., y - h / 2.) * e).to_vec2() * k
    }

    /// Le trait d'un agrandissement mène à sa cible, et la suit quand elle change.
    #[test]
    fn le_lien_mene_a_la_cible() {
        let mut f = Table::avec(1);
        let parent = f.blocs()[0];
        (
            f.a.projet.actuel.charte.coins,
            f.a.projet.actuel.charte.bord,
        ) = (0, 0);
        for (x, y) in [(20, 30), (240, 30), (240, 140)] {
            let cible = RectPx {
                x,
                y,
                largeur: 40,
                hauteur: 30,
            };
            let detail = f.a.projet.actuel.ajouter(
                0,
                Nature::Detail(parent),
                Some(Contenu {
                    cible: Some(cible),
                    confirme: true,
                    ..Default::default()
                }),
            );
            f.a.invalider();
            f.choisir(&[detail]);
            f.passe(vec![]);
            let attendu = point_de_la_source(&f, parent, x as f32 + 20., y as f32 + 15.);
            let bouts: Vec<_> = f.traits.iter().map(|t| t[1]).collect();
            assert!(
                bouts.iter().any(|b| b.distance(attendu) < 3.),
                "{attendu:?} : {bouts:?}"
            );
            f.a.projet.actuel.pages[0].blocs.pop();
        }
    }

    /// La cible d'un agrandissement se voit sur la capture ; elle s'y trace, s'y déplace et s'y
    /// agrandit, et le visuel ne s'en trouve pas dérangé.
    #[test]
    fn la_cible_se_trace_sur_la_capture() {
        let t = &tr().studio;
        let mut f = Table::avec(1);
        let parent = f.blocs()[0];
        (
            f.a.projet.actuel.charte.coins,
            f.a.projet.actuel.charte.bord,
        ) = (0, 0);
        f.choisir(&[parent]);
        f.cliquer(t.detail);
        let detail = *f.a.selection.first().unwrap();
        assert_ne!(detail, parent);
        let avant = f.places();
        let lire = |f: &Table| {
            let s = &f.a.projet.actuel;
            let b = s.pages[0].blocs.iter().find(|b| b.id == detail).unwrap();
            (
                s.cible(&f.a.cle(), b).unwrap(),
                b.contenu("fr").unwrap().confirme,
            )
        };
        let proche = |z: RectPx, attendu: [i64; 4]| {
            let z = [z.x, z.y, z.largeur, z.hauteur].map(i64::from);
            let ok = z.iter().zip(attendu).all(|(a, b)| (a - b).abs() <= 2);
            assert!(ok, "{z:?} au lieu de {attendu:?}");
        };
        let ici = |f: &Table, x, y| point_de_la_source(f, parent, x, y);
        // Tracée, de bas en haut comme de haut en bas.
        f.cliquer(t.tracer);
        assert!(f.montre(t.tracer_aide));
        let (a, m, b) = (ici(&f, 90., 60.), ici(&f, 60., 50.), ici(&f, 30., 20.));
        f.poser(&[a, m, b]);
        proche(lire(&f).0, [30, 20, 60, 40]);
        assert!(!lire(&f).1, "une cible nouvelle reste à vérifier");
        let cadre = Rect::from_two_pos(ici(&f, 30., 20.), ici(&f, 90., 60.));
        assert!(
            f.cadres
                .iter()
                .any(|c| c.min.distance(cadre.min) < 3. && c.max.distance(cadre.max) < 3.),
            "{cadre:?} : {:?}",
            f.cadres
        );
        // Déplacée, sans sortir de l'image, puis agrandie par son coin.
        let (a, m, b) = (ici(&f, 60., 40.), ici(&f, 70., 45.), ici(&f, 90., 50.));
        f.poser(&[a, m, b]);
        proche(lire(&f).0, [60, 30, 60, 40]);
        let (a, m, b) = (ici(&f, 120., 70.), ici(&f, 125., 75.), ici(&f, 140., 90.));
        f.poser(&[a, m, b]);
        proche(lire(&f).0, [60, 30, 80, 60]);
        let (a, m, b) = (ici(&f, 80., 50.), ici(&f, 60., 40.), ici(&f, -300., -300.));
        f.poser(&[a, m, b]);
        proche(lire(&f).0, [0, 0, 80, 60]);
        assert_eq!(f.places(), avant);
        assert!(f.a.selection.contains(&detail));
    }

    pub fn zone(x: u32, y: u32, largeur: u32, hauteur: u32) -> RectPx {
        RectPx {
            x,
            y,
            largeur,
            hauteur,
        }
    }
    /// Une capture au motif visé, son agrandissement, et la même capture où il a bougé.
    pub fn avec_un_detail(nom: &str) -> (Table, PathBuf, [Id; 2]) {
        let dossier = std::env::temp_dir().join(format!("ccraft-{nom}-{}", std::process::id()));
        std::fs::create_dir_all(&dossier).unwrap();
        let poser = |n: &str, z| {
            let png = ccraft_coeur::encoder_png(&image(320, 200, 60, Some(z))).unwrap();
            std::fs::write(dossier.join(n), png).unwrap();
        };
        poser("avant.png", zone(30, 20, 60, 40));
        poser("apres.png", zone(110, 95, 60, 40));
        let mut f = Table::avec(0);
        let avant = dossier.join("avant.png");
        let ctx = f.ctx.clone();
        f.a.charger(&ctx, Fichier::Ajouter(Usage::Capture), &avant)
            .unwrap();
        let parent = f.blocs()[0];
        let contenu = Contenu {
            cible: Some(zone(30, 20, 60, 40)),
            confirme: true,
            ..Default::default()
        };
        let detail =
            f.a.projet
                .actuel
                .ajouter(0, Nature::Detail(parent), Some(contenu));
        (f, dossier, [parent, detail])
    }
    pub fn cible_de(f: &Table, id: Id) -> RectPx {
        let s = &f.a.projet.actuel;
        let mut blocs = s.pages[f.a.page].blocs.iter();
        s.cible(&f.a.cle(), blocs.find(|b| b.id == id).unwrap())
            .unwrap()
    }
    pub fn autour(z: RectPx, attendu: RectPx) -> bool {
        z.x.abs_diff(attendu.x) <= 2 && z.y.abs_diff(attendu.y) <= 2
    }

    /// Une source remplacée : la cible se cherche dans chaque page et chaque langue qui
    /// l'emploient, et l'ancien extrait se voit à côté du nouveau avant de choisir.
    #[test]
    fn une_source_remplacee_montre_l_ancienne_et_la_nouvelle_cible() {
        let t = &tr().studio;
        let (mut f, dossier, [_, detail]) = avec_un_detail("remplacer");
        f.a.projet.actuel.dupliquer_page(0);
        f.a.invalider();
        let source = f.a.projet.actuel.ressources[0].id;
        let ctx = f.ctx.clone();
        f.a.charger(&ctx, Fichier::Remplacer(source), &dossier.join("apres.png"))
            .unwrap();
        for page in [0, 1] {
            for langue in [0, 1] {
                (f.a.page, f.a.langue) = (page, langue);
                f.a.invalider();
                f.choisir(&[detail]);
                f.passe(vec![]);
                assert!(f.montre(t.cible_avant), "page {page}, langue {langue}");
                assert!(f.montre(t.cible_apres), "page {page}, langue {langue}");
            }
        }
        f.cliquer(t.cible_reprendre);
        let trouvee = cible_de(&f, detail);
        assert!(autour(trouvee, zone(110, 95, 60, 40)), "{trouvee:?}");
        assert!(!f.montre(t.cible_avant), "la recherche est close");
        // Rien ne bouge sans un choix : l'autre page garde sa cible, à vérifier.
        f.a.page = 0;
        f.a.invalider();
        assert_eq!(cible_de(&f, detail), zone(30, 20, 60, 40));
        assert_eq!(f.signalent(Incident::Cible).len(), 12);
        let _ = std::fs::remove_dir_all(dossier);
    }

    /// La capture d'une langue : la cible s'y cherche, et l'autre langue garde la sienne.
    #[test]
    fn la_capture_d_une_langue_cherche_sa_cible() {
        let t = &tr().studio;
        let (mut f, dossier, [parent, detail]) = avec_un_detail("localiser");
        f.a.langue = 1;
        let ctx = f.ctx.clone();
        f.a.charger(&ctx, Fichier::Localiser(parent), &dossier.join("apres.png"))
            .unwrap();
        f.choisir(&[detail]);
        f.passe(vec![]);
        assert!(
            f.montre(t.cible_avant) && f.montre(t.cible_apres),
            "{:?}",
            f.textes()
        );
        f.cliquer(t.cible_reprendre);
        let trouvee = cible_de(&f, detail);
        assert!(autour(trouvee, zone(110, 95, 60, 40)), "{trouvee:?}");
        f.a.langue = 0;
        assert_eq!(cible_de(&f, detail), zone(30, 20, 60, 40));
        let _ = std::fs::remove_dir_all(dossier);
    }

    /// Un titre trop haut pour la place que lui laisse la grille : une autre disposition est
    /// proposée, et l'accepter ne change que ce visuel.
    #[test]
    fn un_titre_qui_ne_tient_pas_propose_une_autre_disposition() {
        let t = &tr().studio;
        let mut f = Table::avec(1);
        let haut = ["ligne"; 9].join("\n");
        let id = f.a.projet.actuel.ajouter(0, Nature::Titre, titre(&haut));
        f.a.invalider();
        let avant = f.places();
        f.choisir(&[id]);
        f.cliquer(t.ajuster);
        assert!(f.montre(t.editorial), "{:?}", f.textes());
        assert_eq!(f.places(), avant, "une proposition ne change rien");
        f.cliquer(t.accepter);
        let k = f.a.cle();
        let deborde = f.signalent(Incident::Debordement);
        assert!(!deborde.contains(&k), "{deborde:?}");
        assert!(!f.signalent(Incident::Collision).contains(&k));
        for (cle, z) in f.places() {
            assert_eq!(z != avant[&cle], cle.0 == k, "{cle:?}");
        }
        // Aucune disposition ne suffit : le refus dit pourquoi et quoi faire.
        let mut f = Table::avec(1);
        let trop = ["mot"; 60].join(" ");
        let id = f.a.projet.actuel.ajouter(0, Nature::Titre, titre(&trop));
        f.a.invalider();
        f.choisir(&[id]);
        f.cliquer(t.ajuster);
        assert!(f.a.essai.is_none());
        assert!(f.montre(t.aucune_disposition), "{:?}", f.textes());
        // Un cadre qu'aucune disposition ne déplace le dit aussi.
        f.cliquer(t.verrouiller);
        f.cliquer(t.ajuster);
        assert!(f.montre(t.place_fixe), "{:?}", f.textes());
    }

    /// Avant la sortie, les pages d'un même format et d'une même langue se suivent.
    #[test]
    fn le_lot_montre_les_pages_a_la_suite() {
        let t = &tr().studio;
        let mut f = Table::avec(1);
        f.a.projet.actuel.dupliquer_page(0);
        f.a.invalider();
        f.cliquer(t.lot);
        for _ in 0..600 {
            if f.a.lot.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
            f.passe(vec![]);
        }
        f.passe(vec![]);
        let lignes = |f: &Table| -> Vec<String> {
            let mut v: Vec<_> = f.peints.iter().filter(|(t, _)| t.contains(" · ")).collect();
            v.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y));
            v.iter().map(|(t, _)| t.clone()).collect()
        };
        let attendu = [("paysage", "fr"), ("paysage", "en"), ("carre", "fr")]
            .map(|(f, l)| [1, 2].map(|n| format!("{} {n} · {f} · {l}", t.page)))
            .concat();
        assert_eq!(lignes(&f)[..6], attendu);
        // L'ordre et les noms de l'export ne changent pas.
        let ordre: Vec<_> =
            f.a.lot
                .as_ref()
                .unwrap()
                .iter()
                .map(|s| s.cle.clone())
                .collect();
        assert_eq!(ordre, f.a.projet.actuel.cles());
    }

    /// La charte d'une première composition du projet se propose dans la suivante, logo compris.
    /// Un autre projet ne la voit pas, et la composition d'origine reste comme elle était.
    #[test]
    fn la_charte_du_projet_se_reprend() {
        let t = &tr().studio;
        let (mut f, dossier, _) = avec_un_detail("charte");
        let b = crate::bibliotheque::Bibliotheque::a(dossier.join("bibliotheque"));
        let quand = ccraft_coeur::Horodatage::new(2026, 11, 19, 14, 5, 0).unwrap();
        let provenance = ccraft_coeur::Provenance {
            date: "2026-11-19T14:05:00+01:00".into(),
            application: None,
            fenetre: None,
        };
        let vue = image(320, 200, 60, None);
        let tampon = crate::configuration::Tampon::AUCUN;
        let prise = b.ranger(&vue, quand, provenance, &tampon).unwrap().visible;
        std::fs::copy(dossier.join("apres.png"), dossier.join("logo.png")).unwrap();
        let ctx = f.ctx.clone();
        for (usage, chemin) in [
            (Usage::Capture, prise),
            (Usage::Logo, dossier.join("logo.png")),
        ] {
            f.a.charger(&ctx, Fichier::Ajouter(usage), &chemin).unwrap();
        }
        let vert = Couleur::opaque(20, 160, 90);
        let s = &mut f.a.projet.actuel;
        (s.projet, s.nom) = ("Support".into(), "annonce".into());
        (s.charte.nom, s.charte.couleurs[0]) = ("maison".into(), vert);
        let fichier = dossier.join("annonce.json");
        f.a.charger(&ctx, Fichier::Sauver, &fichier).unwrap();
        let ecrit = std::fs::read(&fichier).unwrap();
        f.a.bibliotheque = Some(b.racine().to_owned());
        f.cliquer(t.charte);
        assert!(
            !f.montre(t.parentes),
            "une composition n'est pas sa propre parente"
        );

        let mut f = Table::avec(1);
        f.a.bibliotheque = Some(b.racine().to_owned());
        f.cliquer(t.charte);
        assert!(
            !f.montre("annonce"),
            "un autre projet garde sa charte pour lui"
        );
        f.a.projet.actuel.projet = "Support".into();
        f.passe(vec![]);
        f.passe(vec![]);
        assert!(
            f.montre("annonce · maison") && f.montre(t.autre_charte),
            "{:?}",
            f.textes()
        );
        f.cliquer(t.reprendre_charte);
        assert_eq!(f.a.projet.actuel.charte.couleurs[0], vert);
        assert!(f.montre(t.meme_charte) && !f.montre(t.autre_charte));
        f.cliquer("+ logo.png");
        assert_eq!(f.signalent(Incident::Ressource), []);
        assert_eq!(f.signalent(Incident::Source), []);
        let blocs = &f.a.projet.actuel.pages[0].blocs;
        assert!(blocs.iter().any(|b| b.nature == Nature::Logo));
        assert!(std::fs::read(&fichier).unwrap() == ecrit);
        let _ = std::fs::remove_dir_all(dossier);
    }

    /// Une palette plus longue que la charte ne se coupe pas en silence.
    #[test]
    fn un_lien_refuse_ne_fait_pas_echouer_une_composition_ecrite() {
        let t = &tr().studio;
        let (mut f, dossier, _) = avec_un_detail("lien-refuse");
        let ctx = f.ctx.clone();
        let quand = ccraft_coeur::Horodatage::new(2026, 11, 19, 14, 5, 0).unwrap();
        for (nom, teinte) in [("occupee", 60), ("libre", 90)] {
            let b = crate::bibliotheque::Bibliotheque::a(dossier.join(nom));
            let provenance = ccraft_coeur::Provenance {
                date: "2026-11-19T14:05:00+01:00".into(),
                application: None,
                fenetre: None,
            };
            let tampon = crate::configuration::Tampon::AUCUN;
            let vue = image(320, 200, teinte, None);
            let prise = b.ranger(&vue, quand, provenance, &tampon).unwrap().visible;
            f.a.charger(&ctx, Fichier::Ajouter(Usage::Capture), &prise)
                .unwrap();
        }
        let registre = crate::catalogue::preparer(&dossier.join("occupee")).unwrap();
        let verrou = crate::catalogue::verrou(&registre, "ecriture").unwrap();
        let fichier = dossier.join("annonce.json");
        let r = f.a.charger(&ctx, Fichier::Sauver, &fichier);
        assert!(fichier.is_file());
        assert_eq!(r, Ok(()), "la composition est écrite");
        assert!(!f.a.modifie(), "rien n'est plus à perdre");
        assert_eq!(f.a.avis, Some(t.liens_refuses), "le refus se dit à part");
        let liens = |nom: &str| -> usize {
            let r = crate::catalogue::lire(&dossier.join(nom)).unwrap();
            r.fiches.values().map(|s| s.usages.len()).sum()
        };
        assert_eq!(liens("occupee"), 0);
        assert!(liens("libre") > 0, "la capture suivante a son lien");
        drop(verrou);
        let ailleurs = dossier.join("annonce-2.json");
        f.a.charger(&ctx, Fichier::Sauver, &ailleurs).unwrap();
        assert_eq!(f.a.avis, Some(t.ecrit));
        assert!(liens("occupee") > 0);
        let _ = std::fs::remove_dir_all(dossier);
    }

    #[test]
    fn une_palette_trop_longue_le_dit() {
        let t = &tr().studio;
        let mut f = Table::avec(1);
        let fichier = std::env::temp_dir().join(format!("ccraft-palette-{}", std::process::id()));
        let ctx = f.ctx.clone();
        for (n, coupee) in [(5, false), (6, true)] {
            let couleurs = vec![serde_json::json!({"hex": "#112233"}); n];
            let palette = serde_json::json!({"format": "capture-craft/palette", "version": 1,
                "espace": "sRGB", "couleurs": couleurs});
            std::fs::write(&fichier, palette.to_string()).unwrap();
            f.a.charger(&ctx, Fichier::Palette, &fichier).unwrap();
            f.passe(vec![]);
            assert_eq!(f.montre(t.palette_coupee), coupee, "{n}");
        }
        let _ = std::fs::remove_file(fichier);
    }

    /// Répartir garde tout dans le visuel, même quand les éléments occupent deux lignes.
    #[test]
    fn repartir_ne_sort_rien_du_visuel() {
        let t = &tr().studio;
        let mut f = Table::avec(3);
        let ids = f.blocs();
        f.choisir(&ids);
        f.cliquer(t.distribuer);
        for (id, z) in f.ici() {
            let dedans = z.x + z.largeur <= 640 && z.y + z.hauteur <= 360;
            assert!(dedans, "{id} : {z:?}");
        }
        // Trois éléments en désordre : le même écart sur chaque axe, puis l'alignement.
        let k = f.a.cle();
        let zone = |x, y| RectPx {
            x,
            y,
            largeur: 50,
            hauteur: 40,
        };
        let depart = [zone(450, 50), zone(50, 250), zone(150, 80)];
        let poses: Vec<_> = ids.iter().copied().zip(depart).collect();
        f.a.projet.actuel.placer(&k, &poses, false);
        let axes = |f: &Table| -> Vec<_> { f.ici().values().map(|z| (z.x, z.y)).collect() };
        for (geste, attendu) in [
            (t.distribuer, [(450, 50), (50, 250), (250, 80)]),
            (t.distribuer_haut, [(450, 50), (50, 250), (250, 150)]),
            (t.aligner_haut, [(450, 50), (50, 50), (250, 50)]),
            (t.aligner, [(50, 50), (50, 50), (50, 50)]),
        ] {
            f.choisir(&ids);
            f.cliquer(geste);
            assert_eq!(axes(&f), attendu, "{geste}");
        }
    }
}
