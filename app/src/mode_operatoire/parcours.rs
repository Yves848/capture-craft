//! Les décisions de parcours sont des corrections du brouillon, au même
//! titre que sa légende. Une comparaison ne suffit jamais à valider l'étape.
use super::*;
use crate::comparaison::{Comparaison, Source};
use ccraft_coeur::{
    ImageRvba, RectPx,
    comparaison::Regle,
    decoder_png, empreinte_sha256,
    guide::{
        Guide,
        langues::ImageLue,
        parcours::{Choix, Observation, Parcours, Probleme, Reference},
    },
};

#[derive(Default)]
pub(super) struct Auteur {
    rang: usize,
    langue: super::langues::Edition,
    examen: Option<Comparaison>,
    message: Option<String>,
    suggestion: Option<Suggestion>,
    restants: super::restants::Restants,
}

pub(super) fn rendu(dir: &Path, info: &ccraft_coeur::guide::Etape) -> Result<ImageRvba, String> {
    if info.masque_a_controler() {
        return Err(tr().lecture_guide.masques.into());
    }
    illustration(dir, &ImageLue::de(info))
}
pub(super) fn illustration(dir: &Path, lue: &ImageLue) -> Result<ImageRvba, String> {
    let erreur = tr().mode_operatoire.guide_invalide;
    let png = fs::read(dir.join(&lue.dossier).join("rendu.png")).map_err(|_| erreur)?;
    if empreinte_sha256(&png) != lue.capture.rendu {
        return Err(erreur.into());
    }
    decoder_png(&png)
        .map(|p| p.image)
        .map_err(|_| erreur.into())
}

pub(super) fn diagnostic(g: &Guide) -> Option<String> {
    let t = &tr().lecture_guide;
    let (rang, probleme) = g.verifier_parcours().err()?;
    let message = match probleme {
        Probleme::Destination => t.manque,
        Probleme::Boucle => t.impasse,
        Probleme::Reference => t.perime,
        Probleme::Inaccessible => t.inaccessible,
        Probleme::Libelle => t.doublon,
        Probleme::Zone => t.zone,
    };
    Some(format!(
        "{} {} · {message}",
        tr().mode_operatoire.etape,
        rang + 1
    ))
}

fn intitule(i: usize, e: &Etape) -> String {
    let label = if e.legende.trim().is_empty() {
        &e.nom
    } else {
        &e.legende
    };
    format!("{} · {}", i + 1, label.chars().take(40).collect::<String>())
}

/// `aucune` : ce que montre l'absence de choix.
pub(super) fn lien(
    ui: &mut egui::Ui,
    libelle: &str,
    aucune: &str,
    choix: &mut Option<Reference>,
    etapes: &[Etape],
    rang: usize,
) {
    let t = &tr().lecture_guide;
    let nom = choix.as_ref().map_or_else(
        || aucune.to_owned(),
        |r| {
            etapes
                .iter()
                .enumerate()
                .find(|(_, e)| {
                    e.id == r.etape
                        && e.suivi
                            .as_ref()
                            .is_some_and(|s| s.info.capture.rendu == r.rendu)
                })
                .map_or_else(|| t.perime.to_owned(), |(i, e)| intitule(i, e))
        },
    );
    egui::ComboBox::from_id_salt(libelle)
        .selected_text(nom)
        .width(265.)
        .show_ui(ui, |ui| {
            ui.selectable_value(choix, None, aucune);
            for (i, e) in etapes.iter().enumerate() {
                if i != rang
                    && let Some(s) = &e.suivi
                    && s.incident.is_none()
                {
                    ui.selectable_value(choix, Some(Reference::de(&s.info)), intitule(i, e));
                }
            }
        });
}

