//! L'aperçu et les contrôles ne lisent que les pixels de la sortie demandée.
//! L'image livrée est celle qui a servi au contrôle. Changer de destination,
//! de document ou de configuration invalide à la fois l'accord et la texture.

use super::sur_l_ecran::Issue;
use super::*;
use ccraft_coeur::{OrigineChargee, OuvertureApercu, ReglesPartage};
use std::sync::mpsc::{self, Receiver, TryRecvError};

#[cfg(test)]
mod garde;

pub(super) const APERCU: &str = "apercu-partage";

fn raccourci() -> KeyboardShortcut {
    KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::P)
}

pub(super) fn article(ctx: &egui::Context) -> chrome::Article {
    chrome::Article::new(Icone::Chercher, tr().partage.titre)
        .raccourci(Some(ctx.format_shortcut(&raccourci())))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum But {
    Apercu,
    Copier,
    CopierEtFermer,
    Poursuivre,
    Exporter,
    Finir(Issue),
}

impl But {
    fn sortie(self) -> SortieDeLImage {
        match self {
            Self::Exporter | Self::Finir(Issue::Ranger | Issue::Epingler) => {
                SortieDeLImage::Enregistrement
            }
            _ => SortieDeLImage::Copie,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Vue {
    #[default]
    Ajustee,
    Pixels,
    Ticket,
    Messagerie,
    Document,
    Libre,
}

impl Vue {
    // Une simulation est donnée en points de l'interface destinataire. À
    // 100 %, en revanche, un pixel du fichier occupe un pixel de l'écran.
    fn taille(self, taille: Vec2, place: Vec2, densite: f32, libre: u32) -> Vec2 {
        let largeur = match self {
            Self::Ajustee => place.x.min(place.y * taille.x / taille.y).min(taille.x),
            Self::Pixels => taille.x / densite,
            Self::Ticket => 640.0,
            Self::Messagerie => 320.0,
            Self::Document => 960.0,
            Self::Libre => libre as f32,
        };
        taille * (largeur.max(1.0) / taille.x)
    }
}

#[derive(Default)]
pub(crate) struct Alertes {
    // Seulement la géométrie des propositions. Le texte lu n'est ni gardé
    // avec le résultat ni recopié dans les messages.
    pub(crate) secrets: Vec<RectPx>,
    pub(crate) pixelisation: bool,
    pub(crate) filigrane: bool,
    pub(crate) coupure: bool,
    pub(crate) lecture_impossible: bool,
}

impl Alertes {
    fn signaux(&self) -> [bool; 5] {
        [
            !self.secrets.is_empty(),
            self.pixelisation,
            self.filigrane,
            self.coupure,
            self.lecture_impossible,
        ]
    }

    fn examiner(&mut self, image: &ImageRvba, langue: Option<&str>, doc: Option<&Document>) {
        #[cfg(not(test))]
        let lecture = crate::lecture::lire_les_mots(image, langue);
        // Les essais de l'interface doivent aussi fonctionner sans moteur ou sans langue.
        #[cfg(test)]
        let lecture = {
            let _ = langue;
            Err(String::new())
        };
        self.integrer_lecture(image, doc, lecture);
    }

    fn integrer_lecture(
        &mut self,
        image: &ImageRvba,
        doc: Option<&Document>,
        lecture: Result<Vec<ccraft_coeur::LigneLue>, String>,
    ) {
        self.secrets.clear();
        self.lecture_impossible = false;
        match lecture {
            Ok(lignes) => {
                self.secrets = ccraft_coeur::proposer(&lignes, image)
                    .into_iter()
                    .filter(|p| {
                        let taille = Vec2::new(image.largeur() as f32, image.hauteur() as f32);
                        !doc.is_some_and(|doc| deja_couverte(p.encre, taille, doc))
                    })
                    .map(|p| p.zone)
                    .collect()
            }
            Err(_) => self.lecture_impossible = true,
        }
    }

    pub(crate) fn bloque(&self, regles: ReglesPartage) -> bool {
        self.signaux()
            .into_iter()
            .zip(interdictions(regles))
            .any(|(vu, interdit)| vu && interdit)
    }

    fn montrer(&self, regles: ReglesPartage) -> bool {
        match regles.ouverture {
            OuvertureApercu::SurDemande => self.bloque(regles),
            OuvertureApercu::SurAlerte => self.signaux().contains(&true),
            OuvertureApercu::Toujours => true,
        }
    }
}

fn interdictions(r: ReglesPartage) -> [bool; 5] {
    [r.secret, r.pixelisation, r.filigrane, r.coupure, r.lecture]
}

pub(super) fn regles(ui: &mut egui::Ui, r: &mut ReglesPartage, confidentiel: bool) {
    let t = &tr().partage;
    ui.collapsing(t.controle, |ui| {
        if confidentiel {
            r.ouverture = OuvertureApercu::Toujours;
            ui.label(t.memoire);
            ui.label(t.limites);
        } else {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut r.ouverture, OuvertureApercu::SurDemande, t.sur_demande);
                ui.selectable_value(&mut r.ouverture, OuvertureApercu::SurAlerte, t.alerte);
                ui.selectable_value(&mut r.ouverture, OuvertureApercu::Toujours, t.toujours);
            });
        }
        ui.label(t.regles);
        for (regle, nom) in [
            &mut r.secret,
            &mut r.pixelisation,
            &mut r.filigrane,
            &mut r.coupure,
            &mut r.lecture,
        ]
        .into_iter()
        .zip(t.risques)
        {
            ui.checkbox(regle, nom);
        }
    });
}

/// Une carte ou un glisser n'a pas de surface de confirmation. Ne jamais
/// livrer le fichier avant une vérification qui réclame l'intervention de
/// l'utilisateur. En cas d'alerte, l'éditeur donne le détail et la correction.
pub(crate) fn verifier_sortie(
    configuration: &Partage,
    doc: Option<&Document>,
    image: &ImageRvba,
) -> Result<(), String> {
    if doc.is_some_and(a_revoir) {
        return Err(tr().illustration.revoir.into());
    }
    let generation = configuration.generation();
    let profils = configuration.profils();
    if !profils.controle_requis() {
        return Ok(());
    }
    let r = profils.liste[profils.actif].partage;
    let refus = || tr().partage.verification_requise.to_owned();
    if profils.confidentiel() || r.ouverture == OuvertureApercu::Toujours {
        return Err(refus());
    }
    let copie = configuration.tampon(SortieDeLImage::Copie);
    let png = configuration.tampon(SortieDeLImage::Enregistrement);
    let mut a = Alertes {
        filigrane: copie.porte_un_filigrane() != png.porte_un_filigrane()
            || copie.alerte()
            || png.alerte(),
        ..Default::default()
    };
    if let Some(doc) = doc {
        reperes(doc, &mut a);
    }
    if r.controler_le_texte() {
        a.examiner(image, configuration.langue_du_texte().as_deref(), doc);
    }
    if a.montrer(r) || generation != configuration.generation() {
        Err(refus())
    } else {
        Ok(())
    }
}

/// Ce que ce document retient, et qu'une image neuve tirée de lui ne dirait plus : une
/// illustration à revoir, sous tous les profils, et un masque pixelisé là où le profil l'arrête.
pub(crate) fn verifier_une_reprise(configuration: &Partage, doc: &Document) -> Result<(), String> {
    if a_revoir(doc) {
        return Err(tr().illustration.revoir.into());
    }
    let profils = configuration.profils();
    let mut alertes = Alertes::default();
    reperes(doc, &mut alertes);
    if alertes.pixelisation
        && profils.controle_requis()
        && alertes.montrer(profils.liste[profils.actif].partage)
    {
        return Err(tr().partage.verification_requise.into());
    }
    Ok(())
}

/// Une illustration que personne n'a relue peut encore montrer ce qu'elle devait remplacer.
fn a_revoir(doc: &Document) -> bool {
    doc.illustration.as_ref().is_some_and(|i| !i.validee(doc))
}

fn rect(zone: RectPx) -> Rect {
    Rect::from_min_size(
        Pos2::new(zone.x as f32, zone.y as f32),
        Vec2::new(zone.largeur as f32, zone.hauteur as f32),
    )
}

fn cadre(e: Emprise) -> Rect {
    Rect::from_min_size(Pos2::ZERO, Vec2::new(e.largeur as f32, e.hauteur as f32))
}

fn projeter(r: Rect, de: Rect, vers: Rect) -> Rect {
    egui::emath::RectTransform::from_to(de, vers).transform_rect(r)
}

/// Les repères des masques restent des coordonnées normalisées de l'image
/// aplatie, quelle que soit sa réduction ou la largeur simulée.
fn reperes(doc: &Document, alertes: &mut Alertes) -> Vec<Rect> {
    let garde = rect(doc.zone_gardee());
    let e = doc.emprise();
    let decalage = Pos2::new(e.x as f32, e.y as f32) - garde.min;
    let mut masques = Vec::new();
    for a in doc.pile_visible() {
        if let Annotation::Masque { zone, motif } = a {
            let visible = rect(zone.englobant()).intersect(garde);
            if visible.is_positive() {
                alertes.pixelisation |= !motif.detruit();
                masques.push(projeter(
                    visible.translate(decalage),
                    cadre(e),
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                ));
            }
        } else if let Some(b) = a.boite() {
            let boite = Rect::from_min_size(Pos2::new(b.x, b.y), Vec2::new(b.largeur, b.hauteur));
            alertes.coupure |= !garde.contains_rect(boite) && boite.intersects(garde);
        }
    }
    masques
}

/// Convertit la zone signalée dans le PNG vers la partie modifiable du
/// document. Un motif situé dans le cadre doit être corrigé dans les réglages.
fn vers_original(zone: RectPx, dimensions: Vec2, doc: &Document) -> Option<RectPx> {
    let e = doc.emprise();
    let garde = rect(doc.zone_gardee());
    let origine = projeter(
        rect(zone),
        Rect::from_min_size(Pos2::ZERO, dimensions),
        cadre(e),
    )
    .translate(garde.min - Pos2::new(e.x as f32, e.y as f32))
    .intersect(garde);
    if !origine.is_positive() {
        return None;
    }
    let (x, y) = (origine.min.x.floor() as u32, origine.min.y.floor() as u32);
    Some(RectPx {
        x,
        y,
        largeur: origine.max.x.ceil() as u32 - x,
        hauteur: origine.max.y.ceil() as u32 - y,
    })
}

fn deja_couverte(encre: RectPx, dimensions: Vec2, doc: &Document) -> bool {
    let Some(zone) = vers_original(encre, dimensions, doc) else {
        return false;
    };
    // Une annotation écrite par-dessus un masque peut porter un nouveau secret.
    let dessus = doc.pile_visible().any(|a| {
        !matches!(a, Annotation::Masque { .. })
            && a.boite().is_some_and(|b| {
                Rect::from_min_size(Pos2::new(b.x, b.y), Vec2::new(b.largeur, b.hauteur))
                    .intersects(rect(zone))
            })
    });
    !dessus
        && ccraft_coeur::deja_masquee(
            zone,
            &doc.annotations,
            doc.origine.largeur,
            doc.origine.hauteur,
        )
}

struct Rendu {
    image: ImageRvba,
    poids: usize,
    masques: Vec<Rect>,
    alertes: Alertes,
}

fn rendre(
    origine: &OrigineChargee,
    doc: &Document,
    detacher: bool,
    tampon: &Tampon,
    filigrane: bool,
) -> Result<Rendu, ccraft_coeur::Erreur> {
    let image = if detacher {
        let d = origine.detacher(doc)?;
        tampon.aplatir(&d.origine, &d.document)?
    } else {
        tampon.aplatir(origine, doc)?
    };
    let poids = ccraft_coeur::encoder_png(&image)?.len();
    let mut alertes = Alertes {
        filigrane,
        ..Default::default()
    };
    let masques = reperes(doc, &mut alertes);
    Ok(Rendu {
        image,
        poids,
        masques,
        alertes,
    })
}

struct Demande {
    origine: Arc<OrigineChargee>,
    doc: Document,
    generation: u64,
    sortie: SortieDeLImage,
    tampon: Tampon,
    regles: ReglesPartage,
}

enum Etat {
    Attente(Receiver<Result<Rendu, String>>),
    Pret(Rendu),
    Echec(String),
}

struct Affichage {
    vue: Vue,
    largeur: u32,
    contours: bool,
}

pub(super) struct Verification {
    _vie: Arc<()>,
    demande: Demande,
    etat: Etat,
    affichage: Affichage,
    tuiles: Vec<(Rect, egui::TextureHandle)>,
    but: But,
    explicite: bool,
    rafraichi: bool,
}

impl Verification {
    fn presenter(&mut self, ui: &mut egui::Ui, ecran: bool, prive: Option<&str>) -> Option<Action> {
        let t = &tr().partage;
        let j = apparence::jetons();
        let mut action = None;
        let sortie = self.demande.sortie;
        let pret = match &self.etat {
            Etat::Pret(r) => Some(r),
            _ => None,
        };
        let alertes = pret.map(|r| &r.alertes);
        let b = alertes.is_some_and(|a| a.bloque(self.demande.regles));
        let averti = alertes.is_some_and(|a| a.signaux().contains(&true));
        let choix = match self.but {
            But::Finir(Issue::Epingler) => tr().sur_l_ecran.epingler,
            But::Finir(Issue::Ranger) => tr().sur_l_ecran.enregistrer,
            But::Poursuivre | But::CopierEtFermer => tr().commun.copier_et_fermer,
            _ if sortie == SortieDeLImage::Enregistrement => tr().editeur.exporter_en_png,
            _ if ecran => t.ranger_copier,
            _ => tr().commun.copier,
        };
        egui::Panel::top("partager")
            .frame(
                Frame::new()
                    .fill(j.chrome)
                    .inner_margin(Margin::symmetric(16, 10)),
            )
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if composants::bouton_secondaire(ui, t.retour).clicked() {
                        action = Some(Action::Retour);
                    }
                    ui.separator();
                    ui.heading(t.titre);
                    ui.add_space(10.0);
                    for (destination, nom) in [
                        (SortieDeLImage::Copie, t.copie),
                        (SortieDeLImage::Enregistrement, t.png),
                    ] {
                        if ui
                            .selectable_label(
                                sortie == destination,
                                RichText::new(nom).color(j.texte),
                            )
                            .clicked()
                            && destination != sortie
                        {
                            action = Some(Action::Changer(destination));
                        }
                    }
                    ui.add_space(10.0);
                    if averti && !b {
                        ui.label(choix);
                    }
                    if b {
                        ui.colored_label(j.erreur, t.bloque);
                    } else if composants::bouton_principal(
                        ui,
                        None,
                        if averti { t.continuer } else { choix },
                        pret.is_some(),
                        None,
                        Some(choix),
                    )
                    .clicked()
                    {
                        action = Some(Action::Valider);
                    }
                });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    let a = &mut self.affichage;
                    for (vue, nom) in [
                        (Vue::Ajustee, t.ajuster),
                        (Vue::Pixels, "100 %"),
                        (Vue::Messagerie, t.message),
                        (Vue::Ticket, t.ticket),
                        (Vue::Document, t.document),
                        (Vue::Libre, t.perso),
                    ] {
                        ui.selectable_value(&mut a.vue, vue, RichText::new(nom).color(j.texte));
                    }
                    if a.vue == Vue::Libre {
                        ui.add(egui::DragValue::new(&mut a.largeur).range(1..=16384));
                    }
                    ui.separator();
                    ui.checkbox(&mut a.contours, t.reperes);
                });
                if let Some(note) = prive {
                    ui.strong(note);
                    ui.label(t.limites);
                }
                if self.rafraichi {
                    ui.label(t.revoir);
                }
                if let Some(a) = alertes {
                    for (i, (vu, bloque)) in a
                        .signaux()
                        .into_iter()
                        .zip(interdictions(self.demande.regles))
                        .enumerate()
                    {
                        if !vu {
                            continue;
                        }
                        ui.horizontal_wrapped(|ui| {
                            ui.colored_label(
                                if bloque { j.erreur } else { j.texte },
                                t.conseils[i],
                            );
                            if i == 0 && ui.button(t.corriger).clicked() {
                                action = Some(Action::Corriger);
                            }
                        });
                    }
                }
            });

        if let Some(r) = pret {
            let dimensions = Vec2::new(r.image.largeur() as f32, r.image.hauteur() as f32);
            egui::Panel::bottom("informations-partage")
                .frame(
                    Frame::new()
                        .fill(j.chrome)
                        .inner_margin(Margin::symmetric(16, 10)),
                )
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.strong((t.infos)(
                            r.image.largeur(),
                            r.image.hauteur(),
                            r.poids,
                            r.masques.len(),
                        ));
                        ui.separator();
                        ui.label(self.demande.tampon.note().unwrap_or_else(|| t.aucun.into()));
                        if !averti {
                            ui.separator();
                            ui.label(t.ok);
                        }
                    });
                    ui.label(RichText::new(t.limite).color(j.texte_second));
                });
            egui::CentralPanel::default()
                .frame(Frame::new().fill(j.toile).inner_margin(16))
                .show(ui, |ui| {
                    let place = (ui.available_size() - Vec2::new(14., 42.)).max(Vec2::splat(1.0));
                    let densite = ui.ctx().pixels_per_point();
                    let taille = self.affichage.vue.taille(
                        dimensions,
                        place,
                        densite,
                        self.affichage.largeur,
                    );
                    let pourcent = taille.x * densite / dimensions.x * 100.;
                    ui.label((t.largeur)(taille.x.round() as u32, pourcent));
                    ui.add_space(8.);
                    if self.tuiles.is_empty() {
                        self.tuiles = charger(ui.ctx(), &r.image);
                    }
                    egui::ScrollArea::both()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            let (espace, _) =
                                ui.allocate_exact_size(place.max(taille), Sense::hover());
                            let zone = composants::au_milieu(espace, taille, densite);
                            let surface = Rect::from_min_size(Pos2::ZERO, dimensions);
                            let un = Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.));
                            let peintre = ui.painter();
                            for (portion, texture) in &self.tuiles {
                                let destination = projeter(*portion, surface, zone);
                                if ui.is_rect_visible(destination) {
                                    peintre.image(texture.id(), destination, un, Color32::WHITE);
                                }
                            }
                            let montrer = |r: Rect, couleur| {
                                peintre.rect_stroke(
                                    r.expand(2.),
                                    2,
                                    Stroke::new(4., Color32::BLACK),
                                    StrokeKind::Outside,
                                );
                                peintre.rect_stroke(
                                    r.expand(3.),
                                    2,
                                    Stroke::new(2., couleur),
                                    StrokeKind::Outside,
                                );
                            };
                            if self.affichage.contours {
                                for m in &r.masques {
                                    montrer(projeter(*m, un, zone), Color32::YELLOW);
                                }
                            }
                            for z in &r.alertes.secrets {
                                montrer(projeter(rect(*z), surface, zone), j.erreur);
                            }
                        });
                });
        } else {
            egui::CentralPanel::default()
                .frame(Frame::new().fill(j.toile).inner_margin(16))
                .show(ui, |ui| {
                    ui.centered_and_justified(|ui| {
                        if let Etat::Echec(e) = &self.etat {
                            ui.colored_label(j.erreur, e);
                        } else {
                            ui.label(t.attente);
                        }
                    });
                });
        }
        action
    }
}

