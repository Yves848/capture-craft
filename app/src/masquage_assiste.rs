//! Le masquage assisté dans l'éditeur (issue #62, ADR 0049) : le panneau où l'on coche ce
//! que la lecture de l'image propose de masquer, et les zones qu'il montre sur la capture.
//!
//! Le bouton de la barre de l'outil masque lance la lecture de l'image d'origine dans un fil
//! à part ([`crate::lecture::lancer_les_mots`]) ; le cœur en tire les propositions
//! ([`ccraft_coeur::proposer`]). Trois règles, que les essais tiennent :
//!
//! - **rien n'est masqué sans être montré** : chaque proposition paraît sur la capture et dans
//!   la liste, décochée ; seul le bouton *Masquer* pose des masques, et seulement ceux qu'on a
//!   cochés ;
//! - **un masque posé est ordinaire** : un aplat ou une mosaïque, qui s'annule, se déplace et se
//!   supprime comme ceux qu'on trace ([`crate::modele::Edition::masquer_les_zones`]) ;
//! - **rien ne dit « tout est masqué »** : une liste vide dit qu'aucune zone n'est proposée, et
//!   le panneau rappelle toujours que la lecture ne voit pas tout.
//!
//! Sous Linux, le système n'a pas de moteur de lecture : le panneau le dit, sans rien lancer.

use std::sync::Arc;
use std::sync::mpsc::{Receiver, TryRecvError};

use ccraft_coeur::{
    Annotation, GenreDeSecret, LigneLue, Origine, OrigineChargee, Point, Proposition, RectPx,
    deja_masquee, proposer,
};
use eframe::egui::{
    self, Align, Color32, Frame, Layout, Margin, Painter, Rect, RichText, Shape, Stroke,
    StrokeKind, Vec2,
};

use crate::apparence;
use crate::composants;
use crate::icones::Icone;
use crate::langue::tr;
use crate::modele::Motif;

/// La largeur du panneau, en points.
pub const LARGEUR: f32 = 300.0;
/// Sa marge intérieure.
const MARGE: i8 = 12;
/// Le plus de caractères d'une proposition que montre une ligne de la liste.
const CARACTERES_MAX: usize = 36;

/// Le masquage assisté d'une capture : sa lecture, puis ce qu'elle propose.
pub struct Masquage {
    /// L'image lue : une capture accolée en fait une autre, et les zones ne lui vont plus.
    origine: Origine,
    /// Ses pixels, partagés avec l'éditeur : le cœur y mesure l'encre de chaque proposition.
    chargee: Arc<OrigineChargee>,
    etat: Etat,
    /// Le motif des masques à poser : une mosaïque ou un aplat, jamais une pixelisation.
    motif: Motif,
    /// La proposition sous le pointeur, dans la liste ou sur la capture.
    survolee: Option<usize>,
}

enum Etat {
    /// Sous Linux, rien ne se lit : le panneau s'ouvre sur l'échec.
    #[cfg_attr(
        not(any(target_os = "macos", target_os = "windows", test)),
        allow(dead_code)
    )]
    Lecture(Receiver<Result<Vec<LigneLue>, String>>),
    /// Toutes les propositions de la lecture, même celles qu'un masque couvre : un Annuler
    /// qui retire ce masque doit les faire revenir.
    Pret(Vec<Proposee>),
    Echec(String),
}

struct Proposee {
    proposition: Proposition,
    cochee: bool,
    /// Son encre est sous un aplat ou une mosaïque du document : la liste et la capture ne la
    /// montrent pas, elle est comptée à part ([`Masquage::accorder`]).
    deja: bool,
    /// Un rognage l'a ôtée de l'image (ADR 0059) : il n'y a rien à y masquer.
    otee: bool,
}

/// Ce que le panneau demande à l'éditeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Demande {
    /// Masquer les zones cochées.
    Masquer,
    Fermer,
}

impl Masquage {
    /// Lit `chargee`, l'image d'origine désignée par `origine`, dans un fil à part ; `reveil`
    /// redessine l'éditeur quand la lecture est rendue. `motif` : celui des réglages, dont la
    /// pixelisation devient une mosaïque.
    #[cfg(any(target_os = "macos", target_os = "windows"))]
    pub fn lancer(
        origine: &Origine,
        chargee: Arc<OrigineChargee>,
        langue: Option<String>,
        motif: Motif,
        reveil: impl Fn() + Send + 'static,
    ) -> Masquage {
        let attente = crate::lecture::lancer_les_mots(chargee.image().clone(), langue, reveil);
        Masquage::nouveau(origine, chargee, Etat::Lecture(attente), motif)
    }

