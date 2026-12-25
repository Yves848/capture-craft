//! Lecture manuelle par défaut. La progression ne contient que des identifiants,
//! des indices de choix et des décisions. Aucun pixel observé n'en fait partie.
use super::verification::{Contenu, Raison, contenu, montre, rayon_des_coins};
use super::*;
use crate::{
    appli::partage,
    capture::ciblee::{self, Cible, Empechement, Perimetre},
    formulaire::Decimales,
};
use ccraft_coeur::{
    ImageRvba,
    guide::{Etape as Instruction, Guide, langues::ImageLue, parcours::Observation},
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum EtatLu {
    Manuel,
    Visuel,
    Passe,
    Inconnu,
}

impl EtatLu {
    fn nom(self) -> &'static str {
        let t = &tr().lecture_guide;
        match self {
            Self::Manuel => t.manuelle,
            Self::Visuel => t.visuelle,
            Self::Passe => t.ignoree,
            Self::Inconnu => t.inconnue,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Passage {
    id: String,
    etat: EtatLu,
    choix: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Progression {
    guide: String,
    revision: String,
    chemin: Vec<Passage>,
    etape: Option<String>,
}
impl Progression {
    fn nouvelle(g: &Guide) -> Self {
        Self {
            guide: g.id.clone(),
            revision: g.revision.clone(),
            chemin: vec![],
            etape: g.etapes.first().map(|e| e.id.clone()),
        }
    }
    fn position(&self, g: &Guide) -> Option<usize> {
        let id = self.etape.as_ref()?;
        g.etapes.iter().position(|e| &e.id == id)
    }
    fn avancer(&mut self, g: &Guide, etat: EtatLu, choix: Option<usize>) -> bool {
        let Some(i) = self.position(g) else {
            return false;
        };
        let e = &g.etapes[i];
        let p = &e.parcours;
        let suivante = || g.etapes.get(i + 1).map(|a| a.id.clone());
        let suite = match (etat, choix) {
            (EtatLu::Inconnu, None) => None,
            (EtatLu::Passe, None) if p.facultative => suivante(),
            (EtatLu::Manuel | EtatLu::Visuel, None) if p.choix.is_empty() => suivante(),
            (EtatLu::Manuel | EtatLu::Visuel, Some(j)) if j < p.choix.len() => {
                p.choix[j].vers.clone()
            }
            _ => return false,
        };
        if let Some(id) = &suite
            && !g.etapes.iter().any(|e| &e.id == id)
        {
            return false;
        }
        self.chemin.push(Passage {
            id: e.id.clone(),
            etat,
            choix,
        });
        self.etape = suite;
        true
    }
    fn revenir(&mut self) {
        if let Some(p) = self.chemin.pop() {
            self.etape = Some(p.id)
        }
    }
    fn compatible(&self, g: &Guide) -> bool {
        if self.guide != g.id || self.revision != g.revision || self.chemin.len() > 10000 {
            return false;
        }
        let mut controle = Self::nouvelle(g);
        for passage in &self.chemin {
            if controle.etape.as_ref() != Some(&passage.id)
                || !controle.avancer(g, passage.etat, passage.choix)
            {
                return false;
            }
        }
        controle == *self
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Constat {
    Correspond,
    Autre(usize),
    Inconnu,
    Impossible(Raison),
}

fn comparer(
    g: &Guide,
    e: &Instruction,
    (actuelle, echelle): (&ImageRvba, f64),
    mut charger: impl FnMut(&Instruction) -> Result<Contenu, Raison>,
) -> Constat {
    let p = &e.parcours;
    let principal = p
        .image
        .iter()
        .filter(|_| p.observation == Observation::Reponse)
        .map(|r| (r, Constat::Correspond));
    let autres = p
        .choix
        .iter()
        .enumerate()
        .filter_map(|(i, c)| Some((c.image.as_ref()?, Constat::Autre(i))));
    let mut resultat = None;
    for (r, issue) in principal.chain(autres) {
        let e = r.retrouver(g).ok_or(Raison::Reference);
        let (reference, rayon) = match e.and_then(&mut charger) {
            Ok(r) => {
                let rayon = rayon_des_coins(&r, echelle);
                (r, rayon)
            }
            Err(raison) => return Constat::Impossible(raison),
        };
        // Une zone tracée à la main commence à un ou deux points du bord de la fenêtre.
        match montre(&reference, actuelle, p, 2 * echelle.ceil() as u32, rayon) {
            Err(raison) => return Constat::Impossible(raison),
            Ok(true) if resultat.is_some_and(|c| c != Constat::Inconnu) => {
                return Constat::Inconnu;
            }
            Ok(true) => resultat = Some(issue),
            Ok(false) => {
                resultat.get_or_insert(Constat::Inconnu);
            }
        }
    }
    // Une attente n'est pas une réponse : il n'y a pas d'image à reconnaître.
    resultat.unwrap_or(Constat::Impossible(Raison::Reference))
}

#[derive(Default)]
struct Controle {
    fenetres: Vec<Cible>,
    proposition: Option<Perimetre>,
    constat: Option<Constat>,
}
impl Controle {
    fn panneau(
        &mut self,
        ui: &mut egui::Ui,
        g: &Guide,
        e: &Instruction,
        charger: impl FnMut(&Instruction) -> Result<Contenu, Raison>,
    ) {
        let t = &tr().lecture_guide;
        if ui.button(t.verifier).clicked() {
            self.proposition = None;
            self.fenetres = ciblee::lister();
            let vide = self.fenetres.is_empty();
            self.constat = vide.then_some(Constat::Impossible(Raison::SansFenetre));
        }
        if !self.fenetres.is_empty() {
            ui.weak(t.portee);
            for f in &self.fenetres {
                if ui
                    .selectable_label(
                        self.proposition.as_ref().is_some_and(|p| &p.cible == f),
                        format!("{} · {}", f.application, f.titre),
                    )
                    .clicked()
                {
                    self.proposition = Perimetre::proposer(f.clone());
                    let raison = Raison::Fenetre(Empechement::Illisible);
                    self.constat =
                        (self.proposition.is_none()).then_some(Constat::Impossible(raison));
                }
            }
            if let Some(p) = &self.proposition {
                let [x, y, w, h] = p.cible.cadre;
                let [a, b] = p.pixels;
                ui.label(format!(
                    "({x}, {y}) · {w} × {h} · {a} × {b} px · {}×",
                    (tr().commun.centiemes)(p.echelle as f32)
                ));
                if ui.button(t.confirmer).clicked()
                    && let Some(p) = self.proposition.take()
                {
                    self.fenetres.clear();
                    let echelle = p.echelle;
                    self.constat = Some(match p.controler() {
                        Ok(image) => comparer(g, e, (&image, echelle), charger),
                        Err(e) => Constat::Impossible(Raison::Fenetre(e)),
                    });
                }
            }
            if ui.button(tr().commun.annuler).clicked() {
                *self = Default::default();
            }
        }
        if let Some(obs) = self.constat {
            let nom = match obs {
                Constat::Impossible(raison) => {
                    ui.label(raison.dite());
                    t.impossible.into()
                }
                Constat::Inconnu => t.different.into(),
                Constat::Correspond => t.correspond.into(),
                Constat::Autre(i) => format!("{} · {}", t.autre, e.parcours.choix[i].libelle),
            };
            ui.label(nom);
            if ui.button(t.rectifier).clicked() {
                *self = Default::default();
            }
        }
    }
}

#[derive(Default)]
struct Vue {
    dossier: String,
    taille: Vec2,
    tuiles: Vec<(Rect, egui::TextureHandle)>,
}
impl Vue {
    fn afficher(
        &mut self,
        ui: &mut egui::Ui,
        lue: &ImageLue,
        dir: &Path,
        zoom: f32,
    ) -> Result<(), String> {
        if self.dossier != lue.dossier {
            let image = super::parcours::illustration(dir, lue)?;
            self.taille = Vec2::new(image.largeur() as f32, image.hauteur() as f32);
            self.tuiles = partage::charger(ui.ctx(), &image);
            self.dossier = lue.dossier.clone();
        }
        let k = (ui.available_width() / self.taille.x).min(1.).max(0.001) * zoom;
        egui::ScrollArea::both()
            .id_salt(&lue.dossier)
            .max_height((ui.ctx().content_rect().height() * 0.36).max(130.))
            .show(ui, |ui| {
                let (r, _) = ui.allocate_exact_size(self.taille * k, Sense::hover());
                for (portion, tex) in &self.tuiles {
                    ui.painter().image(
                        tex.id(),
                        Rect::from_min_size(r.min + portion.min.to_vec2() * k, portion.size() * k),
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.)),
                        Color32::WHITE,
                    );
                }
            });
        Ok(())
    }
}

pub(super) struct Lecteur {
    guide: Guide,
    /// L'image de chaque étape, dans la langue suivie.
    images: Vec<ImageLue>,
    dir: PathBuf,
    progression: Progression,
    sauvegarde: Option<PathBuf>,
    pause: bool,
    reduit: bool,
    devant: bool,
    message: Option<&'static str>,
    controle: Controle,
    vue: Vue,
    zoom: f32,
}
impl Lecteur {
    fn ouvrir(g: Guide, images: Vec<ImageLue>, dir: PathBuf, persister: bool) -> Self {
        let t = &tr().lecture_guide;
        let sauvegarde = persister.then(|| dir.join("progression.json"));
        let mut message = None;
        let mut progression = Progression::nouvelle(&g);
        let mut pause = false;
        if let Some(f) = &sauvegarde {
            if f.is_file() {
                match fs::read(f)
                    .ok()
                    .and_then(|b| serde_json::from_slice::<Progression>(&b).ok())
                    .filter(|p| p.compatible(&g))
                {
                    Some(p) => {
                        progression = p;
                        pause = true;
                    }
                    None => message = Some(t.version),
                }
            } else if let Some(parent) = dir.parent()
                && let Ok(dossiers) = fs::read_dir(parent)
                && dossiers
                    .flatten()
                    .filter(|f| f.file_name().to_string_lossy().starts_with("revision-"))
                    .any(|d| {
                        fs::read(d.path().join("progression.json"))
                            .ok()
                            .and_then(|p| serde_json::from_slice::<Progression>(&p).ok())
                            .is_some_and(|p| p.guide == g.id && p.revision != g.revision)
                    })
            {
                message = Some(t.version);
            }
        } else {
            message = Some(t.memoire)
        }
        Self {
            guide: g,
            images,
            dir,
            progression,
            sauvegarde,
            pause,
            reduit: false,
            devant: true,
            message,
            controle: Default::default(),
            vue: Default::default(),
            zoom: 1.,
        }
    }
    fn garder(&mut self, c: &Partage) {
        if let Some(f) = &self.sauvegarde
            && !c.profils().confidentiel()
        {
            let fichier = self
                .dir
                .join(format!(".lecture-{}", versions::identifiant()));
            if serde_json::to_vec(&self.progression)
                .ok()
                .is_none_or(|b| disque::poser(&fichier, f, &b).is_err())
            {
                self.message = Some(tr().lecture_guide.memoire);
            }
        }
    }
    fn panneau(&mut self, ui: &mut egui::Ui, c: &Partage) -> bool {
        let t = &tr().lecture_guide;
        let j = apparence::jetons();
        ui.spacing_mut().item_spacing = Vec2::new(8., 7.);
        let touche = |k| ui.input(|i| i.key_pressed(k));
        let retour = touche(egui::Key::ArrowLeft);
        let avancer = touche(egui::Key::ArrowRight);
        let pause = touche(egui::Key::Space);
        let mut quitter = touche(egui::Key::Escape) || ui.input(|i| i.viewport().close_requested());
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&self.guide.titre).size(16.).strong());
            if ui
                .button(if self.reduit { t.agrandir } else { t.reduire })
                .clicked()
            {
                self.reduit = !self.reduit;
                ui.ctx()
                    .send_viewport_cmd(egui::ViewportCommand::InnerSize(if self.reduit {
                        Vec2::new(385., 146.)
                    } else {
                        Vec2::new(440., 670.)
                    }));
            }
            ui.checkbox(&mut self.devant, t.devant);
        });
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(if self.pause { t.reprendre } else { t.pause })
                .clicked()
                || pause
            {
                self.pause = !self.pause;
                self.controle = Default::default();
                if self.pause {
                    self.garder(c);
                }
            }
            if ui.button(t.quitter).clicked() {
                quitter = true;
            }
        });
        if quitter {
            self.garder(c);
            return false;
        }
        if self.reduit {
            return true;
        }
        if let Some(m) = self.message {
            ui.weak(m);
        }
        if self.pause {
            if ui.button(t.recommencer).clicked() {
                self.progression = Progression::nouvelle(&self.guide);
                self.pause = false;
            }
            return true;
        }
        ui.separator();
        let visitees: std::collections::BTreeSet<_> =
            self.progression.chemin.iter().map(|p| &p.id).collect();
        let n = visitees.len();
        let mut revenir = false;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(format!("{} · {}", t.parcourues, n)).color(j.texte_second));
            if !self.progression.chemin.is_empty() {
                revenir = composants::bouton_secondaire(ui, t.retour).clicked();
            }
        });
        if !self.progression.chemin.is_empty() && (revenir || retour) {
            self.progression.revenir();
            self.controle = Default::default();
            self.zoom = 1.;
        }
        let mut decision = None;
        if let Some(i) = self.progression.position(&self.guide) {
            let e = &self.guide.etapes[i];
            let p = &e.parcours;
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!("{} {}", self.guide.terme, i + 1))
                        .color(j.lien)
                        .strong()
                        .size(19.),
                );
                if p.facultative {
                    ui.weak(t.facultative);
                }
                if e.masque_a_controler() {
                    ui.colored_label(j.erreur, tr().mode_operatoire.etats[3]);
                }
            });
            if !e.legende.is_empty() {
                ui.label(RichText::new(&e.legende).size(17.));
            }
            if let Some(ajout) = &e.ajout {
                ui.label(ajout);
            }
            egui::Frame::new()
                .fill(j.toile)
                .corner_radius(6)
                .inner_margin(6.)
                .show(ui, |ui| {
                    if let Err(erreur) =
                        self.vue.afficher(ui, &self.images[i], &self.dir, self.zoom)
                    {
                        ui.colored_label(j.erreur, erreur);
                    }
                });
            ui.horizontal(|ui| {
                ui.label(RichText::new(tr().mode_operatoire.agrandir).color(j.texte_second));
                ui.add(
                    egui::Slider::new(&mut self.zoom, 1.0..=6.)
                        .suffix("×")
                        .decimales(),
                );
            });
            if !p.resultat.is_empty() {
                ui.strong(match p.observation {
                    Observation::Reponse => t.resultat,
                    Observation::Erreur => t.erreur,
                    Observation::EnCours => t.attente,
                    Observation::Inconnue => t.inconnue,
                });
                ui.label(&p.resultat);
            }
            if !p.depannage.is_empty() {
                ui.collapsing(t.depannage, |ui| {
                    ui.label(&p.depannage);
                });
            }
            if self.sauvegarde.is_some()
                && (p.image.is_some() && p.observation == Observation::Reponse
                    || p.choix.iter().any(|ch| ch.image.is_some()))
            {
                self.controle.panneau(ui, &self.guide, e, |i| {
                    let rang = self.guide.etapes.iter().position(|e| e.id == i.id);
                    let lue = &self.images[rang.ok_or(Raison::Reference)?];
                    contenu(&self.dir, &self.guide, lue)
                });
            }
            ui.separator();
            if p.choix.is_empty() {
                if composants::bouton_principal(ui, None, t.suivante, true, Some("→"), None)
                    .clicked()
                    || avancer
                {
                    let etat = if self.controle.constat == Some(Constat::Correspond) {
                        EtatLu::Visuel
                    } else {
                        EtatLu::Manuel
                    };
                    decision = Some((etat, None));
                }
            } else {
                for (j, ch) in p.choix.iter().enumerate() {
                    if ui
                        .add(
                            egui::Button::new(&ch.libelle)
                                .fill(apparence::jetons().survol)
                                .min_size(Vec2::new(ui.available_width(), 30.)),
                        )
                        .clicked()
                    {
                        let etat = if self.controle.constat == Some(Constat::Autre(j)) {
                            EtatLu::Visuel
                        } else {
                            EtatLu::Manuel
                        };
                        decision = Some((etat, Some(j)));
                    }
                }
            }
            if p.facultative && ui.button(t.passer).clicked() {
                decision = Some((EtatLu::Passe, None));
            }
            if ui.button(t.inconnu).clicked() {
                decision = Some((EtatLu::Inconnu, None));
            }
        } else {
            ui.heading(t.fin);
            if ui.button(t.recommencer).clicked() {
                self.progression = Progression::nouvelle(&self.guide);
            }
        }
        if let Some((etat, choix)) = decision {
            self.progression.avancer(&self.guide, etat, choix);
            self.controle = Default::default();
            self.zoom = 1.;
            self.garder(c);
        }
        for p in self.progression.chemin.iter().rev().take(20) {
            if let Some(i) = self.guide.etapes.iter().position(|e| e.id == p.id) {
                let choix = p
                    .choix
                    .and_then(|j| self.guide.etapes[i].parcours.choix.get(j))
                    .map_or("", |ch| ch.libelle.as_str());
                ui.weak(format!(
                    "{} {} · {}  {choix}",
                    self.guide.terme,
                    i + 1,
                    p.etat.nom()
                ));
            }
        }
        true
    }
}