fn branches(ui: &mut egui::Ui, p: &mut Parcours, etapes: &[Etape], rang: usize) {
    let t = &tr().lecture_guide;
    let mut geste = None;
    let n = p.choix.len();
    for (i, c) in p.choix.iter_mut().enumerate() {
        ui.push_id(i, |ui| {
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut c.libelle)
                        .id_salt("nom-du-choix")
                        .hint_text(t.libelle)
                        .desired_width(190.),
                );
                ui.label(t.vers);
                let label = c.vers.as_ref().map_or_else(
                    || t.fin.into(),
                    |id| {
                        etapes
                            .iter()
                            .enumerate()
                            .find(|(_, e)| &e.id == id)
                            .map_or_else(|| t.manque.into(), |(i, e)| intitule(i, e))
                    },
                );
                egui::ComboBox::from_id_salt("vers")
                    .selected_text(label)
                    .width(200.)
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut c.vers, None, t.fin);
                        for (i, e) in etapes.iter().enumerate() {
                            ui.selectable_value(&mut c.vers, Some(e.id.clone()), intitule(i, e));
                        }
                    });
                for (d, actif, label) in [
                    (-1, i > 0, tr().mode_operatoire.monter),
                    (1, i + 1 < n, tr().mode_operatoire.descendre),
                    (0, true, tr().mode_operatoire.retirer),
                ] {
                    if ui.add_enabled(actif, egui::Button::new(label)).clicked() {
                        geste = Some((i, d));
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(t.alternative);
                lien(ui, t.alternative, t.aucune, &mut c.image, etapes, rang);
            });
        });
    }
    match geste {
        Some((i, -1)) => p.choix.swap(i, i - 1),
        Some((i, 1)) => p.choix.swap(i, i + 1),
        Some((i, _)) => {
            p.choix.remove(i);
        }
        None => {}
    }
    if ui.button(t.choix).clicked() {
        p.choix.push(Choix::default());
    }
}

/// Un message connu, lu dans l'image du résultat, et d'où il vient.
struct Suggestion {
    etat: Observation,
    texte: String,
    cadre: Rect,
    extrait: Extrait,
}

/// Le texte et ses alentours : une notification d'une autre application s'y reconnaît, ce que
/// les mots seuls ne disent pas.
struct Extrait {
    image: ImageRvba,
    coin: Vec2,
    tuiles: Vec<(Rect, egui::TextureHandle)>,
}
impl Extrait {
    fn autour(image: &ImageRvba, cadre: Rect) -> Self {
        let k = crate::cadres::echelle_de_la_capture(image.densite());
        let taille = Vec2::new(image.largeur() as f32, image.hauteur() as f32);
        let voulue = Vec2::new(cadre.width() + 200. * k, cadre.height() + 110. * k)
            .ceil()
            .min(taille);
        let coin = (cadre.center().to_vec2() - voulue / 2.)
            .floor()
            .clamp(Vec2::ZERO, taille - voulue);
        let zone = RectPx {
            x: coin.x as u32,
            y: coin.y as u32,
            largeur: voulue.x as u32,
            hauteur: voulue.y as u32,
        };
        let image =
            crate::capture::geometrie::rogner(image, zone).unwrap_or_else(|_| image.clone());
        Self {
            image,
            coin,
            tuiles: vec![],
        }
    }
    fn montrer(&mut self, ui: &mut egui::Ui, cadre: Rect) {
        if self.tuiles.is_empty() {
            self.tuiles = crate::appli::partage::charger(ui.ctx(), &self.image);
        }
        let taille = Vec2::new(self.image.largeur() as f32, self.image.hauteur() as f32);
        let pixel = 1. / crate::cadres::echelle_de_la_capture(self.image.densite());
        let k = (ui.available_width() / taille.x).min(pixel);
        let (r, _) = ui.allocate_exact_size(taille * k, Sense::hover());
        for (portion, texture) in &self.tuiles {
            ui.painter().image(
                texture.id(),
                Rect::from_min_size(r.min + portion.min.to_vec2() * k, portion.size() * k),
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                Color32::WHITE,
            );
        }
        let j = apparence::jetons();
        let bord = egui::StrokeKind::Inside;
        ui.painter()
            .rect_stroke(r, 0, Stroke::new(1., j.bord_champ), bord);
        let lu = Rect::from_min_size(
            r.min + (cadre.min.to_vec2() - self.coin) * k,
            cadre.size() * k,
        );
        let bord = egui::StrokeKind::Outside;
        let lu = lu.expand(3.);
        ui.painter()
            .rect_stroke(lu, 3, Stroke::new(4., Color32::BLACK), bord);
        ui.painter()
            .rect_stroke(lu, 3, Stroke::new(2., Color32::YELLOW), bord);
    }
}