    /// Sous Linux, pas de moteur : le panneau le dit, et rien n'est lancé.
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    pub fn lancer(
        origine: &Origine,
        chargee: Arc<OrigineChargee>,
        _langue: Option<String>,
        motif: Motif,
        _reveil: impl Fn() + Send + 'static,
    ) -> Masquage {
        let raison = tr().masquage_assiste.pas_de_moteur.to_owned();
        Masquage::nouveau(origine, chargee, Etat::Echec(raison), motif)
    }

    fn nouveau(
        origine: &Origine,
        chargee: Arc<OrigineChargee>,
        etat: Etat,
        motif: Motif,
    ) -> Masquage {
        Masquage {
            origine: origine.clone(),
            chargee,
            etat,
            motif: if motif == Motif::Aplat {
                Motif::Aplat
            } else {
                Motif::Mosaique
            },
            survolee: None,
        }
    }

    /// Les propositions valent-elles pour l'image d'origine `origine` ?
    pub fn vaut_pour(&self, origine: &Origine) -> bool {
        self.origine == *origine
    }

    pub fn en_lecture(&self) -> bool {
        matches!(self.etat, Etat::Lecture(_))
    }

    /// Prend la lecture si elle est rendue : les propositions de ce qu'elle a lu, chacune
    /// décochée. Rend vrai si l'état a changé. [`Masquage::accorder`] dit ensuite lesquelles
    /// un masque couvre déjà.
    pub fn recevoir(&mut self) -> bool {
        let Etat::Lecture(attente) = &self.etat else {
            return false;
        };
        let lu = match attente.try_recv() {
            Ok(lu) => lu,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => Err(tr().masquage_assiste.fil_arrete.to_owned()),
        };
        self.etat = match lu {
            Ok(lignes) => Etat::Pret(
                proposer(&lignes, self.chargee.image())
                    .into_iter()
                    .map(|proposition| Proposee {
                        proposition,
                        cochee: false,
                        deja: false,
                        otee: false,
                    })
                    .collect(),
            ),
            Err(raison) => Etat::Echec(raison),
        };
        true
    }

    /// Marque les propositions que les aplats et les mosaïques de `annotations` couvrent déjà
    /// — celles qu'on vient de masquer, celles qu'on avait masquées à la main —, et les
    /// décoche : la liste et la capture ne les montrent plus. Celles qu'un Annuler découvre
    /// reviennent, décochées. Celles qui sont hors de `gardee`, ce que le rognage laisse de
    /// l'image, s'en vont de même. À appeler à chaque image : le document change sous le
    /// panneau.
    pub fn accorder(&mut self, annotations: &[Annotation], gardee: RectPx) {
        let image = self.chargee.image();
        let (largeur, hauteur) = (image.largeur(), image.hauteur());
        let Etat::Pret(propositions) = &mut self.etat else {
            return;
        };
        for p in propositions {
            p.deja = deja_masquee(p.proposition.encre, annotations, largeur, hauteur);
            p.otee = !se_touchent(p.proposition.zone, gardee);
            if p.deja || p.otee {
                p.cochee = false;
            }
        }
    }

    fn propositions(&self) -> &[Proposee] {
        match &self.etat {
            Etat::Pret(propositions) => propositions,
            _ => &[],
        }
    }

    fn propositions_mut(&mut self) -> &mut [Proposee] {
        match &mut self.etat {
            Etat::Pret(propositions) => propositions,
            _ => &mut [],
        }
    }

    /// Les propositions que montrent la liste et la capture, avec leur indice : celles qu'aucun
    /// masque ne couvre.
    fn montrees(&self) -> impl Iterator<Item = (usize, &Proposee)> {
        self.propositions()
            .iter()
            .enumerate()
            .filter(|(_, p)| p.se_montre())
    }

    /// Reste-t-il une proposition à montrer ?
    pub fn reste_a_proposer(&self) -> bool {
        self.montrees().next().is_some()
    }

