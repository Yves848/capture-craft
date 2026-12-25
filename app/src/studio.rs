//! Atelier privé. La vue ne reçoit jamais les pixels antérieurs à un masque.
//! Une sortie est reconstruite depuis les ressources actuellement vérifiées.
#[path = "../../commun/studio.rs"]
pub(crate) mod disque;
mod edition;
mod essais;
mod essais_modeles;
mod essais_sources;
mod fichiers;
mod modeles;
mod rangement;
mod toile;
use crate::{
    apparence,
    appli::partage,
    configuration::Partage,
    dialogues::{self, Demande, Dialogue, Place},
    formulaire::Decimales,
    langue::tr,
};
use ccraft_coeur::{
    Couleur, Document, ImageRvba, OrigineChargee, RectPx, mesures::identifiant, studio::*,
};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};
type Tuiles = Vec<(Rect, egui::TextureHandle)>;
type Resultat<T> = Result<T, Incident>;
pub fn incident(e: Incident) -> &'static str {
    let t = &tr().studio;
    match e {
        Incident::Format => t.invalide,
        Incident::Source => t.source,
        Incident::Changement => t.change,
        Incident::Protection => t.protection,
        Incident::Ressource => t.ressource,
        Incident::Traduction => t.traduction,
        Incident::Langue => t.langue_erreur,
        Incident::Police => t.police,
        Incident::Cible => t.cible,
        Incident::Debordement => t.debordement,
        Incident::Illisible => t.illisible,
        Incident::Coupe => t.coupe,
        Incident::Collision => t.collision,
        Incident::Relecture => t.relecture,
        Incident::Destination => t.destination,
        Incident::Vide => t.vide,
        Incident::Interrompu => t.arrete,
    }
}
fn nom(n: Nature) -> &'static str {
    let t = &tr().studio;
    match n {
        Nature::Capture => t.capture,
        Nature::Logo => t.logo,
        Nature::Titre => t.texte,
        Nature::Legende => t.legende,
        Nature::Description => t.description,
        Nature::Forme => t.forme,
        Nature::Detail(_) => t.detail,
    }
}
fn etat(e: Etat) -> &'static str {
    let t = &tr().studio;
    match e {
        Etat::Pret => t.pret,
        Etat::ARevoir => t.relecture,
        Etat::Inchange => t.inchange,
        Etat::Ecrit => t.ecrit,
        Etat::Echec => t.echec,
    }
}
fn bouton(ui: &mut egui::Ui, texte: &str, permis: bool) -> bool {
    ui.add_enabled(permis, egui::Button::new(texte)).clicked()
}
fn couleur(ui: &mut egui::Ui, c: &mut Couleur) {
    let mut rgba = [c.r, c.v, c.b, c.a];
    if ui.color_edit_button_srgba_unmultiplied(&mut rgba).changed() {
        let [r, v, b, a] = rgba;
        *c = Couleur { r, v, b, a }
    }
}
#[derive(Clone, Copy)]
enum Fichier {
    Ouvrir,
    Sauver,
    Modele,
    Ajouter(Usage),
    Remplacer(Id),
    Localiser(Id),
    Palette,
    Sortie,
    Ressources,
}
#[derive(PartialEq, Eq, Clone, Copy)]
enum Panneau {
    Page,
    Element,
    Charte,
}
struct Vue {
    tuiles: Tuiles,
    alertes: Vec<(Id, Incident)>,
    valide: bool,
}
struct Proposition {
    cle: Cle,
    id: Id,
    corps: u32,
    /// La disposition où le texte tient, quand ce n'est pas celle de la page, et les places
    /// qu'elle donne dans ce visuel.
    disposition: Option<Disposition>,
    places: Vec<(Id, RectPx)>,
    tuiles: Tuiles,
}
type Miniatures = std::collections::BTreeMap<Cle, egui::TextureHandle>;
/// Une composition du même projet, lue sur le disque : sa charte se reprend ou se compare.
struct Parente {
    chemin: PathBuf,
    racine: PathBuf,
    composition: Composition,
}
struct Export {
    lecture: mpsc::Receiver<(Vec<Sortie>, Miniatures)>,
    annuler: Arc<std::sync::atomic::AtomicBool>,
}
pub struct Atelier {
    projet: Projet,
    images: Images,
    racine: PathBuf,
    prive: bool,
    modifie: bool,
    fermer: bool,
    /// La fermeture de la fenêtre a été demandée une fois, et attend.
    retenue: bool,
    /// La capture de l'éditeur doit être enregistrée avant d'être liée.
    attendue: bool,
    page: usize,
    format: usize,
    langue: usize,
    code: String,
    selection: BTreeSet<Id>,
    panneau: Panneau,
    zoom: f32,
    taille_reelle: bool,
    local: bool,
    guide: bool,
    liens: bool,
    aimant: bool,
    avis: Option<&'static str>,
    dialogue: Option<Dialogue<Fichier>>,
    apercu: Option<Vue>,
    essai: Option<Proposition>,
    lot: Option<Vec<Sortie>>,
    miniatures: Miniatures,
    choix: BTreeSet<Cle>,
    partiel: bool,
    export: Option<Export>,
    accord: bool,
    dernier: Instant,
    signatures: Vec<(PathBuf, Option<crate::bibliotheque::Signature>)>,
    debut: Option<Composition>,
    deplacement: Option<Pos2>,
    recherches: Vec<fichiers::Recherche>,
    /// La bibliothèque, qui connaît les compositions enregistrées.
    bibliotheque: Option<PathBuf>,
    /// Le fichier de cette composition, qui n'est pas une autre.
    fichier: Option<PathBuf>,
    /// Les compositions du projet, relues quand il change ou après un enregistrement.
    parentes: Option<(String, Vec<Parente>)>,
    /// Les modèles du projet, et celui qu'on modifie.
    modeles: modeles::Modeles,
    /// Le prochain tracé sur la capture donne la cible de l'agrandissement choisi.
    viser: bool,
    visee: Option<toile::Visee>,
}
impl Atelier {
    fn vide(c: &Partage, prive: bool) -> Self {
        let mut projet = Projet::default();
        projet.actuel.langues = vec![crate::langue::courante().code().to_owned()];
        if let Some(n) = c.projet() {
            projet.actuel.projet = projet_du_studio(&n);
        }
        Self {
            projet,
            images: Images::new(),
            racine: PathBuf::new(),
            prive: prive || c.profils().confidentiel(),
            modifie: false,
            fermer: false,
            retenue: false,
            attendue: false,
            page: 0,
            format: 0,
            langue: 0,
            code: String::new(),
            selection: BTreeSet::new(),
            panneau: Panneau::Page,
            zoom: 1.,
            taille_reelle: false,
            local: false,
            guide: true,
            liens: true,
            aimant: true,
            avis: None,
            dialogue: None,
            apercu: None,
            essai: None,
            lot: None,
            miniatures: Miniatures::new(),
            choix: BTreeSet::new(),
            partiel: false,
            export: None,
            accord: false,
            dernier: Instant::now(),
            signatures: vec![],
            debut: None,
            deplacement: None,
            recherches: vec![],
            bibliotheque: (!cfg!(test))
                .then(crate::bibliotheque::Bibliotheque::du_systeme)
                .and_then(|b| Some(b.ok()?.racine().to_owned())),
            fichier: None,
            parentes: None,
            modeles: modeles::Modeles::default(),
            viser: false,
            visee: None,
        }
    }
    /// La capture de l'éditeur, liée à son fichier `f` : son document, ou le PNG dont elle vient
    /// quand rien ne lui a été ajouté. Sans fichier qui la porte telle qu'elle est, elle reste en
    /// mémoire, et la composition ne s'enregistre pas.
    pub fn editeur(
        d: &Document,
        o: &OrigineChargee,
        f: Option<&Path>,
        c: &Partage,
        prive: bool,
    ) -> Resultat<Self> {
        let mut a = Self::vide(c, prive);
        let mut source = Source::document(d, o)?;
        let mut fichier = PathBuf::new();
        let f = f.map(|f| f.canonicalize().unwrap_or_else(|_| f.to_owned()));
        if let Some(f) = f {
            if f.extension().is_none_or(|e| !e.eq_ignore_ascii_case("png")) {
                fichier = f;
            } else if *d == Document::de_l_origine(d.origine.clone())
                && let Ok(s) = disque::charger(&f)
                && s.empreinte == d.origine.sha256
            {
                // Le PNG tel qu'on le voit : la composition le vérifiera par ses octets.
                (fichier, source) = (f, s);
            }
        }
        a.ajouter(fichier, source, Usage::Capture);
        a.signatures = a.dates();
        Ok(a)
    }
    pub fn bibliotheque(choix: &[PathBuf], c: &Partage) -> Resultat<Self> {
        if choix.is_empty() || choix.len() > 128 {
            return Err(Incident::Format);
        }
        let mut a = Self::vide(c, false);
        for f in choix {
            let chemin = crate::bibliotheque::document_de_l_image(f).unwrap_or_else(|| f.clone());
            a.ajouter(chemin.clone(), disque::charger(&chemin)?, Usage::Capture);
        }
        a.signatures = a.dates();
        Ok(a)
    }
    fn ajouter(&mut self, chemin: PathBuf, s: Source, usage: Usage) {
        let p = &mut self.projet.actuel;
        let id = p.numero();
        p.ressources.push(Ressource {
            id,
            chemin,
            usage,
            empreinte: s.empreinte.clone(),
            langue: None,
        });
        self.images.insert(id, Arc::new(s));
        if usage == Usage::Papier {
            p.charte.fond = Fond::Image(id);
            self.panneau = Panneau::Charte;
            return;
        }
        if usage == Usage::Logo {
            p.charte.logos.push(id);
        }
        let nature = if usage == Usage::Logo {
            Nature::Logo
        } else {
            Nature::Capture
        };
        let b = p.ajouter(
            self.page,
            nature,
            Some(Contenu {
                ressource: Some(id),
                confirme: true,
                ..Default::default()
            }),
        );
        self.selection = BTreeSet::from([b]);
    }
    pub fn modifie(&self) -> bool {
        self.modifie
    }
    /// La fermeture demandée attend toujours qu'on décide de cette composition.
    pub fn retenu(&self) -> bool {
        self.modifie && self.retenue
    }
    /// La fenêtre va se fermer. Une composition modifiée la retient une fois, et dit pourquoi :
    /// la redemander l'abandonne. Rend vrai si elle la retient.
    pub fn retenir(&mut self) -> bool {
        if !self.modifie || self.retenue {
            return false;
        }
        self.retenue = true;
        self.dire(tr().studio.a_la_fermeture);
        true
    }
    /// Une autre capture attend que cette composition modifiée soit fermée.
    pub fn faire_attendre(&mut self) {
        self.dire(tr().studio.autre_capture);
    }
    fn dire(&mut self, avis: &'static str) {
        self.fermer = true;
        self.lot = None;
        self.avis = Some(avis);
    }
    /// Une capture sans fichier : la composition ne peut pas la lier.
    pub fn en_memoire(&self) -> bool {
        let s = &self.projet.actuel;
        s.ressources.iter().any(|r| r.chemin.as_os_str().is_empty())
    }
    /// L'éditeur doit enregistrer la capture, puis la lier ([`Self::lier_la_source`]).
    pub fn attend_sa_source(&self) -> bool {
        self.attendue
    }
    pub fn demander_sa_source(&mut self) {
        self.attendue = true;
    }
    /// Lie la capture en mémoire au fichier où elle vient de s'enregistrer, `None` si elle ne l'a
    /// pas été. Le fichier doit la porter telle qu'on la voit ici. Les états qu'on peut annuler
    /// la lient aussi : le projet les garde.
    pub fn lier_la_source(&mut self, fichier: Option<&Path>) {
        self.attendue = false;
        let lue = fichier.and_then(|f| {
            let f = f.canonicalize().ok()?;
            let s = disque::charger(&f).ok()?;
            Some((f, s))
        });
        let mut liee = false;
        if let Some((f, s)) = lue {
            let p = &mut self.projet;
            let etats = p.passe.iter_mut().chain(&mut p.futur);
            for r in etats
                .chain([&mut p.actuel])
                .flat_map(|c| &mut c.ressources)
                .filter(|r| r.chemin.as_os_str().is_empty())
            {
                let vue = self.images.get(&r.id);
                if vue.is_some_and(|v| v.image == s.image && v.masques == s.masques) {
                    r.chemin.clone_from(&f);
                    r.empreinte.clone_from(&s.empreinte);
                    liee = true;
                }
            }
        }
        if liee {
            self.actualiser();
        }
        self.avis = Some(match liee {
            true => tr().studio.source_liee,
            false => tr().studio.source_non_enregistree,
        });
    }
    #[cfg(test)]
    pub fn changer_pour_l_essai(&mut self) {
        self.projet.actuel.charte.marge += 1;
        self.modifie = true;
    }
    /// Relit les sources liées, comme à la réouverture de la composition.
    #[cfg(test)]
    pub fn relire_pour_l_essai(&mut self) -> Resultat<()> {
        self.actualiser();
        let s = &self.projet.actuel;
        (s.ressources.iter()).try_for_each(|r| s.assurer(r.id, &self.images).map(drop))
    }
    fn cle(&self) -> Cle {
        let s = &self.projet.actuel;
        Cle {
            page: s.pages[self.page].id,
            format: s.formats[self.format].nom.clone(),
            langue: s.langues[self.langue].clone(),
        }
    }
    fn choisir(&mut self, k: &Cle) {
        let s = &self.projet.actuel;
        self.page = s
            .pages
            .iter()
            .position(|p| p.id == k.page)
            .unwrap_or_default();
        self.format = s
            .formats
            .iter()
            .position(|f| f.nom == k.format)
            .unwrap_or_default();
        self.langue = s
            .langues
            .iter()
            .position(|l| l == &k.langue)
            .unwrap_or_default();
        self.selection.clear();
        self.invalider();
    }
    fn invalider(&mut self) {
        self.apercu = None;
        self.miniatures.clear();
        self.essai = None;
        self.accord = false;
        let s = &self.projet.actuel;
        self.page = self.page.min(s.pages.len() - 1);
        self.format = self.format.min(s.formats.len() - 1);
        self.langue = self.langue.min(s.langues.len() - 1);
        self.selection.retain(|id| {
            s.pages[self.page]
                .blocs
                .iter()
                .chain(&s.communs)
                .any(|b| b.id == *id)
        });
    }
    fn preparer(&mut self, ui: &egui::Ui) {
        if self.apercu.is_some() {
            return;
        }
        let k = self.cle();
        self.apercu = Some(match self.projet.actuel.rendre(&k, &self.images) {
            Ok(r) => Vue {
                tuiles: partage::charger(ui.ctx(), &r.image),
                alertes: r.alertes,
                valide: r.valide,
            },
            Err(e) => Vue {
                tuiles: vec![],
                alertes: vec![(0, e)],
                valide: false,
            },
        });
    }
    /// Ce qui ne va pas, et où : le fond ou l'élément, et son fichier quand c'est lui qui manque.
    fn nommer(&self, id: Id, e: Incident) -> String {
        let s = &self.projet.actuel;
        let en_cause = |r: &Id| s.assurer(*r, &self.images).err() == Some(e);
        let fond = match s.charte.fond {
            Fond::Image(r) if id == 0 => Some(r).filter(en_cause),
            _ => None,
        };
        let mut blocs = s.pages[self.page].blocs.iter().chain(&s.communs);
        let bloc = blocs.find(|b| b.id == id);
        let langue = &s.langues[self.langue];
        let source = fond.or_else(|| bloc?.contenu(langue)?.ressource.filter(en_cause));
        let fichier = source.and_then(|r| {
            let r = s.ressources.iter().find(|x| x.id == r)?;
            Some(r.chemin.file_name()?.to_string_lossy().into_owned())
        });
        let element = bloc.map(|b| format!("{} #{id}", nom(b.nature)));
        let qui = fond.map(|_| tr().studio.fond.to_owned()).or(element);
        let mots: Vec<_> = [qui, fichier].into_iter().flatten().collect();
        let mots = mots.iter().map(String::as_str).chain([incident(e)]);
        mots.collect::<Vec<_>>().join(" · ")
    }
    fn erreur(&mut self, e: Incident) {
        self.avis = Some(incident(e))
    }
    fn entete(&mut self, ui: &mut egui::Ui) -> bool {
        let t = &tr().studio;
        let mut ouvert = true;
        ui.horizontal_wrapped(|ui| {
            ui.heading(t.titre);
            if bouton(ui, t.ouvrir, !self.modifie || self.fermer) {
                self.demander(Fichier::Ouvrir)
            }
            if bouton(ui, t.sauver, !self.prive) {
                self.demander(Fichier::Sauver)
            }
            let annuler = ui
                .add_enabled(!self.projet.passe.is_empty(), egui::Button::new("↶"))
                .on_hover_text(t.annuler)
                .clicked();
            let retablir = ui
                .add_enabled(!self.projet.futur.is_empty(), egui::Button::new("↷"))
                .on_hover_text(t.retablir)
                .clicked();
            let commande = |maj| {
                !ui.ctx().egui_wants_keyboard_input()
                    && ui.input(|s| {
                        s.modifiers.command
                            && s.modifiers.shift == maj
                            && s.key_pressed(egui::Key::Z)
                    })
            };
            if annuler || retablir || commande(false) || commande(true) {
                if annuler || commande(false) {
                    self.projet.annuler()
                } else {
                    self.projet.retablir()
                }
                self.actualiser();
                self.modifie = true;
            }
            if ui
                .button(if self.taille_reelle {
                    t.adapter
                } else {
                    t.taille
                })
                .clicked()
            {
                self.taille_reelle = !self.taille_reelle;
            }
            if !self.taille_reelle {
                ui.add(
                    egui::Slider::new(&mut self.zoom, 0.5..=4.)
                        .logarithmic(true)
                        .suffix("×")
                        .decimales(),
                );
            }
            ui.checkbox(&mut self.guide, t.guide);
            if ui
                .button(if self.fermer { t.fermer } else { t.sortir })
                .clicked()
            {
                if self.modifie && !self.fermer {
                    self.fermer = true;
                } else {
                    ouvert = false
                }
            }
        });
        ouvert
    }
    fn navigation(&mut self, ui: &mut egui::Ui) {
        let t = &tr().studio;
        ui.horizontal_wrapped(|ui| {
            let p = &self.projet.actuel;
            for (i, f) in p.formats.iter().enumerate() {
                ui.selectable_value(
                    &mut self.format,
                    i,
                    format!("{}  {} × {}", f.nom, f.largeur, f.hauteur),
                );
            }
            ui.separator();
            for (i, l) in p.langues.iter().enumerate() {
                ui.selectable_value(&mut self.langue, i, l);
            }
            ui.separator();
            for (i, _) in p.pages.iter().enumerate() {
                ui.selectable_value(&mut self.page, i, format!("{} {}", t.page, i + 1));
            }
        });
    }
    pub fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage) -> bool {
        let t = &tr().studio;
        self.prive |= c.profils().confidentiel();
        self.suivre(ui, c);
        self.suivre_les_modeles();
        if self.export.is_some() || self.lot.is_some() {
            self.montrer_lot(ui, c);
            return true;
        }
        if !self.entete(ui) {
            return false;
        }
        let k = self.cle();
        self.navigation(ui);
        if k != self.cle() {
            self.invalider()
        }
        ui.separator();
        self.preparer(ui);
        let avant = self.projet.actuel.clone();
        let h = (ui.available_height() - 84.).max(100.);
        let l = ui.available_width();
        let panneau = (l * 0.28).clamp(242., 348.);
        let place = Vec2::new((l - panneau - 18.).max(98.), h);
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(place, egui::Layout::top_down(egui::Align::Min), |ui| {
                self.dessiner(ui, place)
            });
            ui.allocate_ui_with_layout(
                Vec2::new(panneau, h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(panneau);
                    ui.horizontal_wrapped(|ui| {
                        for (p, n) in [
                            (Panneau::Page, t.plan),
                            (Panneau::Element, t.calques),
                            (Panneau::Charte, t.charte),
                        ] {
                            ui.selectable_value(&mut self.panneau, p, n);
                        }
                    });
                    ui.separator();
                    egui::ScrollArea::vertical()
                        .id_salt(("studio-panneau", self.panneau as u8))
                        .auto_shrink([false, false])
                        .max_height(ui.available_height())
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            match self.panneau {
                                Panneau::Page => self.page_ui(ui),
                                Panneau::Element => self.element_ui(ui),
                                Panneau::Charte => self.charte(ui),
                            }
                        });
                },
            );
        });
        ui.separator();
        let mut accepter = false;
        let mut lot = false;
        ui.horizontal_wrapped(|ui| {
            if let Some(e) = &self.essai {
                let mut titre = vec![t.correction.to_owned()];
                titre.extend(
                    e.disposition
                        .map(|d| edition::nom_de_la_disposition(d).to_owned()),
                );
                titre.push(format!("{} px", e.corps));
                ui.strong(titre.join(" · "));
                if ui.button(t.accepter).clicked()
                    && let Some(p) = self.essai.take()
                {
                    let s = &mut self.projet.actuel;
                    s.placer(&p.cle, &p.places, true);
                    s.corriger(&p.cle, p.id).corps = Some(p.corps);
                }
                if ui.button(t.rejeter).clicked() {
                    self.essai = None
                }
            } else if let Some(v) = &self.apercu {
                let alerte = v
                    .alertes
                    .iter()
                    .any(|(_, e)| matches!(e, Incident::Coupe | Incident::Collision));
                let possible = v
                    .alertes
                    .iter()
                    .all(|(_, e)| matches!(e, Incident::Coupe | Incident::Collision));
                if alerte && !v.valide {
                    ui.checkbox(&mut self.accord, t.accorder);
                }
                if crate::composants::bouton_principal(
                    ui,
                    None,
                    if v.valide { t.valide } else { t.conserver },
                    !v.valide && possible && (!alerte || self.accord),
                    None,
                    None,
                )
                .clicked()
                {
                    accepter = true
                }
                if ui.button(t.lot).clicked() {
                    lot = true
                }
                if let Some((id, e)) = v.alertes.first()
                    && !v.valide
                {
                    ui.label(self.nommer(*id, *e));
                }
            }
        });
        if accepter {
            let r = self
                .projet
                .actuel
                .approuver(&self.cle(), &self.images, self.accord);
            if let Err(e) = r {
                self.erreur(e)
            }
        }
        if self.projet.actuel != avant {
            if !self.projet.actuel.valide() {
                self.projet.actuel = avant;
                self.erreur(Incident::Format);
            } else {
                self.debut.get_or_insert(avant);
                self.modifie = true;
                self.fermer = false;
                self.retenue = false;
                self.invalider();
                ui.ctx().request_repaint();
            }
        }
        if !ui.input(|s| s.pointer.primary_down())
            && let Some(ancien) = self.debut.take()
        {
            let nouveau = std::mem::replace(&mut self.projet.actuel, ancien);
            self.projet.modifier(nouveau);
        }
        if lot {
            self.choix = self.projet.actuel.cles().into_iter().collect();
            self.lancer(None, c, ui);
        }
        ui.horizontal_wrapped(|ui| {
            let en_memoire = !self.prive && self.en_memoire();
            if let Some(avis) = self.avis {
                ui.label(avis);
            } else if self.prive {
                ui.weak(t.prive);
            } else if en_memoire {
                ui.label(t.non_enregistre);
            } else {
                ui.weak(t.references);
            }
            let libre = !self.attendue && self.dialogue.is_none();
            if en_memoire && bouton(ui, t.enregistrer_la_source, libre) {
                self.demander_sa_source();
            }
        });
        true
    }
}