enum Action {
    Retour,
    Changer(SortieDeLImage),
    Corriger,
    Valider,
}

/// Les panoramas peuvent dépasser la taille d'une texture du pilote.
pub(crate) fn charger(ctx: &egui::Context, image: &ImageRvba) -> Vec<(Rect, egui::TextureHandle)> {
    let max = ctx.input(|i| i.max_texture_side).clamp(1, 4096);
    let largeur = image.largeur() as usize;
    let hauteur = image.hauteur() as usize;
    let mut tuiles = Vec::new();
    for y in (0..hauteur).step_by(max) {
        for x in (0..largeur).step_by(max) {
            let l = max.min(largeur - x);
            let h = max.min(hauteur - y);
            let mut pixels = Vec::with_capacity(l * h * 4);
            for ligne in y..y + h {
                let debut = (ligne * largeur + x) * 4;
                pixels.extend_from_slice(&image.octets()[debut..debut + l * 4]);
            }
            let image = egui::ColorImage::from_rgba_unmultiplied([l, h], &pixels);
            let portion =
                Rect::from_min_size(Pos2::new(x as f32, y as f32), Vec2::new(l as f32, h as f32));
            tuiles.push((
                portion,
                ctx.load_texture(APERCU, image, TextureOptions::LINEAR),
            ));
        }
    }
    tuiles
}