    /// Coche la proposition `indice`, ou la décoche.
    pub fn basculer(&mut self, indice: usize) {
        if let Some(p) = self.propositions_mut().get_mut(indice)
            && p.se_montre()
        {
            p.cochee = !p.cochee;
        }
    }

    fn cocher_le_genre(&mut self, genre: GenreDeSecret, cochee: bool) {
        for p in self.propositions_mut() {
            if p.proposition.genre == genre && p.se_montre() {
                p.cochee = cochee;
            }
        }
    }

    /// Le motif des masques à poser.
    pub fn motif(&self) -> Motif {
        self.motif
    }

    /// Les zones cochées, à masquer.
    pub fn zones_cochees(&self) -> Vec<RectPx> {
        self.montrees()
            .filter(|(_, p)| p.cochee)
            .map(|(_, p)| p.proposition.zone)
            .collect()
    }

    /// La proposition dont la zone contient `point`, en pixels de l'image : la plus petite,
    /// quand elles se chevauchent.
    pub fn sous(&self, point: Point) -> Option<usize> {
        self.montrees()
            .filter(|(_, p)| {
                let z = p.proposition.zone;
                point.x >= z.x as f32
                    && point.y >= z.y as f32
                    && point.x < (z.x + z.largeur) as f32
                    && point.y < (z.y + z.hauteur) as f32
            })
            .min_by_key(|(_, p)| {
                u64::from(p.proposition.zone.largeur) * u64::from(p.proposition.zone.hauteur)
            })
            .map(|(i, _)| i)
    }

    /// La proposition que le pointeur désigne sur la capture, s'il y en a une.
    pub fn survoler(&mut self, indice: Option<usize>) {
        if indice.is_some() {
            self.survolee = indice;
        }
    }

