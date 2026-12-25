//! Une vue partagée par la bibliothèque et l'éditeur. La vue ne reçoit
//! que les images aplaties. Le zoom et le volet ne lancent aucun calcul.
mod essais;
#[cfg(test)]
pub(crate) use essais::captures_a_retenir;

use crate::{
    apparence,
    appli::partage,
    bibliotheque, composants,
    configuration::Partage,
    dialogues::{self, Dialogue, Place},
    fichiers,
    formulaire::Decimales,
    langue::{Langue, courante, tr},
};
use ccraft_coeur::{
    Document, ImageRvba, RectPx, SortieDeLImage,
    comparaison::{self, Bilan, Calage, Refus, Regle, Regles, Verdict, Zone},
    echelle::echelle,
};
use eframe::egui::{
    self, Color32, Frame, Key, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2,
    emath::GuiRounding as _,
};
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};

pub struct Source {
    pub image: Arc<ImageRvba>,
    tuiles: Vec<(Rect, egui::TextureHandle)>,
    pub nom: String,
    /// Le fichier d'où elle vient, si elle en a un.
    pub(crate) chemin: Option<PathBuf>,
    pub(crate) prise: Option<crate::selection::DerniereZone>,
    // La vérification avant export doit aussi reconnaître les masques
    // pixelisés et les annotations coupées dans chaque document.
    pub(crate) document: Option<Document>,
}

pub(crate) fn ouvrir_protege(chemin: &Path) -> Result<fichiers::Ouvert, String> {
    let chemin = std::fs::canonicalize(chemin).map_err(|e| e.to_string())?;
    if !chemin
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
        && chemin
            .components()
            .any(|c| c.as_os_str().eq_ignore_ascii_case(".originaux"))
        || (chemin
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("png"))
            && bibliotheque::document_d_origine(&chemin).is_some())
    {
        return Err(tr().comparaison.original.into());
    }
    fichiers::ouvrir(&chemin)
}

impl Source {
    pub fn nouvelle(image: ImageRvba, nom: String, document: Option<Document>) -> Self {
        Self {
            image: Arc::new(image),
            tuiles: Vec::new(),
            nom,
            chemin: None,
            prise: (document.as_ref())
                .and_then(|d| crate::selection::DerniereZone::connue(&d.origine)),
            document,
        }
    }
    pub fn fichier(chemin: &Path, configuration: &Partage) -> Result<Self, String> {
        let ouvert = ouvrir_protege(chemin)?;
        let tampon = configuration.tampon(SortieDeLImage::Enregistrement);
        let document = ouvert.document.clone();
        let image = if ouvert.chemin.as_deref().is_some_and(Path::is_file) {
            tampon
                .aplatir(&ouvert.origine, &document)
                .map_err(|e| e.to_string())?
        } else {
            ouvert.origine.image().clone()
        };
        let mut source = Self::nouvelle(image, ouvert.nom().to_owned(), Some(document));
        source.chemin = Some(chemin.to_owned());
        Ok(source)
    }

    /// L'image aplatie d'une autre capture, pour en faire une neuve. Son document ne la suit
    /// pas : ce qu'il retient se contrôle ici, plus rien ne le dirait ensuite.
    pub fn pour_une_neuve(
        chemin: &Path,
        configuration: &Partage,
    ) -> Result<Arc<ImageRvba>, String> {
        let source = Self::fichier(chemin, configuration)?;
        if let Some(d) = &source.document {
            partage::verifier_une_reprise(configuration, d)?;
        }
        Ok(source.image)
    }

    fn detail(&self) -> String {
        let t = &tr().comparaison;
        let s = (t.dimensions)(self.image.largeur(), self.image.hauteur());
        match self.image.densite() {
            Some(d) => format!("{s} · {}", (t.densite)(d.ppp())),
            None => s,
        }
    }