impl Appli {
    pub(crate) fn imposer_la_confidentialite(&mut self) {
        if let Some(c) = &mut self.capture {
            c.confidentielle = true;
        }
        self.proteger_la_capture();
    }

    pub(crate) fn confidentielle(&self) -> bool {
        self.capture.as_ref().is_some_and(|c| c.confidentielle)
    }

    pub(super) fn deja_enregistree(&self) -> bool {
        self.capture
            .as_ref()
            .is_some_and(|c| c.depuis.is_some() || c.ouvert.chemin.is_some())
    }

    pub(super) fn proteger_la_capture(&mut self) {
        if self.profils.confidentiel()
            && let Some(c) = &mut self.capture
        {
            c.confidentielle = true;
        }
        if self.confidentielle() {
            self.dire(if self.deja_enregistree() {
                tr().partage.existant
            } else {
                tr().partage.memoire
            });
        }
    }

    fn regles_partage(&self) -> ReglesPartage {
        let mut r = self.profils.liste[self.profils.actif].partage;
        if self.confidentielle() {
            let prive = self.profils.liste[ccraft_coeur::CONFIDENTIEL].partage;
            r.ouverture = OuvertureApercu::Toujours;
            r.secret |= prive.secret;
            r.lecture |= prive.lecture;
            r.coupure |= prive.coupure;
            r.pixelisation |= prive.pixelisation;
            r.filigrane |= prive.filigrane;
        }
        r
    }