fn reconnaitre(image: &ImageRvba, c: &Partage) -> Option<Suggestion> {
    let lignes = crate::lecture::lire_les_mots(image, c.langue_du_texte().as_deref()).ok()?;
    let (i, etat, texte) = message(lignes.iter().map(|l| l.texte.as_str()))?;
    let [x, y, l, h] = lignes[i].cadre;
    let cadre = Rect::from_min_size(Pos2::new(x, y), Vec2::new(l, h));
    Some(Suggestion {
        etat,
        texte,
        cadre,
        extrait: Extrait::autour(image, cadre),
    })
}

/// Le texte est dans la zone stricte, celle que l'auteur a désignée. À côté, ou sans zone,
/// rien ne dit qu'il vient de son application.
fn dans_la_zone(cadre: Rect, zone: Option<RectPx>) -> bool {
    zone.is_some_and(|z| {
        Rect::from_min_size(
            Pos2::new(z.x as f32, z.y as f32),
            Vec2::new(z.largeur as f32, z.hauteur as f32),
        )
        .expand(1.)
        .contains_rect(cadre)
    })
}

/// Une pastille numérotée se lit « © », « [2] » ou « Q ». Un chiffre nu reste : « 0 fichier »
/// dit autre chose.
fn sans_pastille(ligne: &str) -> &str {
    match ligne.split_once(' ') {
        Some((signe, reste))
            if signe.chars().filter(|c| c.is_alphanumeric()).count() <= 1
                && !signe.chars().all(|c| c.is_numeric()) =>
        {
            reste.trim_start()
        }
        _ => ligne,
    }
}

/// Le seul message connu parmi les lignes lues, et le rang de sa ligne. Deux messages, ou
/// aucun : rien à proposer.
fn message<'a>(lignes: impl Iterator<Item = &'a str>) -> Option<(usize, Observation, String)> {
    let t = &tr().lecture_guide;
    let mut reconnues = lignes.enumerate().filter_map(|(i, l)| {
        let s = sans_pastille(l.trim())
            .trim_end_matches(['.', '…'])
            .to_lowercase();
        [
            (t.pret, Observation::Reponse),
            (t.refus, Observation::Erreur),
            (t.charge, Observation::EnCours),
        ]
        .into_iter()
        .find(|(nom, _)| s == nom.to_lowercase())
        .map(|(nom, etat)| (i, etat, nom.to_owned()))
    });
    let r = reconnues.next()?;
    reconnues.next().is_none().then_some(r)
}

