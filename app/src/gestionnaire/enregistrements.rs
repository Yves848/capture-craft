//! Les enregistrements dans la bibliothèque (issue #317) : une vue à part, les GIF et les vidéos
//! par mois, le plus récent en tête. Un GIF s'y lit, en boucle ; une vidéo s'ouvre dans le lecteur
//! du système. Ils se copient, se glissent et se jettent comme les captures.

use super::*;
use crate::enregistrement::{self, Format, Lecteur, Range};
use std::time::Instant;

/// Ce qu'on fait d'un enregistrement.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Acte {
    Choisir(PathBuf),
    Lire,
    Copier,
    Glisser,
    Montrer,
    Jeter,
}

/// Un GIF qui se lit, en boucle.
struct Lecture {
    fichier: PathBuf,
    /// La fenêtre se redessine sans attendre l'image suivante : elle se décode dans un fil.
    images: Receiver<Result<egui::ColorImage, String>>,
    texture: Option<egui::TextureHandle>,
}

#[derive(Default)]
pub(super) struct Etagere {
    /// `None` tant que rien n'est lu.
    liste: Option<Vec<Range>>,
    lecture: Option<Receiver<Vec<Range>>>,
    relire_ensuite: bool,
    choisi: Option<PathBuf>,
    defiler: bool,
    lu: Option<Lecture>,
    colonnes: usize,
}

/// Lit `fichier` image par image, chacune au moment où elle doit se voir, jusqu'à ce que plus
/// personne ne les reçoive.
fn jouer(
    fichier: PathBuf,
    ctx: egui::Context,
    hote: egui::ViewportId,
) -> Receiver<Result<egui::ColorImage, String>> {
    // Une seule d'avance : une fenêtre cachée arrête la lecture, elle ne remplit pas la mémoire.
    let (envoi, images) = mpsc::sync_channel(1);
    std::thread::spawn(move || {
        let mut lecteur = match Lecteur::ouvrir(&fichier) {
            Ok(lecteur) => lecteur,
            Err(e) => {
                let _ = envoi.send(Err(e));
                ctx.request_repaint_of(hote);
                return;
            }
        };
        let mut prochaine = Instant::now();
        loop {
            let (image, duree) = match lecteur.suivante() {
                Ok(i) => {
                    let taille = i.taille.map(|c| c as usize);
                    let image = egui::ColorImage::from_rgba_unmultiplied(taille, &i.octets);
                    (Ok(image), i.duree)
                }
                Err(e) => (Err(e), std::time::Duration::ZERO),
            };
            let echec = image.is_err();
            std::thread::sleep(prochaine.saturating_duration_since(Instant::now()));
            if envoi.send(image).is_err() || echec {
                ctx.request_repaint_of(hote);
                return;
            }
            ctx.request_repaint_of(hote);
            // Une lecture en retard ne se rattrape pas en accéléré.
            prochaine = (prochaine + duree).max(Instant::now());
        }
    });
    images
}

impl Gestionnaire {
    /// Relit les enregistrements hors du fil de l'interface.
    pub(super) fn relire_les_enregistrements(&mut self) {
        let e = &mut self.etagere;
        if e.lecture.is_some() {
            e.relire_ensuite = true;
            return;
        }
        let (envoi, recu) = mpsc::channel();
        let (bibliotheque, ctx, hote) = (self.bibliotheque.clone(), self.ctx.clone(), self.hote);
        std::thread::spawn(move || {
            let _ = envoi.send(enregistrement::lister(&bibliotheque));
            ctx.request_repaint_of(hote);
        });
        e.lecture = Some(recu);
    }

    pub(super) fn recevoir_les_enregistrements(&mut self) {
        let e = &mut self.etagere;
        let Some(lecture) = &e.lecture else {
            return;
        };
        match lecture.try_recv() {
            Err(TryRecvError::Empty) => return,
            Ok(liste) => {
                let choisi = e.choisi.take();
                e.choisi = choisi.filter(|c| liste.iter().any(|r| &r.fichier == c));
                e.liste = Some(liste);
            }
            Err(TryRecvError::Disconnected) => {
                e.liste.get_or_insert_default();
            }
        }
        e.lecture = None;
        if std::mem::take(&mut e.relire_ensuite) {
            self.relire_les_enregistrements();
        }
    }