    fn taille(&self) -> Vec2 {
        Vec2::new(self.image.largeur() as f32, self.image.hauteur() as f32)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Vue {
    Cote,
    Volet,
    Superposition,
}

fn erreur(e: Refus) -> &'static str {
    tr().comparaison.erreurs[match e {
        Refus::Dimensions => 0,
        Refus::Seuil => 1,
        Refus::Zone => 2,
        Refus::Conflit => 3,
        Refus::SurfaceVide => 4,
        Refus::CalageIncertain => 5,
        Refus::ZoneStricteIncomparable => 6,
        Refus::TropDeRegions => 7,
        Refus::TropGrand => 8,
        Refus::Cadrage => 9,
        Refus::Densite => 10,
    }]
}

/// Pourquoi les deux images ne se comparent pas, et ce qui reste possible. L'alignement
/// automatique ne se conseille que s'il peut réussir.
fn raison(e: Refus, [a, b]: [&ImageRvba; 2]) -> String {
    let t = &tr().comparaison;
    let taille = comparaison::dimensions;
    if taille(a) == taille(b) {
        return erreur(e).into();
    }
    let passage = echelle(a.into(), b.into());
    let entiere = [1., 2., 0.5].contains(&passage.k);
    match e {
        Refus::Dimensions if entiere && passage.k != 1. && passage.meme_cadrage => {
            t.incompatible.into()
        }
        Refus::Dimensions | Refus::Densite if !entiere => erreur(Refus::Densite).into(),
        Refus::Dimensions | Refus::Cadrage => {
            let ramene = |v: u32| (v as f32 / passage.k).round() as u32;
            let [l, h] = taille(a);
            let [lb, hb] = taille(b).map(ramene);
            (t.cadrage)([l, h], [lb, hb])
        }
        Refus::CalageIncertain => t.sans_ressemblance.into(),
        _ => erreur(e).into(),
    }
}

struct Calcul {
    generation: u64,
    recu: mpsc::Receiver<Result<Bilan, Refus>>,
}

pub struct Comparaison {
    essais: essais::Essais,
    prive: bool,
    /// Deux propositions diffèrent ; aucune n'est la référence de l'autre.
    constat: bool,
    sources: [Source; 2],
    vue: Vue,
    volet: f32,
    opacite: f32,
    zoom: Option<f32>,
    // Le même centre exprimé en pixels de la référence pour les deux volets.
    centre: Vec2,
    regles: Regles,
    trace: Option<Regle>,
    depart: Option<Pos2>,
    region: usize,
    reperes: bool,
    zone: Option<usize>,
    generation: u64,
    configuration: u64,
    travail: Option<Calcul>,
    bilan: Option<Result<Bilan, Refus>>,
    message: Option<String>,
    dialogue: Option<Dialogue<()>>,
    inverses: Option<Regles>,
}

impl Comparaison {
    pub fn nouvelle(a: Source, b: Source, configuration: &Partage) -> Self {
        let centre = a.taille() * 0.5;
        Self {
            essais: Default::default(),
            prive: configuration.profils().confidentiel(),
            constat: false,
            sources: [a, b],
            vue: Vue::Cote,
            volet: 0.5,
            opacite: 0.5,
            zoom: None,
            centre,
            regles: Regles::default(),
            trace: None,
            depart: None,
            region: 0,
            reperes: true,
            zone: None,
            generation: 0,
            configuration: configuration.generation(),
            travail: None,
            bilan: None,
            message: None,
            dialogue: None,
            inverses: None,
        }
    }

    pub(crate) fn zones_du_guide(&self) -> Option<&[Zone]> {
        self.resultat().map(|_| self.regles.zones.as_slice())
    }
    pub(crate) fn regler_pour_le_guide(&mut self, r: Regles) {
        self.proteger();
        self.regles = r;
        self.recalculer();
    }
    #[cfg(test)]
    pub fn noms(&self) -> [&str; 2] {
        self.sources.each_ref().map(|s| s.nom.as_str())
    }
    pub fn proteger(&mut self) {
        self.prive = true;
        self.essais.memoriser = false;
    }

    /// Nomme les deux images et dit ce qui diffère, sans parler de régression.
    pub(crate) fn constater(&mut self) {
        self.constat = true;
    }

    pub fn signaler(&mut self, e: String) {
        self.message = Some(e);
    }