/// Le message lu dans l'image du résultat, et sa place. Rien ne s'écrit avant que l'auteur ne le
/// prenne. Hors de la zone qu'il a choisie, le texte s'écrit mais ne vaut pas réponse : c'est à
/// lui de dire qu'il l'a observée. Rend ce qu'il faut alors lui dire.
fn proposer(
    ui: &mut egui::Ui,
    suggestion: &mut Option<Suggestion>,
    p: &mut Parcours,
) -> Option<&'static str> {
    let t = &tr().lecture_guide;
    let s = suggestion.as_mut()?;
    let sure = dans_la_zone(s.cadre, p.zone);
    let (mut suite, mut terminer) = (None, false);
    ui.horizontal_wrapped(|ui| {
        ui.strong(&s.texte);
        if ui.button(t.adopter).clicked() {
            if s.etat == Observation::Erreur {
                p.depannage = s.texte.clone();
            } else {
                p.resultat = s.texte.clone();
            }
            p.observation = if sure { s.etat } else { Observation::Inconnue };
            suite = (!sure).then_some(t.texte_repris);
            terminer = true;
        }
        if ui.button(tr().classement.ignorer).clicked() {
            terminer = true;
        }
    });
    ui.label(if sure {
        t.texte_dans_la_zone
    } else if p.zone.is_some() {
        t.texte_hors_zone
    } else {
        t.texte_sans_zone
    });
    s.extrait.montrer(ui, s.cadre);
    if terminer {
        *suggestion = None;
    }
    suite
}