    /// Un tampon est un PNG du disque, qui survit à la capture dont il est tiré. Le profil
    /// Confidentiel ne laisse écrire que le fichier choisi à l'export (ADR 0069) : le
    /// détourage se refuse, et le dit. Une illustration à revoir ne sort sous aucun profil, et
    /// le tampon n'en garderait rien.
    pub(super) fn refuser_un_tampon(&mut self) -> bool {
        let refus = if self.confidentielle() {
            tr().partage.tampon_confidentiel
        } else if self.illustration_a_revoir() {
            tr().illustration.revoir
        } else {
            return false;
        };
        self.signaler(refus);
        true
    }

    /// Le dialogue du détourage montre le tampon et attend un accord : il vaut aperçu. Il ne
    /// lève pas pour autant ce que le profil bloque. Seul compte ce que `zone` contient.
    pub(super) fn tampon_bloque(&self, morceau: &ImageRvba, zone: RectPx) -> bool {
        let regles = self.regles_partage();
        let Some(c) = &self.capture else {
            return true;
        };
        let mut doc = c.edition.document().clone();
        doc.rognage = Some(zone);
        doc.cadre = None;
        let mut alertes = Alertes::default();
        reperes(&doc, &mut alertes);
        // Découper une partie de l'image, c'est la couper : ce n'est pas une alerte ici.
        alertes.coupure = false;
        if regles.secret || regles.lecture {
            let langue = self.configuration.langue_du_texte();
            alertes.examiner(morceau, langue.as_deref(), Some(&doc));
        }
        alertes.bloque(regles)
    }