    pub(super) fn nombre_d_enregistrements(&self) -> usize {
        self.etagere.liste.as_ref().map_or(0, Vec::len)
    }

    /// Montre cet enregistrement choisi, et le lit.
    pub fn lire_un_enregistrement(&mut self, fichier: &Path) {
        self.vue = Vue::Enregistrements;
        self.recherche.clear();
        self.etagere.choisi = Some(fichier.to_path_buf());
        self.etagere.defiler = true;
        self.agir(Acte::Lire);
    }

    fn choisi(&self) -> Option<&Range> {
        let choisi = self.etagere.choisi.as_ref()?;
        self.etagere
            .liste
            .as_ref()?
            .iter()
            .find(|r| &r.fichier == choisi)
    }

    /// Ceux que la recherche garde : leur nom ou leur projet contient chacun de ses mots.
    fn enregistrements_montres(&self) -> Vec<Range> {
        let mots: Vec<_> = self
            .recherche
            .split_whitespace()
            .map(str::to_lowercase)
            .collect();
        let repond = |r: &&Range| {
            let texte = format!("{} {}", r.nom, r.projet.as_deref().unwrap_or_default());
            let texte = texte.to_lowercase();
            mots.iter().all(|m| texte.contains(m))
        };
        let liste = self.etagere.liste.as_deref().unwrap_or_default();
        liste.iter().filter(repond).cloned().collect()
    }

    pub(super) fn agir(&mut self, acte: Acte) {
        let t = &tr().enregistrement;
        let Some(fichier) = self.etagere.choisi.clone() else {
            if let Acte::Choisir(fichier) = acte {
                self.etagere.choisi = Some(fichier);
            }
            return;
        };
        match acte {
            Acte::Choisir(fichier) => self.etagere.choisi = Some(fichier),
            Acte::Lire => match enregistrement::format_de(&fichier) {
                Some(Format::Mp4) => {
                    if let Err(e) = plateforme::ouvrir_fichier(&fichier) {
                        self.signaler((t.ne_se_lit_pas)(&e));
                    }
                }
                _ => {
                    let images = jouer(fichier.clone(), self.ctx.clone(), self.hote);
                    self.etagere.lu = Some(Lecture {
                        fichier,
                        images,
                        texture: None,
                    });
                    self.ctx.request_repaint_of(self.hote);
                }
            },
            Acte::Copier => {
                match enregistrement::copier(&self.ctx, &fichier, &self.configuration) {
                    Ok(texte) => {
                        composants::confirmer(&self.ctx, composants::cle(COPIE));
                        self.dire(texte);
                    }
                    Err(e) => self.signaler((tr().commun.impossible_de_copier)(&e)),
                }
            }
            Acte::Glisser => {
                let glisse = enregistrement::verifier(&self.configuration).and_then(|()| {
                    let fini = enregistrement::relire(&fichier)?;
                    let image = reduire_lisse(&fini.affiche, [192, 192]);
                    let apercu = encoder_png(&image).map_err(|e| e.to_string())?;
                    let absolu = std::fs::canonicalize(&fichier).map_err(|e| e.to_string())?;
                    let ctx = self.ctx.clone();
                    plateforme::glisser_depuis(&self.titre_hote, absolu, apercu, ctx, None)
                });
                if let Err(e) = glisse {
                    self.signaler((tr().commun.glisser_impossible)(&e));
                }
            }
            Acte::Montrer => {
                if let Err(e) = plateforme::montrer_dans_le_dossier(&fichier) {
                    self.signaler((tr().bibliotheque.dossier_ne_s_ouvre_pas)(&e));
                }
            }
            Acte::Jeter => {
                let Some(range) = self.choisi().cloned() else {
                    return;
                };
                match enregistrement::jeter(&range, self.corbeille.as_ref()) {
                    Ok(()) => {
                        self.etagere.choisi = None;
                        self.dire((tr().bibliotheque.dans_la_corbeille)(&range.nom));
                    }
                    Err(e) => self.signaler((tr().bibliotheque.corbeille_interrompue)(&e)),
                }
                self.relire_les_enregistrements();
            }
        }
    }