impl Auteur {
    fn panneau(
        &mut self,
        ui: &mut egui::Ui,
        d: &mut Dialogue,
        inventaire: &Inventaire,
        c: &Partage,
    ) -> Result<bool, String> {
        let t = &tr().lecture_guide;
        let m = &tr().mode_operatoire;
        let mut fermer = false;
        if let Some(examen) = &mut self.examen {
            let mut sortir = false;
            if let Some(zones) = examen.zones_du_guide() {
                let strictes: Vec<_> = zones.iter().filter(|z| z.regle == Regle::Stricte).collect();
                if strictes.len() > 1 {
                    ui.colored_label(apparence::jetons().erreur, t.zone);
                } else if ui.button(t.conserver).clicked() {
                    let mut p = d.etapes[self.rang].parcours.clone();
                    p.zone = strictes.first().map(|z| z.cadre);
                    p.ignorer = zones
                        .iter()
                        .filter(|z| z.regle == Regle::Ignoree)
                        .map(|z| z.cadre)
                        .collect();
                    d.etapes[self.rang].modifier_parcours(p);
                    sortir = true;
                }
            }
            if sortir || !examen.afficher(ui, c) {
                self.examen = None;
            }
            return Ok(false);
        }
        let etapes = &d.etapes;
        ui.horizontal_wrapped(|ui| {
            ui.heading(t.titre);
            let ancien = self.rang;
            egui::ComboBox::from_id_salt("choix-parcours")
                .selected_text(intitule(self.rang, &etapes[self.rang]))
                .width(244.)
                .show_ui(ui, |ui| {
                    for (i, e) in etapes.iter().enumerate() {
                        ui.selectable_value(&mut self.rang, i, intitule(i, e));
                    }
                });
            if ancien != self.rang {
                self.message = None;
                self.suggestion = None;
            }
            if ui.button(m.termine).clicked() {
                fermer = true;
            }
        });
        if let Some(g) = d.proposition()
            && let Some(erreur) = diagnostic(&g)
        {
            ui.colored_label(apparence::jetons().erreur, erreur);
        }
        if let Some(message) = &self.message {
            ui.label(message);
        }
        let e = &etapes[self.rang];
        let mut p = e.parcours.clone();
        ui.separator();
        ui.strong(&e.legende);
        let titre = d.titre_ou_defaut();
        let dossier = d.atelier.version.as_ref().map(|v| v.dossier.as_path());
        let choisie = self.langue.editer(
            ui,
            etapes,
            self.rang,
            &mut p,
            super::langues::Entour {
                titre: &titre,
                titres: &mut d.titres,
                inventaire,
                entieres: super::revision::entieres(&mut d.atelier.entieres, ui.ctx()),
                restants: &mut |ui, info| {
                    if let Some(dossier) = dossier {
                        self.restants.afficher(ui, dossier, info, c);
                    }
                },
            },
        );
        ui.checkbox(&mut p.facultative, t.facultative);
        ui.horizontal_wrapped(|ui| {
            ui.label(t.image);
            let avant = p.image.clone();
            lien(ui, t.image, t.aucune, &mut p.image, etapes, self.rang);
            if p.image != avant {
                self.suggestion = None;
                self.message = None;
                p.observation = Observation::Inconnue;
                p.zone = None;
                p.ignorer.clear();
            }
            if (p.zone.is_some() || !p.ignorer.is_empty()) && ui.button(t.retirer).clicked() {
                p.zone = None;
                p.ignorer.clear();
            }
        });
        if let (Some(r), Some(v), Some(s)) = (&p.image, &d.atelier.version, &e.suivi) {
            let mut comparer = false;
            let mut chercher = false;
            ui.horizontal_wrapped(|ui| {
                comparer = ui.button(t.comparer).clicked();
                chercher = ui.button(t.lecture).clicked();
            });
            if chercher || comparer {
                let b = etapes
                    .iter()
                    .find(|e| e.id == r.etape)
                    .and_then(|e| e.suivi.as_ref())
                    .filter(|s| s.incident.is_none() && s.info.capture.rendu == r.rendu)
                    .ok_or(t.perime)?;
                let resultat = rendu(&v.dossier, &b.info)?;
                if chercher {
                    self.suggestion = reconnaitre(&resultat, c);
                    self.message = self.suggestion.is_none().then(|| t.aucun.into());
                } else {
                    let a = Source::nouvelle(rendu(&v.dossier, &s.info)?, s.info.nom.clone(), None);
                    let b = Source::nouvelle(resultat, b.info.nom.clone(), None);
                    let mut examen = Comparaison::nouvelle(a, b, c);
                    examen.regler_pour_le_guide(p.regles());
                    self.examen = Some(examen);
                }
            }
        }
        ui.weak(t.controle);
        if let Some(m) = proposer(ui, &mut self.suggestion, &mut p) {
            self.message = Some(m.into());
        }
        ui.horizontal_wrapped(|ui| {
            for (etat, nom) in [
                (Observation::Inconnue, t.inconnue),
                (Observation::EnCours, t.attente),
                (Observation::Reponse, t.reponse),
                (Observation::Erreur, t.erreur),
            ] {
                let j = apparence::jetons();
                let actif = p.observation == etat;
                if ui
                    .add(
                        egui::Button::new(RichText::new(nom).color(if actif {
                            j.sur_accent
                        } else {
                            j.texte
                        }))
                        .fill(if actif { j.accent } else { j.chrome }),
                    )
                    .clicked()
                {
                    p.observation = etat;
                }
            }
        });
        for (titre, texte) in [
            (t.resultat, &mut p.resultat),
            (t.depannage, &mut p.depannage),
        ] {
            let j = apparence::jetons();
            ui.add_space(6.);
            ui.strong(titre);
            ui.add(
                egui::TextEdit::multiline(texte)
                    .id_salt(("parcours", titre))
                    .frame(
                        egui::Frame::new()
                            .fill(j.champ)
                            .stroke(Stroke::new(1., j.bord_champ))
                            .corner_radius(6)
                            .inner_margin(8.),
                    )
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );
        }
        branches(ui, &mut p, etapes, self.rang);
        let e = &mut d.etapes[self.rang];
        if let Some((code, f)) = choisie {
            match versions::Propre::choisir(&f, c) {
                Ok((propre, ecran)) => {
                    if let Some(t) = p.traductions.get_mut(&code) {
                        t.ecran = Some(ecran);
                    }
                    e.ecrans.insert(code, propre);
                    self.message = None;
                }
                Err(e) => self.message = Some(e),
            }
        }
        e.modifier_parcours(p);
        Ok(fermer)
    }
}
impl Etape {
    fn modifier_parcours(&mut self, p: Parcours) {
        if p != self.parcours {
            self.parcours = p;
            if let Some(s) = &mut self.suivi {
                s.info.parcours = self.parcours.clone();
                s.info.rouvrir();
            }
        }
    }
}