    /// Le panneau : son titre, la lecture en cours, la raison d'un échec, ou la liste des
    /// propositions par genre, le motif et le bouton *Masquer*. Il rappelle, quoi qu'il
    /// montre, que la lecture ne voit pas tout.
    pub fn afficher(&mut self, ui: &mut egui::Ui) -> Option<Demande> {
        let j = apparence::jetons(ui.ctx());
        let m = apparence::mesures();
        let t = &tr().masquage_assiste;
        let mut demande = None;
        self.survolee = None;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                Frame::new()
                    .inner_margin(Margin::same(MARGE))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(t.titre)
                                    .font(apparence::gras(m.texte))
                                    .color(j.texte),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let fermer = composants::bouton_icone(
                                    ui,
                                    Icone::Fermer,
                                    false,
                                    true,
                                    tr().commun.fermer,
                                    None,
                                );
                                if fermer.clicked() {
                                    demande = Some(Demande::Fermer);
                                }
                            });
                        });
                        ui.add_space(8.0);
                        match &self.etat {
                            Etat::Lecture(_) => {
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    ui.label(
                                        RichText::new(t.lecture_en_cours).color(j.texte_second),
                                    );
                                });
                            }
                            Etat::Echec(raison) => composants::echec(ui, raison),
                            Etat::Pret { .. } => {
                                if let Some(d) = self.liste(ui) {
                                    demande = Some(d);
                                }
                            }
                        }
                        ui.add_space(12.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(t.ne_voit_pas_tout)
                                    .size(m.petit)
                                    .color(j.texte_second),
                            )
                            .wrap(),
                        );
                    });
            });
        demande
    }

    /// La liste des propositions, par genre, chacune sa case ; une case par genre les coche
    /// toutes. Puis le motif, et le bouton qui masque.
    fn liste(&mut self, ui: &mut egui::Ui) -> Option<Demande> {
        let j = apparence::jetons(ui.ctx());
        let m = apparence::mesures();
        let t = &tr().masquage_assiste;
        let Etat::Pret(propositions) = &self.etat else {
            return None;
        };
        let deja = propositions.iter().filter(|p| p.deja && !p.otee).count();
        let n = self.montrees().count();
        let mut resume = (t.proposees)(n);
        if deja > 0 {
            resume = format!(
                "{resume}{}{}",
                tr().commun.separateur,
                (t.deja_masquees)(deja)
            );
        }
        ui.add(egui::Label::new(RichText::new(resume).color(j.texte)).wrap());
        ui.add_space(6.0);
        let mut basculer = Vec::new();
        let mut genres = Vec::new();
        for (rang, genre) in GenreDeSecret::TOUS.into_iter().enumerate() {
            let indices: Vec<usize> = self
                .montrees()
                .filter(|(_, p)| p.proposition.genre == genre)
                .map(|(i, _)| i)
                .collect();
            if indices.is_empty() {
                continue;
            }
            let mut toutes = indices.iter().all(|&i| self.propositions()[i].cochee);
            let nom = (t.genre_et_nombre)(t.genres[rang], indices.len());
            if ui
                .checkbox(
                    &mut toutes,
                    RichText::new(nom).font(apparence::gras(m.texte)),
                )
                .changed()
            {
                genres.push((genre, toutes));
            }
            ui.indent(("masquage-assiste", genre), |ui| {
                for &i in &indices {
                    let p = &self.propositions()[i];
                    let mut cochee = p.cochee;
                    let reponse = ui.checkbox(
                        &mut cochee,
                        RichText::new(abrege(&p.proposition.texte))
                            .monospace()
                            .color(j.texte),
                    );
                    if reponse.changed() {
                        basculer.push(i);
                    }
                    if reponse.hovered() {
                        self.survolee = Some(i);
                    }
                }
            });
            ui.add_space(4.0);
        }
        for (genre, cochee) in genres {
            self.cocher_le_genre(genre, cochee);
        }
        for i in basculer {
            self.basculer(i);
        }
        if n == 0 {
            return None;
        }
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t.masquer_par).color(j.texte));
            ui.radio_value(&mut self.motif, Motif::Mosaique, t.mosaique);
            ui.radio_value(&mut self.motif, Motif::Aplat, t.aplat);
        });
        ui.add_space(8.0);
        let cochees = self.zones_cochees().len();
        let masquer = composants::bouton_principal(
            ui,
            Some(Icone::Masque),
            &(t.masquer)(cochees),
            cochees > 0,
            None,
            None,
        );
        masquer.clicked().then_some(Demande::Masquer)
    }

    /// Les zones proposées, sur la capture : `cadre` est où l'image d'origine s'affiche, `s`
    /// ses points d'écran par pixel. Une zone cochée est pleine de l'accent ; une zone
    /// décochée, bordée de tirets. Celle qu'on survole, dans la liste ou sur la capture, se
    /// détache d'un liseré blanc.
    pub fn peindre(&self, peintre: &Painter, cadre: Rect, s: f32, accent: Color32) {
        for (i, p) in self.montrees() {
            let z = p.proposition.zone;
            let ecran = Rect::from_min_size(
                cadre.min + Vec2::new(z.x as f32 * s, z.y as f32 * s),
                Vec2::new(z.largeur as f32 * s, z.hauteur as f32 * s),
            );
            if self.survolee == Some(i) {
                peintre.rect_stroke(
                    ecran.expand(1.5),
                    2.0,
                    Stroke::new(3.0, Color32::WHITE),
                    StrokeKind::Outside,
                );
            }
            if p.cochee {
                peintre.rect_filled(ecran, 2.0, accent.gamma_multiply(0.55));
                peintre.rect_stroke(ecran, 2.0, Stroke::new(2.0, accent), StrokeKind::Outside);
            } else {
                peintre.rect_filled(ecran, 2.0, accent.gamma_multiply(0.12));
                let coins = [
                    ecran.left_top(),
                    ecran.right_top(),
                    ecran.right_bottom(),
                    ecran.left_bottom(),
                    ecran.left_top(),
                ];
                peintre.extend(Shape::dashed_line(
                    &coins,
                    Stroke::new(1.5, accent),
                    4.0,
                    3.0,
                ));
            }
        }
    }
}

impl Proposee {
    fn se_montre(&self) -> bool {
        !self.deja && !self.otee
    }
}

fn se_touchent(a: RectPx, b: RectPx) -> bool {
    a.x < b.x + b.largeur && b.x < a.x + a.largeur && a.y < b.y + b.hauteur && b.y < a.y + a.hauteur
}

/// Le texte d'une proposition tel que la liste le montre : sur une ligne, coupé d'une
/// ellipse au-delà de [`CARACTERES_MAX`] caractères.
fn abrege(texte: &str) -> String {
    let texte = texte.split_whitespace().collect::<Vec<_>>().join(" ");
    if texte.chars().count() <= CARACTERES_MAX {
        return texte;
    }
    let mut abrege: String = texte.chars().take(CARACTERES_MAX - 1).collect();
    abrege.push('…');
    abrege
}