    /// Le clavier de cette vue : le même que celui des captures.
    pub(super) fn clavier_des_enregistrements(&mut self, ctx: &egui::Context) {
        let saisie = ctx.egui_wants_keyboard_input();
        if ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::F)))
        {
            self.focaliser_la_recherche = true;
        }
        if saisie {
            return;
        }
        if ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Copy))) {
            self.agir(Acte::Copier);
        }
        let touche = |modifieur, touche| ctx.input_mut(|i| i.consume_key(modifieur, touche));
        if touche(Modifiers::NONE, Key::Delete) || touche(Modifiers::COMMAND, Key::Backspace) {
            self.agir(Acte::Jeter);
        }
        if touche(Modifiers::NONE, Key::Enter) {
            self.agir(Acte::Lire);
        }
        if touche(Modifiers::NONE, Key::Escape) {
            if self.recherche.is_empty() {
                self.etagere.choisi = None;
            } else {
                self.recherche.clear();
            }
        }
        let colonnes = self.etagere.colonnes.max(1) as isize;
        for (fleche, pas) in [
            (Key::ArrowLeft, -1),
            (Key::ArrowRight, 1),
            (Key::ArrowUp, -colonnes),
            (Key::ArrowDown, colonnes),
        ] {
            if touche(Modifiers::NONE, fleche) {
                let montres = self.enregistrements_montres();
                let ici = montres
                    .iter()
                    .position(|r| Some(&r.fichier) == self.etagere.choisi.as_ref());
                let vers = match ici {
                    Some(i) => i.checked_add_signed(pas).filter(|v| *v < montres.len()),
                    None => (!montres.is_empty()).then_some(0),
                };
                if let Some(vers) = vers {
                    self.etagere.choisi = Some(montres[vers].fichier.clone());
                    self.etagere.defiler = true;
                }
            }
        }
    }

    /// La tête de la fenêtre devant les enregistrements : les mêmes places que devant les
    /// captures.
    pub(super) fn tete_des_enregistrements(&mut self, ctx: &egui::Context) -> chrome::Tete {
        let choisi = self.choisi().is_some();
        let (b, t) = (&tr().bibliotheque, &tr().enregistrement);
        let copier = KeyboardShortcut::new(Modifiers::COMMAND, Key::C);
        chrome::Tete {
            alignee_sur: largeur_des_projets(apparence::mesures()) + MARGE,
            recherche: chrome::Recherche {
                cle: RECHERCHE,
                texte: self.recherche.clone(),
                invite: b.invite_de_recherche.into(),
                focaliser: std::mem::take(&mut self.focaliser_la_recherche),
            },
            gestes: vec![
                Element::Groupe(Groupe::new(
                    GESTES,
                    Genre::Actions,
                    vec![
                        chrome::Article::new(Icone::Supprimer, b.mettre_a_la_corbeille)
                            .permis(choisi)
                            .raccourci(Some(touche_de_la_corbeille().into())),
                        chrome::Article::new(Icone::Lire, t.lire)
                            .permis(choisi)
                            .raccourci(Some("↩".into())),
                        chrome::Article::new(Icone::Dossier, nom_du_gestionnaire_de_fichiers())
                            .permis(choisi),
                    ],
                )),
                Element::Principal {
                    cle: COPIER,
                    icone: Icone::Copier,
                    texte: tr().commun.copier.into(),
                    detail: t.copier_le_fichier.into(),
                    raccourci: Some(ctx.format_shortcut(&copier)),
                    permis: choisi,
                    confirmation: Some(COPIE),
                },
            ],
        }
    }

    pub(super) fn actes_de_la_tete(&mut self, evenements: Vec<Evenement>) {
        for evenement in evenements {
            match evenement {
                Evenement::Texte {
                    cle: RECHERCHE,
                    texte,
                } => self.recherche = texte,
                Evenement::Clic { cle: GESTES, index } => self.agir(match index {
                    0 => Acte::Jeter,
                    1 => Acte::Lire,
                    _ => Acte::Montrer,
                }),
                Evenement::Clic { cle: COPIER, .. } => self.agir(Acte::Copier),
                _ => {}
            }
        }
    }

    /// Ce que dit le pied : l'enregistrement choisi, ou combien il y en a.
    pub(super) fn etat_des_enregistrements(&self) -> (String, String) {
        match self.choisi() {
            Some(r) => (r.nom.clone(), detail(r)),
            None => {
                let n = self.enregistrements_montres().len();
                (tr().enregistrement.nom.to_owned(), n.to_string())
            }
        }
    }

    pub(super) fn toile_des_enregistrements(&mut self, ui: &mut egui::Ui) {
        self.zone_toile = Some(ui.max_rect());
        let j = apparence::jetons();
        let (b, t) = (&tr().bibliotheque, &tr().enregistrement);
        let Some(liste) = &self.etagere.liste else {
            centre(ui, &j, Icone::Video, b.lecture_de_la_bibliotheque, "");
            return;
        };
        if liste.is_empty() {
            centre(ui, &j, Icone::Video, t.aucun, t.aucun_detail);
            return;
        }
        let montres = self.enregistrements_montres();
        if montres.is_empty() {
            let titre = (b.rien_ne_repond)(self.recherche.trim());
            centre(ui, &j, Icone::Chercher, &titre, "");
            return;
        }
        let actes = egui::ScrollArea::vertical()
            .id_salt("enregistrements")
            .auto_shrink([false, false])
            .show(ui, |ui| self.grille_des_enregistrements(ui, &montres))
            .inner;
        for acte in actes {
            self.agir(acte);
        }
    }

    fn grille_des_enregistrements(&mut self, ui: &mut egui::Ui, montres: &[Range]) -> Vec<Acte> {
        let utile = ui.available_width() - 2.0 * MARGE;
        let colonnes = (((utile + ECART.x) / (TUILE_MIN + ECART.x)).floor() as usize).max(1);
        let large = (utile - (colonnes - 1) as f32 * ECART.x) / colonnes as f32;
        let case = taille_de_tuile(large.min(TUILE_MIN + 44.0).floor(), Forme::Fenetre);
        self.etagere.colonnes = colonnes;
        let defiler = std::mem::take(&mut self.etagere.defiler);
        let j = apparence::jetons();
        let mut actes = Vec::new();
        ui.add_space(8.0);
        for mois in montres.chunk_by(|a, b| a.mois == b.mois) {
            let (tete, _) = ui
                .allocate_exact_size(Vec2::new(ui.available_width(), ENTETE_MOIS), Sense::hover());
            let titre = tete.with_min_x(tete.left() + MARGE);
            entete(ui, &j, titre, &mois[0].mois, Forme::Fenetre);
            for rangee in mois.chunks(colonnes) {
                let (place, _) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), case.y + ECART.y),
                    Sense::hover(),
                );
                for (n, range) in rangee.iter().enumerate() {
                    let x = place.left() + MARGE + n as f32 * (case.x + ECART.x);
                    let rect = Rect::from_min_size(Pos2::new(x, place.top()), case);
                    let choisi = self.etagere.choisi.as_ref() == Some(&range.fichier);
                    if choisi && defiler {
                        ui.scroll_to_rect(rect.expand(ECART.y), None);
                    }
                    if ui.is_rect_visible(rect) {
                        actes.extend(self.tuile_d_enregistrement(ui, &j, rect, range, choisi));
                    }
                }
            }
        }
        ui.add_space(MARGE);
        actes
    }

    fn tuile_d_enregistrement(
        &mut self,
        ui: &mut egui::Ui,
        j: &Jetons,
        rect: Rect,
        range: &Range,
        choisi: bool,
    ) -> Vec<Acte> {
        let mut actes = Vec::new();
        let id = Id::unique(("enregistrement", &range.fichier));
        let reponse = ui.interact(rect, id, Sense::click_and_drag());
        reponse.widget_info(|| {
            egui::WidgetInfo::selected(egui::Role::Button, true, choisi, &range.nom)
        });
        let t = composants::survol(ui, &reponse, true);
        let ppp = ui.ctx().pixels_per_point();
        let coin = Pos2::new(
            (rect.left() * ppp).round() / ppp,
            (rect.top() * ppp).round() / ppp,
        );
        let case = Rect::from_min_size(coin, image_de_tuile(rect.width()));
        let mut infobulle = range.nom.clone();
        let texture = match apercus::signature_protegee(&range.fichier)
            .map(|s| self.apercus.apercu(&range.fichier, s))
        {
            Some(Apercu::Pret(texture)) => Some(texture),
            Some(Apercu::Echec(echec)) => {
                infobulle.push_str(&(tr().bibliotheque.apercu_illisible)(echec));
                None
            }
            _ => None,
        };
        let illisible = texture.is_none() && infobulle.len() > range.nom.len();
        dessiner_l_image(ui.painter(), j, ppp, case, texture, choisi, t);
        if illisible {
            let milieu = Rect::from_center_size(case.center(), Vec2::splat(24.0));
            icones::dessiner(ui.painter(), milieu, Icone::Alerte, j.erreur, j.bloc);
        } else {
            crate::carte::plaque_de_la_duree(ui.painter(), case, format_ecrit(range.format), 1.0);
        }
        let m = apparence::mesures();
        let ctx = ui.ctx().clone();
        let haut = case.bottom() + AVANT_LA_LEGENDE;
        let ecrire = |texte: &str, police, encre, y: f32| {
            let galee = composants::ligne_coupee(&ctx, texte, police, encre, case.width());
            ui.painter().galley(Pos2::new(case.left(), y), galee, encre);
        };
        let application = bibliotheque::application_du_nom(&range.nom);
        let titre = application.unwrap_or_else(|| range.nom.clone());
        ecrire(&titre, apparence::gras(m.texte), j.texte, haut);
        let dessous = haut + (m.texte * 1.25).ceil() + 2.0;
        let petite = FontId::proportional(m.petit);
        ecrire(&detail(range), petite, j.texte_second, dessous);

        let reponse = reponse.on_hover_text(infobulle);
        let choisir = Acte::Choisir(range.fichier.clone());
        if reponse.clicked() || reponse.secondary_clicked() {
            actes.push(choisir.clone());
        }
        if reponse.double_clicked() {
            actes.extend([choisir.clone(), Acte::Lire]);
        }
        if reponse.drag_started() {
            actes.extend([choisir.clone(), Acte::Glisser]);
        }
        reponse.context_menu(|ui| {
            let choix = [
                (tr().enregistrement.lire, Acte::Lire),
                (tr().enregistrement.copier_le_fichier, Acte::Copier),
                (nom_du_gestionnaire_de_fichiers(), Acte::Montrer),
                (tr().bibliotheque.mettre_a_la_corbeille, Acte::Jeter),
            ];
            for (texte, acte) in choix {
                if acte == Acte::Jeter {
                    ui.separator();
                }
                if ui.button(texte).clicked() {
                    actes.extend([choisir.clone(), acte]);
                    ui.close();
                }
            }
        });
        actes
    }

    /// La page d'un GIF qui se lit, à la place de la bibliothèque : rend faux s'il n'y en a pas.
    pub(super) fn page_de_la_lecture(&mut self, ui: &mut egui::Ui) -> bool {
        let Some(lu) = &mut self.etagere.lu else {
            return false;
        };
        let mut echec = None;
        while let Ok(image) = lu.images.try_recv() {
            match image {
                Ok(image) => match &mut lu.texture {
                    Some(t) => t.set(image, egui::TextureOptions::LINEAR),
                    None => {
                        let nom = "enregistrement-lu";
                        let options = egui::TextureOptions::LINEAR;
                        lu.texture = Some(self.ctx.load_texture(nom, image, options));
                    }
                },
                Err(e) => echec = Some(e),
            }
        }
        let j = apparence::jetons();
        let ctx = ui.ctx().clone();
        let mut fini = echec.is_some()
            || ctx.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::Escape)
                    || i.consume_key(Modifiers::NONE, Key::Enter)
            });
        let mut copier = ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::Copy)));
        let nom = lu.fichier.file_name().unwrap_or_default();
        let nom = nom.to_string_lossy();
        egui::Panel::top("tete-de-la-lecture")
            .exact_size(chrome::HAUTEUR_DE_TETE)
            .frame(
                Frame::new()
                    .fill(j.chrome)
                    .inner_margin(Margin::symmetric(14, 0)),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    fini |= composants::bouton_secondaire(ui, tr().classement.retour).clicked();
                    ui.add_space(8.0);
                    ui.label(RichText::new(nom).color(j.texte));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let texte = tr().enregistrement.copier_le_fichier;
                        copier |= composants::bouton_secondaire(ui, texte).clicked();
                    });
                });
            });
        egui::CentralPanel::default()
            .frame(Frame::new().fill(j.toile))
            .show(ui, |ui| {
                let zone = ui.max_rect();
                self.zone_toile = Some(zone);
                if let Some(texture) = &lu.texture {
                    // Un pixel du fichier pour un pixel de l'écran, réduit s'il ne tient pas.
                    let taille = texture.size_vec2() / ctx.pixels_per_point();
                    let place = zone.shrink(24.0);
                    let s = (place.width() / taille.x)
                        .min(place.height() / taille.y)
                        .min(1.0);
                    let image = Rect::from_center_size(zone.center(), taille * s.max(0.01));
                    let toute = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                    ui.painter()
                        .image(texture.id(), image, toute, Color32::WHITE);
                }
            });
        if copier {
            self.agir(Acte::Copier);
        }
        if let Some(e) = echec {
            self.signaler((tr().enregistrement.ne_se_lit_pas)(&e));
        }
        if fini || self.fermer {
            self.etagere.lu = None;
            ctx.request_repaint();
        }
        if let Some(zone) = self.zone_toile {
            composants::bandeau(&ctx, zone, &mut self.message, "bibliotheque");
        }
        true
    }
}