impl Dialogue {
    pub(super) fn suivre_parcours(
        &mut self,
        ctx: &egui::Context,
        inventaire: &Inventaire,
        c: &Partage,
    ) -> bool {
        let Some(mut auteur) = self.atelier.parcours.take() else {
            return false;
        };
        if self.atelier.prive || self.etapes.is_empty() {
            return false;
        }
        let mut fermer = false;
        egui::Modal::new(Id::unique("ecrire-parcours")).show(ctx, |ui| {
            ui.set_width((ctx.content_rect().width() - 72.).clamp(320., 940.));
            let h = (ctx.content_rect().height() - 80.).max(200.);
            ui.set_height(h);
            ui.spacing_mut().item_spacing = Vec2::new(8., 7.);
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .max_height(h)
                .show(ui, |ui| match auteur.panneau(ui, self, inventaire, c) {
                    Ok(f) => fermer = f,
                    Err(e) => auteur.message = Some(e),
                });
        });
        if !fermer {
            self.atelier.parcours = Some(auteur);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Clique sur le bouton `libelle`, à la souris. Faux s'il n'est pas à l'écran.
    fn cliquer(libelle: &str, suggestion: &mut Option<Suggestion>, p: &mut Parcours) -> bool {
        let ctx = egui::Context::default();
        let mut passe = |events: Vec<egui::Event>| {
            let entree = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(800., 400.))),
                events,
                ..Default::default()
            };
            let mut sortie = ctx.run_ui(entree, |ui| {
                proposer(ui, suggestion, p);
            });
            sortie.textures_delta.clear();
            sortie.shapes
        };
        passe(vec![]);
        let place = passe(vec![]).iter().find_map(|f| match &f.shape {
            egui::Shape::Text(t) if t.galley.text() == libelle => {
                Some(t.visual_bounding_rect().center())
            }
            _ => None,
        });
        let Some(pos) = place else {
            return false;
        };
        let bouton = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        passe(vec![egui::Event::PointerMoved(pos)]);
        passe(vec![bouton(true)]);
        passe(vec![bouton(false)]);
        true
    }

    /// 111.4 : le bouton qui dit « utiliser » reprend le message, l'autre l'écarte.
    /// 111.6 : hors de la zone choisie, ou sans zone, le texte vient peut-être d'une autre
    /// application. L'utiliser l'écrit, sans conclure à la place de l'auteur.
    #[test]
    fn utiliser_la_suggestion_ne_conclut_que_dans_la_zone_choisie() {
        let t = &tr().lecture_guide;
        let zone = |x| {
            Some(RectPx {
                x,
                y: 20,
                largeur: 160,
                hauteur: 60,
            })
        };
        let image = ImageRvba::new(600, 300, [240; 600 * 300 * 4].to_vec()).unwrap();
        let cadre = Rect::from_min_size(Pos2::new(40., 30.), Vec2::new(90., 18.));
        for (etat, message) in [
            (Observation::Reponse, t.pret),
            (Observation::Erreur, t.refus),
        ] {
            let lue = || {
                Some(Suggestion {
                    etat,
                    texte: message.to_owned(),
                    cadre,
                    extrait: Extrait::autour(&image, cadre),
                })
            };
            for (zone, conclusion) in [
                (zone(30), etat),
                (zone(300), Observation::Inconnue),
                (zone(100), Observation::Inconnue),
                (None, Observation::Inconnue),
            ] {
                let depart = Parcours {
                    zone,
                    ..Default::default()
                };
                let (mut suggestion, mut p) = (lue(), depart.clone());
                assert!(cliquer(t.adopter, &mut suggestion, &mut p));
                assert!(suggestion.is_none());
                assert_eq!(p.observation, conclusion, "{zone:?}");
                assert_eq!(format!("{}{}", p.resultat, p.depannage), message);
                assert_eq!(p.depannage.is_empty(), etat == Observation::Reponse);

                let (mut suggestion, mut p) = (lue(), depart.clone());
                assert!(cliquer(tr().classement.ignorer, &mut suggestion, &mut p));
                assert!(suggestion.is_none());
                assert_eq!(p, depart);
            }
        }
    }

    /// 111.6 : l'extrait garde le texte au même endroit, au bord de l'image aussi.
    #[test]
    fn l_extrait_montre_le_texte_et_ses_alentours() {
        let (l, h) = (600, 300);
        let pixels =
            (0..h).flat_map(|y| (0..l).flat_map(move |x| [x as u8, (x >> 8) as u8, y as u8, 255]));
        let image = ImageRvba::new(l, h, pixels.collect()).unwrap();
        for (x, y) in [(40., 30.), (250., 140.), (505., 280.), (0., 0.)] {
            let cadre = Rect::from_min_size(Pos2::new(x, y), Vec2::new(90., 18.));
            let e = Extrait::autour(&image, cadre);
            assert_eq!((e.image.largeur(), e.image.hauteur()), (290, 128));
            let au_texte = cadre.min - e.coin;
            assert_eq!(
                e.image.pixel(au_texte.x as u32, au_texte.y as u32),
                image.pixel(x as u32, y as u32)
            );
        }
    }

    /// 112.2 : un choix sans nom fait apparaître un avertissement au-dessus des champs. La
    /// première lettre l'efface : les suivantes arrivent quand même dans le champ.
    #[test]
    fn un_nom_se_tape_en_entier_quand_l_avertissement_s_efface() {
        use super::super::numeros::tests::{Banc, etape};
        let mut b = Banc::nouveau("saisie", vec![etape(1, &[]), etape(2, &[])]);
        // Le choix mène à la suite : une fois nommé, plus aucun avertissement ne remplace celui-ci.
        let vers = Some(b.d.etapes[1].id.clone());
        b.d.etapes[0].parcours.choix.push(Choix {
            vers,
            ..Default::default()
        });
        let mut auteur = Auteur::default();
        let mut f = crate::composants::banc::Fenetre::nouvelle();
        let t = &tr().lecture_guide;
        let c = b.c.clone();
        let inv = Inventaire::default();
        let mut panneau = |ui: &mut egui::Ui| auteur.panneau(ui, &mut b.d, &inv, &c).unwrap();
        f.passe(vec![], &mut panneau);
        let avertissement = |f: &crate::composants::banc::Fenetre| {
            f.textes.iter().any(|x| x.texte.ends_with(t.doublon))
        };
        assert!(avertissement(&f));
        f.cliquer(t.libelle, &mut panneau);
        f.taper("Tableur", &mut panneau);
        assert!(!avertissement(&f));
        assert_eq!(b.d.etapes[0].parcours.choix[0].libelle, "Tableur");
    }

    /// 111.3 : la pastille numérotée posée à côté du message se lit comme un signe ou une
    /// lettre seule. Elle ne cache pas le message ; tout autre mot en fait une autre phrase.
    #[test]
    fn une_pastille_devant_le_message_ne_le_cache_pas() {
        let t = &tr().lecture_guide;
        // Ce que Tesseract rend pour des pastilles 1, 2, 3, 7 et 12, à trois tailles.
        for signe in ["", "© ", "@ ", "[2] ", "(:] ", "Q ", "ô ", "i "] {
            let lue = format!("{signe}{}", t.pret);
            assert_eq!(
                message(["Export", &lue, "Fermer"].into_iter()),
                Some((1, Observation::Reponse, t.pret.to_owned())),
                "{lue}"
            );
        }
        for autre in [
            format!("0 {}", t.pret),
            format!("Aucun {}", t.pret),
            format!("{} ?", t.pret),
            format!("{} demain", t.pret),
            "©".to_owned(),
            String::new(),
        ] {
            assert_eq!(message([autre.as_str()].into_iter()), None, "{autre}");
        }
        assert_eq!(message([t.pret, t.refus].into_iter()), None);
    }
}