/// Pour les essais : un masquage de `chargee` dont la lecture est `attente`.
#[cfg(test)]
fn en_attente(
    origine: &Origine,
    chargee: Arc<OrigineChargee>,
    attente: Receiver<Result<Vec<LigneLue>, String>>,
    motif: Motif,
) -> Masquage {
    Masquage::nouveau(origine, chargee, Etat::Lecture(attente), motif)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::{Couleur, Document, GenreMasque, ImageRvba, MotLu, ZoneMasque, encoder_png};
    use std::sync::mpsc;

    /// Une capture unie de 1000 × 400 : son origine, et ses pixels chargés.
    fn capture() -> (Origine, Arc<OrigineChargee>) {
        let image = ImageRvba::new(1000, 400, [30; 4].repeat(1000 * 400)).unwrap();
        let png = encoder_png(&image).unwrap();
        let origine = Document::nouveau("capture.png", &png).unwrap().0.origine;
        let chargee = OrigineChargee::charger(&origine, &png).unwrap();
        (origine, Arc::new(chargee))
    }

    fn origine() -> Origine {
        capture().0
    }

    fn attendre(attente: Receiver<Result<Vec<LigneLue>, String>>, motif: Motif) -> Masquage {
        let (origine, chargee) = capture();
        en_attente(&origine, chargee, attente, motif)
    }

    /// Une ligne lue, chaque mot à 10 pixels par caractère, haut de 20.
    fn ligne(texte: &str, x: f32, y: f32) -> LigneLue {
        let mut mots = Vec::new();
        let mut gauche = x;
        for mot in texte.split(' ') {
            let largeur = 10.0 * mot.chars().count() as f32;
            mots.push(MotLu {
                texte: mot.into(),
                cadre: [gauche, y, largeur, 20.0],
            });
            gauche += largeur + 10.0;
        }
        LigneLue {
            texte: texte.into(),
            cadre: [x, y, gauche - 10.0 - x, 20.0],
            mots,
        }
    }

    /// Une image dont rien n'est ôté.
    const TOUTE: RectPx = RectPx {
        x: 0,
        y: 0,
        largeur: u32::MAX,
        hauteur: u32::MAX,
    };

    /// Les textes que montrent la liste et la capture.
    fn montrees(m: &Masquage) -> Vec<&str> {
        m.montrees()
            .map(|(_, p)| p.proposition.texte.as_str())
            .collect()
    }

    /// Combien sont déjà sous un masque.
    fn deja(m: &Masquage) -> usize {
        m.propositions().iter().filter(|p| p.deja).count()
    }

    fn lu(lignes: Vec<LigneLue>, annotations: &[Annotation]) -> Masquage {
        let (vers, depuis) = mpsc::channel();
        let mut m = attendre(depuis, Motif::Mosaique);
        assert!(m.en_lecture());
        assert!(!m.recevoir(), "rien n'est encore rendu");
        vers.send(Ok(lignes)).unwrap();
        assert!(m.recevoir());
        assert!(!m.en_lecture());
        m.accorder(annotations, TOUTE);
        m
    }

    /// Rien n'est masqué sans être montré : chaque proposition arrive décochée, et les zones
    /// à masquer ne sont que celles qu'on coche.
    #[test]
    fn les_propositions_arrivent_decochees() {
        let mut m = lu(
            vec![
                ligne("alerte envoyée à exploitation@exemple.test", 0.0, 10.0),
                ligne("connexion à la base 10.20.30.40:5432", 0.0, 50.0),
            ],
            &[],
        );
        assert_eq!(m.propositions().len(), 2);
        assert!(m.zones_cochees().is_empty());
        m.basculer(1);
        assert_eq!(m.zones_cochees(), [m.propositions()[1].proposition.zone]);
        m.basculer(1);
        assert!(m.zones_cochees().is_empty());
    }

    /// Ce que le rognage ôte de l'image n'est plus à masquer (ADR 0059) : la liste et la
    /// capture ne le montrent pas, une case déjà cochée n'y pose pas de masque, et il n'est
    /// pas compté parmi ce qui est déjà masqué. Le rognage ôté, la proposition revient.
    #[test]
    fn ce_que_le_rognage_ote_n_est_pas_propose() {
        let mut m = lu(
            vec![
                ligne("alerte envoyée à exploitation@exemple.test", 0.0, 10.0),
                ligne("connexion à la base 10.20.30.40:5432", 0.0, 50.0),
            ],
            &[],
        );
        let basse = m.propositions()[1].proposition.zone;
        m.basculer(0);
        m.basculer(1);
        let gardee = RectPx {
            x: 0,
            y: 0,
            largeur: 1000,
            hauteur: basse.y,
        };
        m.accorder(&[], gardee);
        assert_eq!(m.montrees().count(), 1);
        assert_eq!(m.zones_cochees(), [m.propositions()[0].proposition.zone]);
        assert_eq!(deja(&m), 0);
        m.accorder(&[], TOUTE);
        assert_eq!(m.montrees().count(), 2);
        assert_eq!(m.zones_cochees().len(), 1, "elle revient décochée");
    }

    #[test]
    fn une_case_de_genre_les_coche_toutes() {
        let mut m = lu(
            vec![
                ligne("a@exemple.test", 0.0, 10.0),
                ligne("b@exemple.test", 0.0, 50.0),
                ligne("hôte 10.0.0.1", 0.0, 90.0),
            ],
            &[],
        );
        m.cocher_le_genre(GenreDeSecret::Courriel, true);
        assert_eq!(m.zones_cochees().len(), 2);
        m.cocher_le_genre(GenreDeSecret::Courriel, false);
        assert!(m.zones_cochees().is_empty());
    }

    /// Ce qu'un aplat couvre déjà ne revient pas dans la liste : il est compté à part.
    #[test]
    fn ce_qui_est_deja_masque_n_est_pas_propose() {
        let lignes = vec![
            ligne("a@exemple.test", 0.0, 10.0),
            ligne("b@exemple.test", 0.0, 50.0),
        ];
        let aplat = Annotation::Masque {
            zone: ZoneMasque::Rectangle(RectPx {
                x: 0,
                y: 0,
                largeur: 400,
                hauteur: 40,
            }),
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        };
        let m = lu(lignes, &[aplat]);
        assert_eq!(montrees(&m), ["b@exemple.test"]);
        assert_eq!(deja(&m), 1);
    }

    /// Un masque tracé à la main serre les mots de plus près que la marge d'une proposition :
    /// il suffit qu'il couvre les mots. Un pixel des mots découvert, et la proposition revient.
    #[test]
    fn un_masque_qui_serre_les_mots_suffit() {
        let lignes = || vec![ligne("hôte 10.20.30.40:5432", 100.0, 100.0)];
        let mots = lu(lignes(), &[]).propositions()[0].proposition.encre;
        let aplat = |zone: RectPx| Annotation::Masque {
            zone: ZoneMasque::Rectangle(zone),
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        };
        let m = lu(lignes(), &[aplat(mots)]);
        assert!(!m.reste_a_proposer());
        assert_eq!(deja(&m), 1);
        let court = RectPx {
            largeur: mots.largeur - 1,
            ..mots
        };
        assert_eq!(montrees(&lu(lignes(), &[aplat(court)])).len(), 1);
    }

    /// Une zone masquée quitte la liste et la capture ; un Annuler qui retire son masque la
    /// ramène, décochée — sans quoi un secret redevenu lisible ne serait plus proposé.
    #[test]
    fn une_zone_masquee_quitte_la_liste_et_revient_si_on_annule() {
        let mut m = lu(
            vec![
                ligne("a@exemple.test", 0.0, 10.0),
                ligne("b@exemple.test", 0.0, 50.0),
            ],
            &[],
        );
        m.basculer(0);
        let masque = Annotation::Masque {
            zone: ZoneMasque::Rectangle(m.zones_cochees()[0]),
            motif: GenreMasque::Mosaique {
                couleur: Couleur::opaque(90, 96, 112),
                grain: 6,
                graine: 1,
            },
        };
        m.accorder(std::slice::from_ref(&masque), TOUTE);
        assert_eq!(montrees(&m), ["b@exemple.test"]);
        assert_eq!(deja(&m), 1);
        assert!(m.reste_a_proposer());
        assert!(
            m.zones_cochees().is_empty(),
            "la zone masquée ne se masque pas deux fois"
        );
        m.accorder(&[], TOUTE);
        assert_eq!(montrees(&m), ["a@exemple.test", "b@exemple.test"]);
        assert!(m.zones_cochees().is_empty(), "revenue, elle est décochée");
        // Une zone masquée ne se coche pas, ni par sa case, ni par celle de son genre : sans
        // quoi, un Annuler la ramènerait cochée, prête à se masquer deux fois.
        m.accorder(std::slice::from_ref(&masque), TOUTE);
        m.basculer(0);
        m.cocher_le_genre(GenreDeSecret::Courriel, true);
        assert_eq!(m.zones_cochees().len(), 1);
        assert_eq!(m.sous(Point::new(5.0, 15.0)), None);
        m.accorder(&[], TOUTE);
        assert_eq!(montrees(&m).len(), 2);
        assert_eq!(
            m.zones_cochees().len(),
            1,
            "revenue, elle est encore décochée"
        );
    }

    /// Une lecture qui échoue, ou un fil qui s'arrête sans rien rendre, se dit : jamais une
    /// liste vide qui passerait pour « rien à masquer ».
    #[test]
    fn un_echec_de_la_lecture_se_dit() {
        let (vers, depuis) = mpsc::channel();
        let mut m = attendre(depuis, Motif::Mosaique);
        vers.send(Err("langue absente".into())).unwrap();
        assert!(m.recevoir());
        assert!(matches!(&m.etat, Etat::Echec(r) if r == "langue absente"));

        let (vers, depuis) = mpsc::channel::<Result<Vec<LigneLue>, String>>();
        let mut m = attendre(depuis, Motif::Mosaique);
        drop(vers);
        assert!(m.recevoir());
        assert!(matches!(&m.etat, Etat::Echec(r) if r == tr().masquage_assiste.fil_arrete));
    }

    /// Sous Linux, le bouton ne lance rien : le panneau dit qu'il n'y a pas de moteur.
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    #[test]
    fn sous_linux_le_panneau_dit_qu_il_n_y_a_pas_de_moteur() {
        let (origine, chargee) = capture();
        let m = Masquage::lancer(&origine, chargee, None, Motif::Mosaique, || {});
        assert!(!m.en_lecture());
        assert!(matches!(&m.etat, Etat::Echec(r) if r == tr().masquage_assiste.pas_de_moteur));
    }

    /// Le motif vient des réglages, sauf la pixelisation, qui ne détruit pas.
    #[test]
    fn le_motif_n_est_jamais_une_pixelisation() {
        let (_vers, depuis) = mpsc::channel();
        assert_eq!(
            attendre(depuis, Motif::Pixelisation).motif(),
            Motif::Mosaique
        );
        let (_vers, depuis) = mpsc::channel();
        assert_eq!(attendre(depuis, Motif::Aplat).motif(), Motif::Aplat);
    }

    #[test]
    fn un_clic_sur_la_capture_trouve_la_plus_petite_zone_qui_le_contient() {
        let m = lu(
            vec![
                ligne("a@exemple.test", 0.0, 10.0),
                ligne("hôte 10.0.0.1", 0.0, 100.0),
            ],
            &[],
        );
        let z = m.propositions()[1].proposition.zone;
        let dedans = Point::new(z.x as f32 + 2.0, z.y as f32 + 2.0);
        assert_eq!(m.sous(dedans), Some(1));
        assert_eq!(m.sous(Point::new(900.0, 300.0)), None);
    }

    #[test]
    fn les_propositions_ne_valent_que_pour_leur_image() {
        let (_vers, depuis) = mpsc::channel();
        let m = attendre(depuis, Motif::Mosaique);
        assert!(m.vaut_pour(&origine()));
        let accolee = Origine {
            largeur: 2000,
            ..origine()
        };
        assert!(!m.vaut_pour(&accolee));
    }

    #[test]
    fn un_texte_long_s_abrege_sur_une_ligne() {
        assert_eq!(abrege("0470 12\n34 56"), "0470 12 34 56");
        let long = "x".repeat(50);
        let abrege = abrege(&long);
        assert_eq!(abrege.chars().count(), CARACTERES_MAX);
        assert!(abrege.ends_with('…'));
    }
}