fn format_ecrit(format: Format) -> &'static str {
    match format {
        Format::Gif => tr().selection.gif,
        Format::Mp4 => tr().selection.video,
    }
}

/// `Client A · 31 déc. · 14:02 · 1,2 Mo`.
fn detail(range: &Range) -> String {
    let quand = quand_du_nom(&range.nom);
    let poids = (tr().enregistrement.poids)(range.octets);
    let parts = [range.projet.clone(), quand, Some(poids)];
    parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

#[cfg(test)]
mod tests {
    use super::super::tests::{dossier, lire, ranger};
    use super::*;
    use crate::composants::banc;
    use crate::enregistrement::essai::range;
    use crate::langue::Langue;
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    #[derive(Clone, Default)]
    struct Carnet(Arc<Mutex<Vec<PathBuf>>>);

    impl Corbeille for Carnet {
        fn jeter(&self, chemin: &Path) -> Result<(), String> {
            std::fs::remove_file(chemin).map_err(|e| e.to_string())?;
            self.0.lock().unwrap().push(chemin.to_path_buf());
            Ok(())
        }
    }

    fn attendre(g: &mut Gestionnaire, jusqu_a: impl Fn(&Gestionnaire) -> bool) {
        let debut = Instant::now();
        while !jusqu_a(g) {
            assert!(debut.elapsed() < Duration::from_secs(10));
            g.recevoir_les_enregistrements();
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Une bibliothèque d'une capture et de deux enregistrements, sa vue ouverte.
    fn banc_de(nom: &str) -> (Gestionnaire, Carnet, [PathBuf; 2], banc::Fenetre) {
        let racine = dossier(nom);
        let b = Bibliotheque::a(racine.clone());
        ranger(&b, 5, "Mail");
        let gif = range(&b, 2, "Safari", Format::Gif);
        let mp4 = range(&b, 7, "Aperçu", Format::Mp4);
        let vue = banc::Fenetre::nouvelle();
        let ctx = vue.contexte();
        let configuration = Partage::depuis(Err("pas de configuration".into()));
        let mut g = Gestionnaire::new(&ctx, &racine, configuration);
        let carnet = Carnet::default();
        g.corbeille = Box::new(carnet.clone());
        lire(&mut g);
        g.relire_les_enregistrements();
        attendre(&mut g, |g| g.etagere.liste.is_some());
        g.vue = Vue::Enregistrements;
        (g, carnet, [gif, mp4], vue)
    }

    /// Les deux se retrouvent, le plus récent d'abord ; la recherche les trouve par leur nom, et
    /// les captures n'en sont pas encombrées.
    #[test]
    fn les_enregistrements_ont_leur_vue() {
        let (mut g, _, [gif, mp4], mut vue) = banc_de("vue-des-enregistrements");
        let fichiers = |g: &Gestionnaire| -> Vec<_> {
            let montres = g.enregistrements_montres();
            montres.into_iter().map(|r| r.fichier).collect()
        };
        assert_eq!(fichiers(&g), [mp4.clone(), gif.clone()]);
        assert_eq!(g.inventaire.as_ref().unwrap().captures.len(), 1);
        vue.reposer(|ui| g.toile_des_enregistrements(ui));
        for texte in ["Safari", "Aperçu", tr().selection.gif, tr().selection.video] {
            assert!(vue.affiche(texte), "{texte}");
        }
        assert!(!vue.affiche("Mail"));
        g.recherche = "SAFARI 14.02".into();
        assert_eq!(fichiers(&g), [gif]);
        g.recherche = "absent".into();
        vue.reposer(|ui| g.toile_des_enregistrements(ui));
        assert!(vue.affiche(&(tr().bibliotheque.rien_ne_repond)("absent")));
        let _ = std::fs::remove_dir_all(g.bibliotheque.racine());
    }

    /// Un clic choisit ; *Lire* anime le GIF, en boucle, et Échap rend la bibliothèque.
    #[test]
    fn un_gif_se_lit_dans_la_bibliotheque() {
        let (mut g, _, [gif, _], mut vue) = banc_de("gif-lu");
        vue.reposer(|ui| g.toile_des_enregistrements(ui));
        vue.cliquer("Safari", |ui| g.toile_des_enregistrements(ui));
        assert_eq!(g.etagere.choisi.as_ref(), Some(&gif));
        g.agir(Acte::Lire);
        // Rouge, bleu, puis rouge encore : la boucle est reprise.
        let mut vus: Vec<egui::Color32> = Vec::new();
        let debut = Instant::now();
        while vus.len() < 3 {
            assert!(debut.elapsed() < Duration::from_secs(10), "{vus:?}");
            let lu = g.etagere.lu.as_ref().unwrap();
            if let Ok(image) = lu.images.recv_timeout(Duration::from_secs(5)) {
                vus.push(image.unwrap().pixels[0]);
            }
        }
        assert!(
            vus[0].r() > 150 && vus[1].b() > 150 && vus[2] == vus[0],
            "{vus:?}"
        );
        vue.taille = egui::vec2(900.0, 600.0);
        vue.passe(vec![], |ui| assert!(g.page_de_la_lecture(ui)));
        assert!(vue.affiche("2026-12-31 14.02.00 Safari.gif"));
        vue.touche(Key::Escape, |ui| g.page_de_la_lecture(ui));
        assert!(g.etagere.lu.is_none());
        let _ = std::fs::remove_dir_all(g.bibliotheque.racine());
    }

    /// Jeté, il quitte la liste ; son voisin reste.
    #[test]
    fn un_enregistrement_se_jette() {
        let (mut g, carnet, [gif, mp4], _) = banc_de("enregistrement-jete");
        g.agir(Acte::Jeter);
        assert!(carnet.0.lock().unwrap().is_empty(), "rien de choisi");
        g.agir(Acte::Choisir(gif.clone()));
        g.agir(Acte::Jeter);
        assert_eq!(*carnet.0.lock().unwrap(), [gif]);
        attendre(&mut g, |g| g.nombre_d_enregistrements() == 1);
        assert_eq!(g.enregistrements_montres()[0].fichier, mp4);
        assert_eq!(g.etagere.choisi, None);
        let _ = std::fs::remove_dir_all(g.bibliotheque.racine());
    }

    /// Le poids s'écrit dans l'unité qui se lit, avec la virgule ou le point de la langue.
    #[test]
    fn le_poids_se_lit() {
        let [fr, en] = [Langue::Francais, Langue::Anglais].map(|l| l.textes().enregistrement.poids);
        for (octets, attendu, traduit) in [
            (640, "1 Ko", "1 KB"),
            (304_000, "304 Ko", "304 KB"),
            (1_240_000, "1,2 Mo", "1.2 MB"),
            (48_600_000, "48,6 Mo", "48.6 MB"),
            (312_400_000, "312 Mo", "312 MB"),
            (2_340_000_000, "2,3 Go", "2.3 GB"),
        ] {
            let sans_insecable = |t: String| t.replace(['\u{a0}', '\u{202f}'], " ");
            assert_eq!(sans_insecable(fr(octets)), attendu);
            assert_eq!(sans_insecable(en(octets)), traduit);
        }
    }
}