    fn resultat(&self) -> Option<&Bilan> {
        self.bilan.as_ref()?.as_ref().ok()
    }
    fn recalculer(&mut self) {
        self.generation += 1;
        self.essais.invalide = false;
        self.bilan = None;
        self.region = 0;
        self.message = None;
    }
    fn calcul(&mut self, ctx: &egui::Context) {
        if self.essais.invalide {
            return;
        }
        if let Some(travail) = &self.travail {
            match travail.recu.try_recv() {
                Ok(bilan) => {
                    if self.generation == travail.generation {
                        self.bilan = Some(bilan);
                    }
                    self.travail = None;
                }
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.travail = None;
                    self.message = Some(tr().comparaison.impossible.into());
                    return;
                }
            }
        }
        if self.bilan.is_some() {
            return;
        }
        let [a, b] = self.sources.each_ref().map(|s| s.image.clone());
        let regles = self.regles.clone();
        let (envoi, recu) = mpsc::channel();
        let id = ctx.viewport_id();
        let reveil = ctx.clone();
        let lance = std::thread::Builder::new()
            .name("comparaison".into())
            .spawn(move || {
                let _ = envoi.send(comparaison::comparer(&a, &b, &regles));
                reveil.request_repaint_of(id);
            });
        if lance.is_ok() {
            self.travail = Some(Calcul {
                generation: self.generation,
                recu,
            });
        } else {
            self.message = Some(tr().comparaison.impossible.into());
        }
    }

    fn inverser(&mut self) {
        self.essais.dissocier();
        self.sources.swap(0, 1);
        // Les zones appartiennent à leur référence. Les retrouver à la
        // prochaine inversion, sans en appliquer une au mauvais document.
        let autres = self.inverses.take().unwrap_or_else(|| Regles {
            seuil_pourcent: self.regles.seuil_pourcent,
            ..Default::default()
        });
        self.inverses = Some(std::mem::replace(&mut self.regles, autres));
        self.zone = None;
        self.trace = None;
        self.ajuster();
        self.recalculer();
    }
    fn ajuster(&mut self) {
        self.zoom = None;
        self.centre = self.sources[0].taille() * 0.5;
    }
    fn naviguer(&mut self, delta: isize, place: Vec2) {
        let Some(b) = self.resultat() else { return };
        if b.regions.is_empty() {
            return;
        }
        let i = (self.region as isize + delta).rem_euclid(b.regions.len() as isize) as usize;
        let z = rectangle(b.regions[i].cadre);
        self.region = i;
        self.reperes = true;
        self.centre = z.center().to_vec2();
        self.zoom = Some(
            (place.x * 0.32 / z.width())
                .min(place.y * 0.45 / z.height())
                .clamp(0.05, 8.0),
        );
    }

    fn exporter(&self, chemin: &Path, configuration: &Partage) -> Result<(), String> {
        use std::io::Write;
        if self.prive {
            return Err(tr().comparaison.prive.into());
        }
        let bilan = self.resultat().ok_or(tr().comparaison.impossible)?;
        if configuration.generation() != self.configuration {
            return Err(tr().comparaison.invalide.into());
        }
        for s in &self.sources {
            partage::verifier_sortie(configuration, s.document.as_ref(), &s.image)?;
        }
        let image = comparaison::rapport(
            &self.sources[0].image,
            &self.sources[1].image,
            &self.regles,
            bilan,
            courante() == Langue::Anglais,
        )?;
        let png = ccraft_coeur::encoder_png(&image).map_err(|e| e.to_string())?;
        if configuration.generation() != self.configuration {
            return Err(tr().comparaison.invalide.into());
        }
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(chemin)
            .map_err(|e| e.to_string())?;
        if let Err(e) = f.write_all(&png).and_then(|_| crate::disque::forcer(&f)) {
            drop(f);
            let _ = std::fs::remove_file(chemin);
            return Err(e.to_string());
        }
        Ok(())
    }