    pub(super) fn apercu_au_clavier(&mut self, ctx: &egui::Context) -> bool {
        if ctx.input_mut(|i| i.consume_shortcut(&raccourci())) {
            self.ouvrir_apercu(But::Apercu);
            return true;
        }
        false
    }

    fn illustration_a_revoir(&self) -> bool {
        self.capture
            .as_ref()
            .is_some_and(|c| a_revoir(c.edition.document()))
    }
    pub(super) fn controler_la_sortie(&mut self, but: But) -> bool {
        if self.illustration_a_revoir() {
            self.signaler(tr().illustration.revoir);
            return true;
        }
        if self.apercu_partage.is_some() {
            return true;
        }
        if self.regles_partage().sur_demande() {
            return false;
        }
        self.ouvrir_apercu(but);
        true
    }

    pub(super) fn ouvrir_apercu(&mut self, but: But) {
        if self.illustration_a_revoir() {
            self.signaler(tr().illustration.revoir);
            return;
        }
        if self.dialogue_ouvert() || self.apercu_partage.is_some() {
            return;
        }
        let Some(c) = &mut self.capture else { return };
        if c.edition.geste_en_cours() {
            return;
        }
        if let Err(raison) = c.edition.valider_texte() {
            self.signaler((tr().editeur.texte_en_cours_ne_s_ecrit_pas)(&raison));
            return;
        }
        let affichage = Affichage {
            vue: Vue::Ajustee,
            largeur: 640,
            contours: false,
        };
        self.verifier_partage(but, but.sortie(), affichage, but == But::Apercu, false);
    }

