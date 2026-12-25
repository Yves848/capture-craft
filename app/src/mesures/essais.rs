//! L'inspecteur manié dans sa fenêtre : ce qui s'y choisit et les valeurs qu'il montre.
#[cfg(test)]
mod tests {
    use super::super::*;
    use ccraft_coeur::ImageRvba;

    /// L'inspecteur sur l'onglet Composants, peint dans 1 400 × 1 000 points.
    struct Table {
        ctx: egui::Context,
        m: Inspecteur,
        c: Partage,
        peints: Vec<(String, Rect)>,
        copie: Option<String>,
    }
    impl Table {
        fn avec(image: ImageRvba) -> Self {
            let ctx = egui::Context::default();
            apparence::installer(&ctx);
            let c = Partage::depuis(Err("pas de configuration".into()));
            let png = ccraft_coeur::encoder_png(&image).unwrap();
            let (d, _) = Document::nouveau("essai.png", &png).unwrap();
            let o = OrigineChargee::charger(&d.origine, &png).unwrap();
            let mut m = Inspecteur::nouveau(&d, &o, false, &c, false).unwrap();
            m.onglet = Onglet::Composants;
            let mut t = Self {
                ctx,
                m,
                c,
                peints: vec![],
                copie: None,
            };
            t.passe(vec![]);
            t.passe(vec![]);
            t
        }
        fn passe(&mut self, evenements: Vec<egui::Event>) {
            let entree = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1400., 1000.))),
                events: evenements,
                ..Default::default()
            };
            let mut sortie = self.ctx.run_ui(entree, |ui| {
                self.m.afficher(ui, &self.c);
            });
            sortie.textures_delta.clear();
            for c in std::mem::take(&mut sortie.platform_output.commands) {
                if let egui::OutputCommand::CopyText(texte) = c {
                    self.copie = Some(texte);
                }
            }
            self.peints.clear();
            let mut pile: Vec<_> = sortie.shapes.into_iter().map(|f| f.shape).collect();
            pile.reverse();
            while let Some(forme) = pile.pop() {
                match forme {
                    egui::Shape::Text(t) => {
                        let r = t.visual_bounding_rect();
                        self.peints.push((t.galley.text().to_owned(), r));
                    }
                    egui::Shape::Vec(v) => pile.extend(v.into_iter().rev()),
                    _ => {}
                }
            }
        }
        fn cliquer(&mut self, libelle: &str) {
            let (_, r) = self
                .peints
                .iter()
                .find(|(t, _)| t == libelle)
                .unwrap_or_else(|| panic!("« {libelle} » n'est pas à l'écran"));
            let pos = r.center();
            for pressed in [true, false] {
                self.passe(vec![
                    egui::Event::PointerMoved(pos),
                    egui::Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: egui::Modifiers::NONE,
                    },
                ]);
            }
            self.passe(vec![]);
        }
        fn textes(&self) -> Vec<&str> {
            self.peints.iter().map(|(t, _)| t.as_str()).collect()
        }
        /// Les réglages dont le nom commence par `debut`.
        fn nommes(&self, debut: &str) -> Vec<String> {
            self.peints
                .iter()
                .map(|(t, _)| t)
                .filter(|t| t.starts_with(debut))
                .cloned()
                .collect()
        }
        /// La valeur affichée devant chaque composant du groupe.
        fn valeurs(&self) -> Vec<String> {
            (1..=self.m.groupe.len())
                .map(|i| {
                    let rang = format!("{i} · ");
                    let mut textes = self.peints.iter().map(|(t, _)| t);
                    textes
                        .find_map(|t| t.strip_prefix(&rang))
                        .unwrap_or("absent")
                        .to_owned()
                })
                .collect()
        }
        fn grouper(&mut self, cadres: &[[u32; 4]]) {
            self.m.groupe = cadres
                .iter()
                .map(|&[x, y, largeur, hauteur]| Groupe {
                    cadre: RectPx {
                        x,
                        y,
                        largeur,
                        hauteur,
                    },
                    exclu: false,
                })
                .collect();
            self.passe(vec![]);
        }
    }
    fn unie(l: u32, h: u32) -> ImageRvba {
        ImageRvba::new(l, h, [240, 240, 240, 255].repeat((l * h) as usize)).unwrap()
    }

    /// #139 : trois réglages empilés, séparés de 16 et 4 px, dont l'un est décentré.
    #[test]
    fn un_groupe_se_mesure_dans_les_deux_directions() {
        let mut t = Table::avec(unie(300, 200));
        t.grouper(&[[20, 20, 100, 30], [20, 66, 100, 30], [30, 100, 80, 20]]);
        let mut lues = vec![];
        for nom in [t.nommes("Espacement"), t.nommes("Centre")].concat() {
            t.cliquer(&nom);
            lues.push((nom, t.valeurs()));
        }
        let voulues = [
            ("Espacement en largeur", ["—", "—", "—"]),
            ("Espacement en hauteur", ["—", "16 px", "4 px"]),
            ("Centre en largeur", ["70 px", "70 px", "70 px"]),
            ("Centre en hauteur", ["35 px", "81 px", "110 px"]),
        ]
        .map(|(n, v)| (n.to_owned(), v.map(str::to_owned).to_vec()));
        assert_eq!(lues, voulues);
        // L'ordre d'ajout ne compte pas, et un rang se mesure de même.
        t.grouper(&[[90, 20, 30, 30], [20, 20, 58, 30], [126, 20, 30, 30]]);
        let nom = t.nommes("Espacement").swap_remove(0);
        t.cliquer(&nom);
        assert_eq!(t.valeurs(), ["—", "12 px", "48 px"]);
    }

    /// Range une prise unie dans `dossier` et rend le chemin de son document.
    fn prise(dossier: &std::path::Path, nom: &str, l: u32, gris: u8) -> std::path::PathBuf {
        let pixels = [gris, gris, gris, 255].repeat((l * 100) as usize);
        let png = ccraft_coeur::encoder_png(&ImageRvba::new(l, 100, pixels).unwrap()).unwrap();
        let (d, _) = Document::nouveau(&format!("{nom}.png"), &png).unwrap();
        std::fs::write(dossier.join(format!("{nom}.png")), png).unwrap();
        let chemin = dossier.join(format!("{nom}.json"));
        std::fs::write(&chemin, d.ecrire()).unwrap();
        chemin
    }
    /// 141.4 : les repères d'une revue ne se dessinent que sur la capture qu'elle a contrôlée,
    /// et l'historique permet de la reconnaître. Rien de ce nom ne part dans l'export.
    #[test]
    fn une_revue_passee_ne_se_dessine_que_sur_sa_capture() {
        let dir = std::env::temp_dir().join(format!("ccraft-revues-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let (accueil, panier) = (
            prise(&dir, "Accueil prive", 200, 240),
            prise(&dir, "Panier prive", 160, 90),
        );
        let mut t = Table::avec(unie(300, 200));
        let c = t.c.clone();
        t.m.traiter(Fichier::Candidat, &accueil, &c).unwrap();
        t.m.onglet = Onglet::Regles;
        t.m.vue.contexte.systeme = Some(Systeme::Linux);
        t.m.projet.regles.push(Regle {
            propriete: Propriete::Couleur,
            unite: Unite::Canal,
            teinte: Some(Couleur::opaque(240, 240, 240)),
            attendu: 0.,
            a: [20, 30],
            b: [60, 30],
            ..t.m.nouvelle_regle()
        });
        t.passe(vec![]);
        t.passe(vec![]);
        t.cliquer(tr().mesures.relire);
        let extrait = "A [20, 30]  B [60, 30]";
        t.cliquer(extrait);
        assert_eq!((t.m.selection.a, t.m.selection.b), ([20, 30], [60, 30]));
        // Une autre prise s'ouvre : la revue de la première reste lisible, sans ses repères.
        t.m.traiter(Fichier::Candidat, &panier, &c).unwrap();
        t.m.vue.contexte.systeme = Some(Systeme::Windows);
        t.passe(vec![]);
        t.cliquer(tr().mesures.relire);
        let lignes: Vec<_> = (t.textes().into_iter())
            .filter(|t| t.contains("prive"))
            .map(str::to_owned)
            .collect();
        assert_eq!(lignes.len(), 2, "{:?}", t.textes());
        assert!(lignes[0].starts_with("1 · Accueil prive · Linux · "));
        assert!(lignes[1].starts_with("2 · Panier prive · Windows · "));
        let avant = t.m.selection.clone();
        t.cliquer(&lignes[0]);
        t.cliquer(extrait);
        assert_eq!(t.m.selection, avant, "dessinée sur une autre capture");
        let dit = (tr().mesures.revue_ailleurs)("Accueil prive");
        assert!(t.textes().contains(&dit.as_str()), "{:?}", t.textes());
        // La même capture rouverte la montre de nouveau.
        t.m.traiter(Fichier::Candidat, &accueil, &c).unwrap();
        t.passe(vec![]);
        t.cliquer(&lignes[0]);
        t.cliquer(extrait);
        assert_eq!((t.m.selection.a, t.m.selection.b), ([20, 30], [60, 30]));
        assert!(!t.textes().contains(&dit.as_str()));
        // L'export ne nomme aucune capture, et dit pourquoi il refuse un dossier déjà là.
        // Sans configuration lisible, rien ne s'exporte : celle-ci s'ouvre dans le dossier.
        let c = Partage::depuis(Ok(dir.join("configuration.json")));
        t.m.traiter(Fichier::Rapport, &dir, &c).unwrap();
        let revue = std::fs::read_to_string(dir.join("revue-1-1/revue.json")).unwrap();
        assert!(!revue.contains("prive"), "{revue}");
        t.m.traiter(Fichier::Rapport, &dir, &c);
        assert_eq!(t.m.message, Some(tr().mesures.revue_deja_la));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Une cote se lit et se copie avec la virgule de l'interface. Son libellé reste tel quel.
    #[test]
    fn une_cote_se_lit_avec_la_virgule() {
        let mut t = Table::avec(unie(300, 200));
        t.m.onglet = Onglet::Cotes;
        t.m.selection = Cote {
            a: [20, 30],
            b: [45, 30],
            echelle: Some(2.),
            libelle: "Marge v1.2".into(),
            ..cote_initiale(t.m.vue.photo.zone())
        };
        t.m.cotes.push(t.m.selection.clone());
        t.passe(vec![]);
        let lue = "Marge v1.2 · 12,50 u";
        // Le panneau, l'étiquette de l'image et la liste.
        let fois = t.textes().iter().filter(|t| **t == lue).count();
        assert_eq!(fois, 3, "{:?}", t.textes());
        t.cliquer(tr().mesures.copier);
        assert_eq!(t.copie.as_deref(), Some(lue));
    }

    /// Quitter dit ce qui se perd : des règles, ou les cotes. Le bouton seul dit « Abandonner ».
    #[test]
    fn quitter_dit_ce_qui_se_perd() {
        let m = &tr().mesures;
        for (regles, cotes) in [(true, false), (false, true), (true, true)] {
            let mut t = Table::avec(unie(300, 200));
            t.m.modifie = regles;
            if cotes {
                t.m.cotes.push(t.m.selection.clone());
            }
            t.passe(vec![]);
            t.cliquer(m.annuler);
            let textes = t.textes();
            let fois = textes.iter().filter(|t| **t == m.confirmation).count();
            assert_eq!(fois, 1, "{textes:?}");
            assert_eq!(textes.contains(&m.regles_perdues), regles, "{textes:?}");
            assert_eq!(textes.contains(&m.cotes_perdues), cotes, "{textes:?}");
        }
    }

    /// Un contrôle suspendu dit ce qui manque, au lieu du seul nom du réglage.
    #[test]
    fn un_controle_sans_contexte_dit_ce_qui_manque() {
        let mut t = Table::avec(unie(300, 200));
        t.m.onglet = Onglet::Regles;
        t.m.projet.regles.push(t.m.nouvelle_regle());
        t.passe(vec![]);
        t.passe(vec![]);
        t.cliquer(tr().mesures.relire);
        assert!(
            t.textes().contains(&tr().mesures.contexte_absent),
            "{:?}",
            t.textes()
        );
    }
}