    pub fn afficher(&mut self, ui: &mut egui::Ui, configuration: &Partage) -> bool {
        let ctx = ui.ctx().clone();
        let j = apparence::jetons();
        let t = &tr().comparaison;
        let mut ouvert = true;
        self.calcul(&ctx);
        self.suivre_essais(&ctx, configuration);
        if let Some(((), Some(chemin))) =
            dialogues::suivre(&mut self.dialogue, &ctx, Place::Fenetre)
        {
            self.message = Some(match self.exporter(&chemin, configuration) {
                Ok(()) => t.exporte.into(),
                Err(e) => e,
            });
        }
        if !ctx.egui_wants_keyboard_input() && self.dialogue.is_none() {
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                if self.trace.take().is_none() {
                    return false;
                }
                self.depart = None;
            }
            if ctx.input(|i| i.key_pressed(Key::ArrowDown)) {
                self.naviguer(1, ui.available_size());
            }
            if ctx.input(|i| i.key_pressed(Key::ArrowUp)) {
                self.naviguer(-1, ui.available_size());
            }
            let delta = ctx.input(|i| {
                i32::from(i.key_pressed(Key::ArrowRight)) - i32::from(i.key_pressed(Key::ArrowLeft))
            }) as f32;
            let taux = if self.vue == Vue::Volet {
                &mut self.volet
            } else {
                &mut self.opacite
            };
            *taux = (*taux + delta * 0.02).clamp(0., 1.);
        }
        let memes = self.sources[0].taille() == self.sources[1].taille();
        let superposable = memes || self.resultat().is_some();
        if !superposable {
            self.vue = Vue::Cote;
        }
        egui::Panel::top("comparaison-outils")
            .frame(Frame::new().fill(j.chrome).inner_margin(12))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if composants::bouton_secondaire(ui, tr().commun.fermer).clicked() {
                        ouvert = false;
                    }
                    ui.heading(t.comparer);
                    ui.separator();
                    for (vue, nom) in [Vue::Cote, Vue::Volet, Vue::Superposition]
                        .into_iter()
                        .zip(t.vues)
                    {
                        ui.add_enabled_ui(superposable || vue == Vue::Cote, |ui| {
                            ui.selectable_value(
                                &mut self.vue,
                                vue,
                                RichText::new(nom).color(j.texte),
                            );
                        });
                    }
                    if ui
                        .selectable_label(
                            self.essais.ouverts,
                            RichText::new(t.essais).color(j.texte),
                        )
                        .clicked()
                    {
                        self.basculer_essais(configuration);
                    }
                    if ui.button(t.inverser).clicked() {
                        self.inverser();
                    }
                    if ui.button(tr().partage.ajuster).clicked() {
                        self.ajuster();
                    }
                    if ui.button("100 %").clicked() {
                        self.zoom = Some(1. / ctx.pixels_per_point());
                    }
                    if composants::bouton_principal(
                        ui,
                        None,
                        t.exporter,
                        !self.prive && self.resultat().is_some() && self.dialogue.is_none(),
                        None,
                        None,
                    )
                    .clicked()
                    {
                        self.dialogue = Some(Dialogue::nouveau(
                            dialogues::Demande::enregistrer(
                                t.exporter,
                                "comparaison.png",
                                tr().commun.image_png,
                            ),
                            (),
                        ));
                    }
                });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    let avant = self.regles.clone();
                    ui.label(t.seuil);
                    ui.add(
                        egui::DragValue::new(&mut self.regles.seuil_pourcent)
                            .speed(0.01)
                            .range(0.0..=100.0)
                            .fixed_decimals(4)
                            .suffix(" %")
                            .decimales(),
                    );
                    let mut rang = match self.regles.calage {
                        Calage::Aucun => 0,
                        Calage::Automatique => 1,
                        Calage::Manuel { .. } => 2,
                    };
                    let ancien = rang;
                    egui::ComboBox::from_id_salt("calage")
                        .selected_text(t.calages[rang])
                        .show_ui(ui, |ui| {
                            for (i, nom) in t.calages.iter().enumerate() {
                                ui.selectable_value(&mut rang, i, *nom);
                            }
                        });
                    if rang != ancien {
                        self.regles.calage = [
                            Calage::Aucun,
                            Calage::Automatique,
                            Calage::Manuel { dx: 0, dy: 0 },
                        ][rang];
                    }
                    if let Calage::Manuel { dx, dy } = &mut self.regles.calage {
                        ui.add(egui::DragValue::new(dx).prefix("x "));
                        ui.add(egui::DragValue::new(dy).prefix("y "));
                    }
                    ui.separator();
                    ui.checkbox(&mut self.reperes, t.reperes);
                    ui.label(t.ajouter);
                    for (r, nom) in [Regle::Standard, Regle::Stricte, Regle::Ignoree]
                        .into_iter()
                        .zip(t.regles)
                    {
                        if ui
                            .selectable_label(
                                self.trace == Some(r),
                                RichText::new(nom).color(j.texte),
                            )
                            .clicked()
                        {
                            self.trace = if self.trace == Some(r) { None } else { Some(r) };
                            self.depart = None;
                        }
                    }
                    if self.vue != Vue::Cote {
                        let (nom, taux) = if self.vue == Vue::Volet {
                            (t.position, &mut self.volet)
                        } else {
                            (t.opacite, &mut self.opacite)
                        };
                        ui.add(egui::Slider::new(taux, 0.0..=1.0).text(nom).decimales());
                    }
                    if self.regles != avant {
                        self.recalculer();
                    }
                });
                if !self.regles.zones.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        for (i, z) in self.regles.zones.iter().enumerate() {
                            let nom = t.regles[z.regle as usize];
                            if ui
                                .selectable_label(
                                    self.zone == Some(i),
                                    RichText::new(format!("{} · {nom}", i + 1)).color(j.texte),
                                )
                                .clicked()
                            {
                                self.zone = Some(i);
                            }
                        }
                        if let Some(i) = self.zone {
                            let z = &mut self.regles.zones[i];
                            let avant = *z;
                            let taille = comparaison::dimensions(&self.sources[0].image);
                            for (v, prefix, max, min) in [
                                (&mut z.cadre.x, "x ", taille[0] - 1, 0),
                                (&mut z.cadre.y, "y ", taille[1] - 1, 0),
                                (&mut z.cadre.largeur, "↔ ", taille[0], 1),
                                (&mut z.cadre.hauteur, "↕ ", taille[1], 1),
                            ] {
                                ui.add(egui::DragValue::new(v).prefix(prefix).range(min..=max));
                            }
                            if *z != avant {
                                self.recalculer();
                            }
                            if ui.button(t.retirer).clicked() {
                                self.regles.zones.remove(i);
                                self.zone = None;
                                self.recalculer();
                            }
                        }
                    });
                }
                if self.trace.is_some() {
                    ui.label(t.choisir);
                }
                self.essais(ui, configuration);
                if let Some(m) = &self.message {
                    ui.label(m);
                }
            });
        egui::Panel::bottom("comparaison-etat")
            .frame(Frame::new().fill(j.chrome).inner_margin(12))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| match &self.bilan {
                    Some(Ok(b)) => {
                        let (nom, c) = match b.verdict {
                            Verdict::Identique => (t.verdicts[0], j.reussite),
                            Verdict::AccepteAvecEcarts => (t.verdicts[1], j.lien),
                            Verdict::Regression if self.constat => (t.differences, j.lien),
                            Verdict::Regression => (t.verdicts[2], j.erreur),
                        };
                        ui.colored_label(c, nom);
                        ui.label((t.bilan)(
                            b.regions.len(),
                            b.differents,
                            b.compares,
                            b.pourcentage,
                        ));
                        let tr = b.transformation;
                        if tr.reechelonnee {
                            ui.label(t.remise);
                        }
                        if tr.dx != 0 || tr.dy != 0 {
                            ui.label((t.deplacement)(tr.dx, tr.dy, b.sans_correspondance));
                        }
                        if !b.regions.is_empty() {
                            let n = b.regions.len();
                            if ui.button(t.precedent).clicked() {
                                self.naviguer(-1, ctx.content_rect().size());
                            }
                            ui.label(format!("{} / {n}", self.region + 1));
                            if ui.button(t.suivant).clicked() {
                                self.naviguer(1, ctx.content_rect().size());
                            }
                        }
                    }
                    Some(Err(e)) => {
                        ui.colored_label(j.erreur, t.verdicts[3]);
                        ui.label(raison(*e, self.sources.each_ref().map(|s| &*s.image)));
                    }
                    None if self.essais.invalide => {
                        ui.colored_label(j.erreur, t.verdicts[3]);
                    }
                    None => {
                        ui.spinner();
                        ui.label(t.attente);
                    }
                });
                ui.label(RichText::new(t.legende).color(j.texte_second));
            });
        egui::CentralPanel::default()
            .frame(Frame::new().fill(j.toile).inner_margin(12))
            .show(ui, |ui| self.toile(ui));
        ouvert
    }

    fn toile(&mut self, ui: &mut egui::Ui) {
        let t = &tr().comparaison;
        let j = apparence::jetons();
        let largeur = ui.available_width();
        ui.columns(2, |colonnes| {
            for (i, col) in colonnes.iter_mut().enumerate() {
                col.horizontal(|ui| {
                    if self.constat {
                        ui.add(egui::Label::new(
                            RichText::new(&self.sources[i].nom).strong(),
                        ));
                        ui.label(self.sources[i].detail());
                        return;
                    }
                    ui.strong(if i == 0 { t.avant } else { t.apres });
                    ui.label(self.sources[i].detail());
                    ui.add(
                        egui::Label::new(RichText::new(&self.sources[i].nom).color(j.texte_second))
                            .truncate(),
                    );
                });
            }
        });
        ui.add_space(8.);
        let (espace, reponse) = ui.allocate_exact_size(
            ui.available_size().max(Vec2::splat(1.)),
            Sense::click_and_drag(),
        );
        let cote = self.vue == Vue::Cote;
        let largeur_vue = if cote { (largeur - 12.) * 0.5 } else { largeur };
        let volets = [
            espace.with_max_x(espace.left() + largeur_vue),
            espace.with_min_x(espace.right() - largeur_vue),
        ];
        let tailles = self.sources.each_ref().map(Source::taille);
        let transformation = self
            .resultat()
            .map(|b| b.transformation)
            .unwrap_or_default();
        let facteur = self.resultat().map_or(1., Bilan::facteur);
        let taille = if transformation.reechelonnee {
            tailles[0]
        } else {
            tailles[0].max(tailles[1])
        };
        let ajuste = (largeur_vue / taille.x)
            .min(espace.height() / taille.y)
            .max(0.001);
        let mut zoom = self.zoom.unwrap_or(ajuste);
        let pointeur = reponse
            .interact_pointer_pos()
            .or_else(|| reponse.hover_pos());
        if let Some(p) = pointeur {
            let souris = if cote && volets[1].contains(p) { 1 } else { 0 };
            let delta = ui.input(|i| i.smooth_scroll_delta.y);
            if reponse.hovered() && delta != 0.0 {
                let facteur = (delta * 0.006).exp();
                let nouveau = (zoom * facteur).clamp(0.002, 32.0);
                self.centre += (p - volets[souris].center()) * (1. / zoom - 1. / nouveau);
                self.zoom = Some(nouveau);
                zoom = nouveau;
            }
            if self.trace.is_none() && reponse.dragged() {
                if self.vue == Vue::Volet && !ui.input(|i| i.key_down(Key::Space)) {
                    self.volet = ((p.x - espace.left()) / espace.width()).clamp(0., 1.);
                } else {
                    self.centre -= reponse.drag_delta() / zoom;
                }
            }
        }
        let volet_x = espace.left() + espace.width() * self.volet;
        let mut surface = Rect::NOTHING;
        for i in 0..2 {
            let v = volets[i];
            let mut clip = v;
            if self.vue == Vue::Volet {
                if i == 0 {
                    clip.max.x = volet_x
                } else {
                    clip.min.x = volet_x
                }
            }
            let peintre = ui.painter().with_clip_rect(clip);
            let echelle = if i == 1 { 1. / facteur } else { 1. };
            let offset = if i == 1 {
                Vec2::new(transformation.dx as f32, transformation.dy as f32)
            } else {
                Vec2::ZERO
            };
            let centre = if self.zoom.is_none()
                && !transformation.reechelonnee
                && tailles[0] != tailles[1]
            {
                tailles[i] * 0.5
            } else {
                self.centre
            };
            // Sur un pixel de l'écran, et les deux images du même pas : elles restent calées.
            let ppp = ui.ctx().pixels_per_point();
            let coin = (v.center() - centre * zoom).round_to_pixels(ppp);
            let origine = coin - offset * zoom;
            let source = &mut self.sources[i];
            if source.tuiles.is_empty() {
                source.tuiles = partage::charger(ui.ctx(), &source.image);
            }
            let opacite = if i == 1 && self.vue == Vue::Superposition {
                self.opacite
            } else {
                1.
            };
            for (tuile, texture) in &source.tuiles {
                let cible = Rect::from_min_size(
                    origine + tuile.min.to_vec2() * echelle * zoom,
                    tuile.size() * echelle * zoom,
                );
                if cible.intersects(clip) {
                    peintre.image(
                        texture.id(),
                        cible,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                        Color32::WHITE.linear_multiply(opacite),
                    );
                }
            }
            let reference = Rect::from_min_size(origine + offset * zoom, tailles[0] * zoom);
            if i == 0 {
                surface = reference;
            }
            // Dans les deux volets le repère de la référence est le même.
            let cible = |r: RectPx| {
                let z = rectangle(r);
                Rect::from_min_size(reference.min + z.min.to_vec2() * zoom, z.size() * zoom)
            };
            for (n, z) in self.regles.zones.iter().enumerate() {
                let (s, c) = match z.regle {
                    Regle::Stricte => ("!", j.erreur),
                    Regle::Ignoree => ("×", j.texte_second),
                    Regle::Standard => ("=", j.lien),
                };
                contour(
                    &peintre,
                    cible(z.cadre),
                    c,
                    format!("{s}{}", n + 1),
                    self.zone == Some(n),
                );
            }
            if self.reperes
                && let Some(b) = self.resultat()
            {
                let mut numerotes: Vec<Rect> = Vec::new();
                // Dessiner la sélection en dernier. Les étiquettes ne
                // doivent pas masquer les détails voisins à faible zoom.
                let dense = b.regions.len() > 40;
                let choix = b.regions.get(self.region).map(|r| cible(r.cadre));
                if let Some(r) = choix {
                    numerotes.push(r.expand(30.));
                }
                for (n, r) in b
                    .regions
                    .iter()
                    .enumerate()
                    .filter(|(n, _)| *n != self.region)
                {
                    let zone = cible(r.cadre);
                    if !zone.intersects(clip) {
                        continue;
                    }
                    let etiquette = Rect::from_min_size(
                        zone.left_top() - Vec2::new(0., 22.),
                        Vec2::new(46., 24.),
                    );
                    if (dense && zoom < 1.)
                        || numerotes.len() >= 24
                        || numerotes.iter().any(|e| e.intersects(etiquette))
                    {
                        let c = if r.strict {
                            j.erreur
                        } else {
                            Color32::from_rgb(255, 182, 72)
                        };
                        peintre.rect_stroke(
                            zone,
                            1,
                            Stroke::new(1., c.gamma_multiply(if dense { 0.5 } else { 1. })),
                            StrokeKind::Outside,
                        );
                    } else {
                        numerotes.push(etiquette);
                        contour(
                            &peintre,
                            zone,
                            if r.strict {
                                j.erreur
                            } else {
                                Color32::from_rgb(255, 182, 72)
                            },
                            (n + 1).to_string(),
                            false,
                        );
                    }
                }
                if let Some(r) = choix
                    && r.intersects(clip)
                {
                    contour(
                        &peintre,
                        r,
                        Color32::from_rgb(255, 182, 72),
                        (self.region + 1).to_string(),
                        true,
                    );
                }
            }
        }
        if self.vue == Vue::Volet {
            ui.painter()
                .vline(volet_x, espace.y_range(), Stroke::new(2., j.texte));
            ui.painter()
                .circle_filled(Pos2::new(volet_x, espace.center().y), 6., j.texte);
        }
        if let Some(regle) = self.trace {
            let clip = volets[0].intersect(surface);
            if reponse.drag_started()
                && let Some(p) = ui.input(|i| i.pointer.press_origin())
                && clip.contains(p)
            {
                self.depart = Some(p);
            }
            if let (Some(debut), Some(fin)) = (self.depart, pointeur) {
                let r = Rect::from_two_pos(debut, fin).intersect(clip);
                ui.painter()
                    .rect_stroke(r, 0, Stroke::new(2., j.lien), StrokeKind::Inside);
                if reponse.drag_stopped() && r.is_positive() {
                    let a = ((r.min - surface.min) / zoom).floor().max(Vec2::ZERO);
                    let b = ((r.max - surface.min) / zoom).ceil().min(tailles[0]);
                    if b.x > a.x && b.y > a.y {
                        self.regles.zones.push(Zone {
                            regle,
                            cadre: RectPx {
                                x: a.x as u32,
                                y: a.y as u32,
                                largeur: (b.x - a.x) as u32,
                                hauteur: (b.y - a.y) as u32,
                            },
                        });
                        self.zone = Some(self.regles.zones.len() - 1);
                        self.trace = None;
                        self.recalculer();
                        ui.ctx().request_repaint();
                    }
                }
            }
            if reponse.drag_stopped() {
                self.depart = None;
            }
        }
    }
}