    fn verifier_partage(
        &mut self,
        but: But,
        sortie: SortieDeLImage,
        affichage: Affichage,
        explicite: bool,
        rafraichi: bool,
    ) {
        let Some(c) = &self.capture else { return };
        let generation = self.configuration.generation();
        let tampon = self.configuration.tampon(sortie);
        let filigrane = self
            .configuration
            .tampon(SortieDeLImage::Copie)
            .porte_un_filigrane()
            != self
                .configuration
                .tampon(SortieDeLImage::Enregistrement)
                .porte_un_filigrane()
            || tampon.alerte();
        let regles = self.regles_partage();
        let demande = Demande {
            origine: c.ouvert.origine.clone(),
            doc: c.edition.document().clone(),
            generation,
            sortie,
            tampon: tampon.clone(),
            regles,
        };
        let origine = demande.origine.clone();
        let doc = match &self.session {
            Some(s) => s.arrete(demande.doc.clone(), demande.doc.zone_gardee()),
            None => demande.doc.clone(),
        };
        let detacher = self.session.is_some();
        let langue = self.configuration.langue_du_texte();
        let ctx = self.contexte.clone();
        let fenetre = self.fenetre;
        let (envoi, reception) = mpsc::channel();
        let verrou = self.controle_en_cours.clone();
        let vie = Arc::new(());
        let actif = Arc::downgrade(&vie);
        let resultat = std::thread::Builder::new()
            .name("apercu-partage".into())
            .spawn(move || {
                // Les clics rapides ne lancent jamais deux moteurs OCR en parallèle.
                let _garde = verrou.lock().unwrap_or_else(|e| e.into_inner());
                if actif.upgrade().is_none() {
                    return;
                }
                let mut resultat = rendre(&origine, &doc, detacher, &tampon, filigrane)
                    .map_err(|e| (tr().editeur.rendu_echoue)(&e.to_string()));
                if let Ok(r) = &mut resultat
                    && (explicite || regles.controler_le_texte())
                    && actif.upgrade().is_some()
                {
                    r.alertes.examiner(&r.image, langue.as_deref(), Some(&doc));
                }
                if envoi.send(resultat).is_ok() {
                    ctx.request_repaint_of(fenetre);
                }
            });
        self.apercu_partage = Some(Verification {
            demande,
            etat: if resultat.is_ok() {
                Etat::Attente(reception)
            } else {
                Etat::Echec(tr().partage.interrompu.into())
            },
            affichage,
            tuiles: Vec::new(),
            but,
            explicite,
            rafraichi,
            _vie: vie,
        });
        self.contexte.request_repaint_of(self.fenetre);
    }

    fn perime(&self, demande: &Demande) -> bool {
        self.configuration.generation() != demande.generation
            || self.regles_partage() != demande.regles
            || self.capture.as_ref().is_none_or(|c| {
                !Arc::ptr_eq(&c.ouvert.origine, &demande.origine)
                    || c.edition.document() != &demande.doc
            })
    }

