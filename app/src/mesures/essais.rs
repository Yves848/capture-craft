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
}