fn rectangle(r: RectPx) -> Rect {
    Rect::from_min_size(
        Pos2::new(r.x as f32, r.y as f32),
        Vec2::new(r.largeur as f32, r.hauteur as f32),
    )
}

fn contour(p: &egui::Painter, r: Rect, c: Color32, s: String, choisi: bool) {
    let epaisseur = if choisi { 3. } else { 1.5 };
    p.rect_stroke(
        r,
        1,
        Stroke::new(epaisseur + 2., Color32::BLACK),
        StrokeKind::Outside,
    );
    p.rect_stroke(
        r.expand(1.),
        1,
        Stroke::new(epaisseur, c),
        StrokeKind::Outside,
    );
    let at = r.left_top() + Vec2::new(0., -20.);
    let at = Pos2::new(at.x, at.y.max(p.clip_rect().top()));
    let g = p.layout_no_wrap(s, egui::FontId::proportional(13.), Color32::BLACK);
    let fond = Rect::from_min_size(at, g.size() + Vec2::new(8., 4.));
    p.rect_filled(fond, 3, c);
    p.galley(at + Vec2::new(4., 2.), g, Color32::BLACK);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 99.6 : « essaie l'alignement automatique » ne se dit ni quand il vient d'échouer, ni
    /// quand il échouerait. Le refus donne sa vraie raison.
    #[test]
    fn un_refus_ne_conseille_l_alignement_que_s_il_peut_aboutir() {
        let image = |l: u32, h: u32, ppp: Option<f64>| {
            ImageRvba::new(l, h, [240, 242, 246, 255].repeat((l * h) as usize))
                .unwrap()
                .avec_densite(ppp.and_then(ccraft_coeur::Densite::depuis_ppp))
        };
        let une = image(690, 410, None);
        let t = &tr().comparaison;
        for (b, sans, avec) in [
            (
                image(1376, 822, Some(192.)),
                t.incompatible.to_string(),
                t.sans_ressemblance.to_string(),
            ),
            (
                image(700, 300, None),
                (t.cadrage)([690, 410], [700, 300]),
                (t.cadrage)([690, 410], [700, 300]),
            ),
            (
                image(1035, 615, Some(144.)),
                erreur(Refus::Densite).into(),
                erreur(Refus::Densite).into(),
            ),
        ] {
            for (calage, attendu) in [(Calage::Aucun, sans), (Calage::Automatique, avec)] {
                let regles = Regles {
                    calage,
                    ..Default::default()
                };
                let e = comparaison::comparer(&une, &b, &regles).unwrap_err();
                assert_eq!(raison(e, [&une, &b]), attendu, "{calage:?} {e:?}");
            }
        }
    }

    /// 96.5 : à 100 %, chaque pixel d'une image tombe sur un pixel de l'écran.
    #[test]
    fn a_100_pour_cent_la_comparaison_est_nette_quelle_que_soit_la_fenetre() {
        let source = |teinte| {
            let image = ImageRvba::new(91, 61, [teinte, 9, 9, 255].repeat(91 * 61)).unwrap();
            Source::nouvelle(image, "a.png".into(), None)
        };
        let c = Partage::depuis(Err(String::new()));
        let mut a = Comparaison::nouvelle(source(10), source(90), &c);
        let mut f = crate::composants::banc::Fenetre::nouvelle();
        f.passe(vec![], |ui| a.afficher(ui, &c));
        a.zoom = Some(1.);
        for plus in [0., 1.] {
            f.taille = Vec2::new(1280. + plus, 900. + plus);
            for _ in 0..4 {
                f.passe(vec![], |ui| a.afficher(ui, &c));
            }
            assert!(f.montre_nette(Vec2::new(91., 61.)), "fenêtre + {plus}");
        }
    }
}