impl Dialogue {
    pub(super) fn ouvrir_lecture(&mut self) {
        let Some(v) = &self.atelier.version else {
            return;
        };
        let valide = self.version_prete();
        let Some(g) = (if valide {
            Some(v.guide.clone())
        } else {
            self.proposition()
        }) else {
            self.echec = Some(tr().mode_operatoire.revision_requise.into());
            return;
        };
        if let Some(e) = super::parcours::diagnostic(&g) {
            self.echec = Some(e);
            return;
        }
        let langue = self.atelier.langue.as_deref().unwrap_or("original");
        let Some(l) = g.lecture(Some(langue)) else {
            self.echec = Some(tr().lecture_guide.manque_traduction.into());
            return;
        };
        let dossier = v.dossier.clone();
        self.atelier.lecteur = Some(Lecteur::ouvrir(l.guide, l.images, dossier, valide));
    }
    pub(super) fn suivre_lecture(&mut self, ctx: &egui::Context, c: &Partage) -> bool {
        let Some(mut lecteur) = self.atelier.lecteur.take() else {
            return false;
        };
        if self.atelier.prive {
            return false;
        }
        let niveau = if lecteur.devant {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        };
        let continuer = ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("lecture-guide"),
            egui::ViewportBuilder::default()
                .with_title(tr().lecture_guide.lire)
                .with_window_level(niveau)
                .with_inner_size([440., 670.])
                .with_min_inner_size([300., 120.]),
            |ui, _| {
                egui::CentralPanel::default()
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| lecteur.panneau(ui, c))
                            .inner
                    })
                    .inner
            },
        );
        if continuer {
            self.atelier.lecteur = Some(lecteur);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::guide::{
        Capture, FORMAT, INTERNE, VERSION,
        parcours::{Choix, Reference},
    };
    fn notice() -> Guide {
        let mut g = Guide {
            format: FORMAT.into(),
            version: VERSION,
            id: "notice".into(),
            revision: "v1".into(),
            parent: None,
            date: String::new(),
            titre: "Test".into(),
            terme: "Étape".into(),
            fusion: None,
            approbation: None,
            etapes: ["a", "b", "c"]
                .into_iter()
                .map(|id| Instruction {
                    id: id.into(),
                    nom: "Application".into(),
                    legende: "Une consigne privée".into(),
                    source: INTERNE.into(),
                    capture: Capture::nouvelle(None, b"png", id.as_bytes()),
                    etat: Etat::ARevoir,
                    approbation: None,
                    masque_verifie: None,
                    conflit: false,
                    ajout: None,
                    zone: None,
                    parcours: Default::default(),
                })
                .collect(),
        };
        g.etapes[0].parcours.image = Some(Reference::de(&g.etapes[1]));
        g.etapes[0].parcours.observation = Observation::Reponse;
        g.etapes[1].parcours.facultative = true;
        g
    }
    /// 119.3 : la langue choisie est celle qu'on suit, texte et image.
    #[test]
    fn suivre_le_guide_dans_la_langue_choisie() {
        let mut b = super::super::langues::tests::Banc::nouveau("suivre");
        b.traduire(2, |_| {});
        b.dialogue.atelier.langue = Some("de".into());
        b.dialogue.ouvrir_lecture();
        let lecteur = b.dialogue.atelier.lecteur.as_ref().unwrap();
        let lues: Vec<_> = (lecteur.guide.etapes.iter())
            .map(|e| e.legende.as_str())
            .collect();
        assert_eq!(lues, ["Schritt 1", "Schritt 2", "Schritt 3"]);
        assert_eq!(lecteur.guide.terme, "Schritt");
    }
    fn image(c: u8) -> ImageRvba {
        ImageRvba::new(80, 60, vec![c; 80 * 60 * 4]).unwrap()
    }
    fn ouvrir(g: Guide, dir: &Path) -> Lecteur {
        let images = g.etapes.iter().map(ImageLue::de).collect();
        Lecteur::ouvrir(g, images, dir.to_owned(), true)
    }
    #[test]
    fn lecture_sans_permission_reprise_et_retour_sur_la_meme_version() {
        let dir = std::env::temp_dir().join(versions::identifiant());
        fs::create_dir(&dir).unwrap();
        let c = Partage::depuis(Ok(dir.join("configuration.json")));
        let mut g = notice();
        let mut l = ouvrir(g.clone(), &dir);
        assert!(l.controle.fenetres.is_empty() && l.controle.proposition.is_none());
        assert!(!l.progression.avancer(&g, EtatLu::Passe, None));
        assert!(l.progression.avancer(&g, EtatLu::Manuel, None));
        assert!(l.progression.avancer(&g, EtatLu::Passe, None));
        l.garder(&c);
        let b = fs::read_to_string(dir.join("progression.json")).unwrap();
        assert!(!b.contains("consigne") && !b.contains("Application") && !b.contains("png"));
        let mut suite = ouvrir(g.clone(), &dir);
        assert!(suite.pause && suite.progression == l.progression);
        suite.progression.revenir();
        assert_eq!(suite.progression.position(&g), Some(1));
        assert!(suite.progression.avancer(&g, EtatLu::Inconnu, None));
        assert!(suite.progression.etape.is_none());
        g.revision = "v2".into();
        let autre = ouvrir(g, &dir);
        assert!(autre.message.is_some() && autre.progression.chemin.is_empty());
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn seul_un_resultat_unique_et_final_peut_etre_reconnu() {
        let mut g = notice();
        let actuelle = image(255);
        let vue = (&actuelle, 1.);
        let connue = |c| {
            Ok(Contenu {
                image: image(c),
                coin: [0; 2],
                facteur: 1.,
                rayon: 0.,
                masquee: false,
                propre: false,
            })
        };
        assert_eq!(
            comparer(&g, &g.etapes[0], vue, |_| connue(255)),
            Constat::Correspond
        );
        assert_eq!(
            comparer(&g, &g.etapes[0], vue, |_| Err(Raison::Reference)),
            Constat::Impossible(Raison::Reference)
        );
        assert_eq!(
            comparer(&g, &g.etapes[0], vue, |_| connue(90)),
            Constat::Inconnu
        );
        g.etapes[0].parcours.observation = Observation::EnCours;
        assert_eq!(
            comparer(&g, &g.etapes[0], vue, |_| connue(255)),
            Constat::Impossible(Raison::Reference)
        );
        g.etapes[0].parcours.observation = Observation::Reponse;
        let alternative = Reference::de(&g.etapes[2]);
        g.etapes[0].parcours.choix.push(Choix {
            libelle: "Accès refusé".into(),
            vers: Some("c".into()),
            image: Some(alternative),
        });
        assert_eq!(
            comparer(&g, &g.etapes[0], vue, |_| connue(255)),
            Constat::Inconnu
        );
        assert_eq!(
            comparer(&g, &g.etapes[0], vue, |e| connue(if e.id == "b" {
                90
            } else {
                255
            })),
            Constat::Autre(0)
        );
        let mut p = Progression::nouvelle(&g);
        assert!(!p.avancer(&g, EtatLu::Manuel, None));
        assert!(p.avancer(&g, EtatLu::Visuel, Some(0)));
        assert_eq!(p.position(&g), Some(2));
        assert_eq!(p.chemin.len(), 1);
    }
}