    pub(super) fn montrer_apercu(&mut self, ui: &mut egui::Ui) -> bool {
        let Some(mut v) = self.apercu_partage.take() else {
            return false;
        };
        let ctx = ui.ctx().clone();
        if self.fermer || (self.en_attente.is_some() && v.but != But::Poursuivre) {
            return false;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            if v.but == But::Poursuivre {
                self.en_attente = None;
            }
            ctx.request_repaint();
            return true;
        }
        if self.perime(&v.demande) {
            self.verifier_partage(v.but, v.demande.sortie, v.affichage, true, true);
            return true;
        }
        if let Etat::Attente(rx) = &v.etat {
            match rx.try_recv() {
                Ok(Ok(r)) => v.etat = Etat::Pret(r),
                Ok(Err(e)) => v.etat = Etat::Echec(e),
                Err(TryRecvError::Disconnected) => {
                    v.etat = Etat::Echec(tr().partage.interrompu.into())
                }
                Err(TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(150));
                }
            }
        }
        let automatique = !v.explicite
            && matches!(&v.etat, Etat::Pret(r) if !r.alertes.montrer(v.demande.regles));
        let action = if automatique {
            Some(Action::Valider)
        } else {
            let prive = self.confidentielle().then(|| {
                if self.deja_enregistree() {
                    tr().partage.existant
                } else {
                    tr().partage.memoire
                }
            });
            v.presenter(ui, self.session.is_some() && prive.is_none(), prive)
        };
        let Some(action) = action else {
            self.apercu_partage = Some(v);
            return true;
        };
        ctx.request_repaint();
        match action {
            Action::Retour => {
                if v.but == But::Poursuivre {
                    self.en_attente = None;
                }
            }
            Action::Changer(sortie) => {
                if v.but == But::Poursuivre {
                    self.en_attente = None;
                }
                self.verifier_partage(But::Apercu, sortie, v.affichage, true, false);
            }
            Action::Corriger => {
                if let Etat::Pret(r) = &v.etat
                    && let Some(c) = &mut self.capture
                {
                    let dimensions = Vec2::new(r.image.largeur() as f32, r.image.hauteur() as f32);
                    let zones: Vec<_> = r
                        .alertes
                        .secrets
                        .iter()
                        .filter_map(|&z| vers_original(z, dimensions, &v.demande.doc))
                        .collect();
                    if c.edition.masquer_les_zones(&zones, &self.reglages) > 0 {
                        self.verifier_partage(v.but, v.demande.sortie, v.affichage, true, false);
                    } else {
                        self.apercu_partage = Some(v);
                    }
                }
            }
            Action::Valider => {
                if self.perime(&v.demande) {
                    self.verifier_partage(v.but, v.demande.sortie, v.affichage, true, true);
                } else if let Etat::Pret(r) = v.etat
                    && !r.alertes.bloque(v.demande.regles)
                {
                    match v.but {
                        But::Finir(issue) if issue != Issue::Copier => {
                            self.finir_apres_controle(issue)
                        }
                        _ if v.demande.sortie == SortieDeLImage::Enregistrement => {
                            self.exporter_le_rendu(r.image, v.demande.tampon)
                        }
                        _ if self.session.is_some() => {
                            if self.copier_le_rendu(&ctx, &r.image, &v.demande.tampon) {
                                self.finir_apres_controle(if self.confidentielle() {
                                    Issue::Abandonner
                                } else {
                                    Issue::DejaCopiee
                                });
                            }
                        }
                        _ => {
                            let copie = self.copier_le_rendu(&ctx, &r.image, &v.demande.tampon);
                            if v.but == But::Poursuivre {
                                let suite = self.en_attente.take();
                                if copie {
                                    self.poursuivre(suite);
                                }
                            } else if copie && v.but == But::CopierEtFermer {
                                self.fermer = true;
                            }
                        }
                    }
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::{Densite, GenreMasque, ZoneMasque, decoder_png, encoder_png};

    fn document() -> (Document, OrigineChargee) {
        let image = ImageRvba::new(240, 160, [160, 130, 80, 255].repeat(240 * 160))
            .unwrap()
            .avec_densite(Densite::depuis_ppp(192.0));
        let (origine, chargee) = OrigineChargee::en_memoire("test.png", Arc::new(image));
        let mut d = Document::de_l_origine(origine);
        d.rognage = Some(RectPx {
            x: 40,
            y: 20,
            largeur: 160,
            hauteur: 100,
        });
        for x in [0, 32, 110] {
            d.annotations.push(Annotation::Masque {
                zone: ZoneMasque::Rectangle(RectPx {
                    x,
                    y: 36,
                    largeur: 24,
                    hauteur: 30,
                }),
                motif: GenreMasque::Pixelisation { grain: 6 },
            });
        }
        (d, chargee)
    }

    #[test]
    fn un_courriel_sous_un_aplat_ne_ressort_pas_dans_le_controle() {
        let (mut d, origine) = document();
        d.annotations.clear();
        let image = origine.aplatir(&d).unwrap();
        let ligne = ccraft_coeur::LigneLue {
            texte: "essai@example.test".into(),
            cadre: [10., 16., 100., 14.],
            mots: vec![],
        };
        let mut a = Alertes::default();
        a.integrer_lecture(&image, Some(&d), Ok(vec![ligne.clone()]));
        assert_eq!(a.secrets.len(), 1);
        let zone = vers_original(a.secrets[0], Vec2::new(160., 100.), &d).unwrap();
        d.annotations.push(Annotation::Masque {
            zone: ZoneMasque::Rectangle(zone),
            motif: GenreMasque::Aplat {
                couleur: ccraft_coeur::Couleur::opaque(0, 0, 0),
            },
        });
        let image = origine.aplatir(&d).unwrap();
        a.integrer_lecture(&image, Some(&d), Ok(vec![ligne]));
        assert!(a.secrets.is_empty() && !a.lecture_impossible);
        a.integrer_lecture(&image, Some(&d), Err(String::new()));
        assert!(a.lecture_impossible);
    }

    #[test]
    fn pixels_et_poids_identiques_a_ceux_de_la_sortie() {
        let (d, origine) = document();
        let config = Partage::depuis(Err("sans fichier".into()));
        for copie in [false, true] {
            let mut c = Configuration::default();
            c.filigrane.a_la_copie = copie;
            c.filigrane.a_l_enregistrement = true;
            c.filigrane.dessin.texte = "Essai".into();
            config.appliquer(c).unwrap();
            for densite in [None, Some(96.)] {
                for sortie in [SortieDeLImage::Copie, SortieDeLImage::Enregistrement] {
                    let tampon = config.tampon(sortie).a_1x(densite);
                    for detacher in [false, true] {
                        let r = rendre(&origine, &d, detacher, &tampon, !copie).unwrap();
                        let attendu = if detacher {
                            let zone = origine.detacher(&d).unwrap();
                            tampon.aplatir(&zone.origine, &zone.document).unwrap()
                        } else {
                            tampon.aplatir(&origine, &d).unwrap()
                        };
                        let png = encoder_png(&attendu).unwrap();
                        assert_eq!(r.poids, png.len());
                        assert_eq!(r.image, decoder_png(&png).unwrap().image);
                        assert_eq!(r.image.largeur(), if densite.is_some() { 80 } else { 160 });
                        assert_eq!(r.masques.len(), 2);
                        assert_eq!(r.masques[0].min.x, 0.0);
                        assert!(r.alertes.pixelisation);
                    }
                }
            }
        }
    }

    #[test]
    fn la_zone_proposee_suit_le_cadre_le_rognage_et_la_reduction() {
        let (mut d, _) = document();
        let reference = fichiers::ouvrir(
            &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../essai/capture.json"),
        )
        .unwrap();
        d.cadre = reference.document.cadre;
        let e = d.emprise();
        assert!(e.x > 0 && e.y > 0);
        let zone = RectPx {
            x: e.x + 10,
            y: e.y + 8,
            largeur: 32,
            hauteur: 16,
        };
        let taille = cadre(e).size();
        let ramenee = vers_original(zone, taille, &d).unwrap();
        assert_eq!(
            ramenee,
            RectPx {
                x: 50,
                y: 28,
                largeur: 32,
                hauteur: 16
            }
        );
        assert!(
            vers_original(
                RectPx {
                    x: 0,
                    y: 0,
                    largeur: 1,
                    hauteur: 1
                },
                taille,
                &d
            )
            .is_none()
        );
        let demi = RectPx {
            x: zone.x / 2,
            y: zone.y / 2,
            largeur: 16,
            hauteur: 8,
        };
        let petite = vers_original(demi, taille / 2., &d).unwrap();
        assert!(petite.x.abs_diff(50) <= 1 && petite.y.abs_diff(28) <= 1);
    }

    #[test]
    fn la_simulation_ne_reduit_pas_en_silence_une_largeur_choisie() {
        let image = Vec2::new(1920., 1060.);
        for d in [1., 2.] {
            for (vue, l) in [
                (Vue::Ajustee, 240.),
                (Vue::Ticket, 640.),
                (Vue::Messagerie, 320.),
                (Vue::Document, 960.),
                (Vue::Libre, 455.),
                (Vue::Pixels, 1920. / d),
            ] {
                let t = vue.taille(image, Vec2::new(240., 500.), d, 455);
                assert!((t.x - l).abs() < 0.001 && (t.y - l * 1060. / 1920.).abs() < 0.001);
            }
        }
    }

    #[test]
    fn un_blocage_est_prioritaire_sur_l_ouverture_a_la_demande() {
        let mut a = Alertes::default();
        let mut r = ReglesPartage::default();
        assert!(!a.montrer(r));
        a.lecture_impossible = true;
        assert!(!a.montrer(r));
        r.lecture = true;
        assert!(a.bloque(r) && a.montrer(r));
        r.lecture = false;
        r.ouverture = OuvertureApercu::SurAlerte;
        assert!(!a.bloque(r) && a.montrer(r));
        a.lecture_impossible = false;
        assert!(!a.montrer(r));
        r.ouverture = OuvertureApercu::Toujours;
        assert!(a.montrer(r));
    }

    /// Une annotation que le bord de l'image coupe se signale, et bloque si le profil le dit.
    /// Entière, ou tout entière hors du cadrage, elle ne coûte aucune alerte.
    #[test]
    fn une_annotation_coupee_par_le_cadrage_bloque_la_sortie() {
        let (depart, origine) = document();
        let config = Partage::depuis(Err("sans fichier".into()));
        let mut c = Configuration::default();
        c.profils.liste[c.profils.actif].partage.coupure = true;
        config.appliquer(c).unwrap();
        // La zone gardée va de 40 à 200 en largeur, de 20 à 120 en hauteur.
        for (x, coupee) in [(60.0, false), (180.0, true), (20.0, true), (205.0, false)] {
            let mut d = depart.clone();
            d.annotations = vec![Annotation::Rectangle {
                zone: ccraft_coeur::Rect {
                    x,
                    y: 40.0,
                    largeur: 30.0,
                    hauteur: 30.0,
                },
                trace: None,
                fond: Some(ccraft_coeur::Couleur::opaque(0, 0, 0)),
                rotation: 0.0,
                ombre: false,
            }];
            let mut alertes = Alertes::default();
            reperes(&d, &mut alertes);
            assert_eq!(alertes.coupure, coupee, "x = {x}");
            let image = origine.aplatir(&d).unwrap();
            assert_eq!(
                verifier_sortie(&config, Some(&d), &image).is_err(),
                coupee,
                "x = {x}"
            );
        }
    }

    /// Un filigrane sur une seule des deux destinations se signale, dans un sens comme dans
    /// l'autre ; sur les deux ou sur aucune, il n'y a rien à dire.
    #[test]
    fn un_filigrane_sur_une_seule_destination_bloque_la_sortie() {
        let (d, origine) = document();
        let image = origine.aplatir(&d).unwrap();
        let config = Partage::depuis(Err("sans fichier".into()));
        for copie in [false, true] {
            for enregistrement in [false, true] {
                let mut c = Configuration::default();
                c.profils.liste[c.profils.actif].partage.filigrane = true;
                c.filigrane.dessin.texte = "Essai".into();
                c.filigrane.a_la_copie = copie;
                c.filigrane.a_l_enregistrement = enregistrement;
                config.appliquer(c).unwrap();
                assert_eq!(
                    verifier_sortie(&config, Some(&d), &image).is_err(),
                    copie != enregistrement,
                    "copie : {copie}, enregistrement : {enregistrement}"
                );
            }
        }
    }

    /// 96.5 : à 100 %, une image de dimensions impaires se posait sur un demi-pixel, et son texte
    /// était flou dans l'aperçu qui sert à en juger.
    #[test]
    fn a_100_pour_cent_l_apercu_est_net_quelle_que_soit_la_taille() {
        let (doc, origine) = document();
        let image = ImageRvba::new(661, 281, vec![90; 661 * 281 * 4]).unwrap();
        let (vie, tampon) = (Arc::new(()), Partage::depuis(Err(String::new())));
        let mut v = Verification {
            _vie: vie,
            demande: Demande {
                origine: Arc::new(origine),
                doc,
                generation: 0,
                sortie: SortieDeLImage::Copie,
                tampon: tampon.tampon(SortieDeLImage::Copie),
                regles: Default::default(),
            },
            etat: Etat::Pret(Rendu {
                image,
                poids: 0,
                masques: vec![],
                alertes: Alertes::default(),
            }),
            affichage: Affichage {
                vue: Vue::Pixels,
                largeur: 640,
                contours: false,
            },
            tuiles: vec![],
            but: But::Apercu,
            explicite: true,
            rafraichi: false,
        };
        let mut f = crate::composants::banc::Fenetre::nouvelle();
        for plus in [0., 1.] {
            f.taille = Vec2::new(1280. + plus, 900. + plus);
            f.reposer(|ui| v.presenter(ui, false, None));
            assert!(f.montre_nette(Vec2::new(661., 281.)), "fenêtre + {plus}");
        }
    }
}
