//! Exporter un mode opératoire — issue #67, ADR 0051 : les captures choisies dans la
//! bibliothèque, ordonnées et légendées, sortent en un dossier neuf, le texte en Markdown et
//! l'image de chaque étape à côté. Le cœur écrit le texte et nomme les images
//! ([`ccraft_coeur::mode_operatoire`]) ; ce module rend les images, écrit le dossier, et
//! tient le dialogue où l'on ordonne et légende les étapes.
//!
//! Les pannes silencieuses gardées ici, chacune par un essai :
//!
//! - **ce qui sort est aplati** (spécification, § 5.2) : chaque image est celle que montre la
//!   bibliothèque, rendue de son document par [`bibliotheque::png_a_exporter`] — jamais
//!   l'image d'origine, que ses masques ne couvrent pas ;
//! - **rien n'est remplacé, rien n'est à moitié écrit** : le dossier prend un nom libre, et
//!   s'écrit d'abord sous un nom provisoire, renommé une fois complet. Un export interrompu
//!   ne laisse pas un mode opératoire plausible, une étape en moins ;
//! - **les légendes tapées ne se perdent pas** : ni Échap ni un clic à côté ne ferment le
//!   dialogue, et un échec le laisse ouvert, avec ce qu'on y a écrit.

mod actualiser;
mod corriger;
mod illustrations;
mod langues;
mod lecture;
mod markdown;
mod numeros;
mod parcours;
mod placement;
mod procedure;
mod restants;
mod retenue;
mod revision;
mod verification;
mod versions;
use crate::{bibliotheque::Inventaire, configuration::Partage};
use ccraft_coeur::guide::Etat;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use ccraft_coeur::{TEXTE_DU_MODE_OPERATOIRE, mode_operatoire, nom_du_dossier};
use eframe::egui::{self, Color32, CornerRadius, Id, Pos2, Rect, RichText, Sense, Stroke, Vec2};

use crate::apercus::{Apercu, Apercus};
use crate::apparence;
use crate::bibliotheque::{self, Entree, Fiche};
use crate::composants::{self, Reponse};
use crate::configuration::Tampon;
use crate::disque;
use crate::icones::Icone;
use crate::langue::tr;
use crate::textes;

/// Une étape du mode opératoire : sa capture, ce qui la nomme dans le dialogue, et sa légende.
#[derive(Clone, Debug)]
pub struct Etape {
    id: String,
    parcours: ccraft_coeur::guide::parcours::Parcours,
    suivi: Option<versions::Suivi>,
    variante: Option<crate::actualisation::Prise>,
    /// Les images propres à une langue, par code.
    ecrans: std::collections::BTreeMap<String, versions::Propre>,
    pub fiche: Fiche,
    /// `Safari · 19 nov. · 14:02` : de quoi la reconnaître sans l'ouvrir.
    pub nom: String,
    pub legende: String,
}

/// Ce que le dialogue demande à la bibliothèque qui le porte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Issue {
    Relire,
    Exemple,
    /// Fermer, sans rien exporter.
    Annuler,
    /// Demander où, puis exporter : [`Dialogue::lancer`].
    Exporter,
}

/// Le dialogue de l'export : le titre, les étapes dans leur ordre, l'export en cours, et le
/// dernier échec.
pub struct Dialogue {
    pub titre: String,
    /// Le titre dans les autres langues (#307).
    titres: std::collections::BTreeMap<String, ccraft_coeur::guide::langues::TitreTraduit>,
    pub etapes: Vec<Etape>,
    atelier: versions::Atelier,
    travail: Option<Receiver<Result<PathBuf, String>>>,
    echec: Option<String>,
    retenue: retenue::Retenue,
}

/// Une liste qui défile dans `hauteur` ; sans hauteur à elle, elle suit la fenêtre qui la porte.
fn defiler(ui: &mut egui::Ui, hauteur: Option<f32>, contenu: impl FnOnce(&mut egui::Ui)) {
    let Some(hauteur) = hauteur else {
        return contenu(ui);
    };
    egui::ScrollArea::vertical()
        .id_salt("etapes")
        .max_height(hauteur)
        .auto_shrink([false, true])
        .show(ui, contenu);
}

impl Dialogue {
    pub fn new(etapes: Vec<Etape>) -> Dialogue {
        let mut dialogue = Dialogue {
            titre: String::new(),
            titres: Default::default(),
            etapes,
            atelier: Default::default(),
            travail: None,
            echec: None,
            retenue: Default::default(),
        };
        dialogue.noter_ce_qui_est_garde();
        dialogue
    }

    /// Un export tourne : on ne ferme pas, on ne relance pas.
    pub fn en_cours(&self) -> bool {
        self.travail.is_some() || self.atelier.enregistrement.is_some()
    }

    /// Rien ne se change : une écriture tourne, ou la question attend sa réponse.
    fn fige(&self) -> bool {
        self.en_cours() || self.fermeture_en_question()
    }

    pub fn monter(&mut self, rang: usize) {
        if rang > 0 && rang < self.etapes.len() {
            self.etapes.swap(rang - 1, rang);
            self.renumeroter();
        }
    }

    pub fn descendre(&mut self, rang: usize) {
        if rang + 1 < self.etapes.len() {
            self.etapes.swap(rang, rang + 1);
            self.renumeroter();
        }
    }

    fn inserer(&mut self, rang: usize, etape: Etape) {
        self.etapes.insert(rang, etape);
        self.renumeroter();
    }

    pub fn retirer(&mut self, rang: usize) {
        if rang < self.etapes.len() {
            self.etapes.remove(rang);
            self.renumeroter();
        }
    }

    /// Le titre tapé, ou celui par défaut.
    fn titre_ou_defaut(&self) -> String {
        let titre = self.titre.trim();
        if titre.is_empty() {
            tr().mode_operatoire.titre_par_defaut.to_owned()
        } else {
            titre.to_owned()
        }
    }

    /// Lance l'export dans `parent`, hors du fil de l'interface : rendre une dizaine de
    /// captures Retina et les encoder prend des secondes. `hote`, la fenêtre à réveiller
    /// quand c'est fait.
    pub fn lancer(
        &mut self,
        parent: PathBuf,
        configuration: crate::configuration::Partage,
        ctx: &egui::Context,
        hote: egui::ViewportId,
    ) {
        if self.en_cours() || !self.export_pret() {
            return;
        }
        let titre = self.titre_ou_defaut();
        let langue = self.atelier.langue.clone();
        let approuve = self
            .atelier
            .version
            .as_ref()
            .map(|v| (v.guide.clone(), self.etapes.clone()));
        let etapes: Vec<(Entree, String)> = self
            .etapes
            .iter()
            .map(|e| (e.fiche.entree(), e.legende.clone()))
            .collect();
        let (envoi, recu) = mpsc::channel();
        let ctx = ctx.clone();
        let lance = std::thread::Builder::new()
            .name("export-du-mode-operatoire".into())
            .spawn(move || {
                let tampon = configuration.tampon(ccraft_coeur::SortieDeLImage::Enregistrement);
                let resultat = if let Some((guide, etapes)) = approuve {
                    versions::images_validees(&etapes, &configuration).and_then(|images| {
                        if !markdown::intact(&guide) {
                            return Err(tr().mode_operatoire.texte_change.into());
                        }
                        let lecture = guide
                            .lecture(langue.as_deref())
                            .ok_or(tr().lecture_guide.manque_traduction)?;
                        let ordre = (lecture.images.iter())
                            .map(|i| images.get(&i.dossier).map(Vec::as_slice))
                            .collect::<Option<Vec<_>>>()
                            .ok_or(tr().mode_operatoire.guide_invalide)?;
                        let nom = match langue.as_deref() {
                            Some(code @ ("fr" | "en" | "de")) => format!("guide-{code}"),
                            _ => titre,
                        };
                        ecrire_guide(&parent, &nom, lecture.plan, &ordre)
                    })
                } else {
                    exporter_controle(&parent, &titre, &etapes, &tampon, Some(&configuration))
                };
                let _ = envoi.send(resultat);
                ctx.request_repaint_of(hote);
            });
        match lance {
            Ok(_) => {
                self.echec = None;
                self.travail = Some(recu);
            }
            Err(e) => self.echec = Some((tr().mode_operatoire.echec)(&e.to_string())),
        }
    }

    /// Ce que l'export a rendu, une fois fini : le dossier écrit, ou pourquoi il ne l'est
    /// pas. Un échec reste aussi dans le dialogue, qui reste ouvert.
    pub fn recevoir(&mut self) -> Option<Result<PathBuf, String>> {
        let travail = self.travail.as_ref()?;
        let resultat = match travail.try_recv() {
            Ok(resultat) => resultat,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err(tr().mode_operatoire.interrompu.to_owned()),
        };
        self.travail = None;
        if let Err(e) = &resultat {
            self.rester();
            self.echec = Some((tr().mode_operatoire.echec)(e));
        }
        Some(resultat)
    }

    /// Les fenêtres qui s'ouvrent par-dessus le dialogue. Vrai quand l'une d'elles est là.
    fn suivre_ce_qui_couvre(
        &mut self,
        ctx: &egui::Context,
        inventaire: &Inventaire,
        configuration: &Partage,
    ) -> bool {
        if self.suivre_illustrations(ctx, configuration) {
            return true;
        }
        if self.suivre_lecture(ctx, configuration) {
            return true;
        }
        if self.suivre_parcours(ctx, inventaire, configuration) {
            return true;
        }
        if self.suivre_correction(ctx, configuration) {
            return true;
        }
        if self.suivre_procedure(ctx, inventaire, configuration) {
            return true;
        }
        if self.suivre_actualisation(ctx, configuration) {
            return true;
        }
        if let Some(v) = &mut self.atelier.examen {
            egui::Modal::new(Id::unique("examen-du-guide")).show(ctx, |ui| {
                ui.set_min_size(ctx.content_rect().size() * 0.9);
                if !v.afficher(ui, configuration) {
                    self.atelier.fermer_examen = true;
                }
            });
            if self.atelier.fermer_examen {
                self.atelier.examen = None;
                self.atelier.fermer_examen = false;
            }
            return true;
        }
        false
    }

    /// Dessine le dialogue. Rend l'issue choisie, une fois.
    pub fn afficher(
        &mut self,
        ctx: &egui::Context,
        apercus: &mut Apercus,
        inventaire: &Inventaire,
        configuration: &Partage,
    ) -> Option<Issue> {
        self.suivre_version(inventaire, configuration);
        if !self.fermeture_en_question()
            && self.suivre_ce_qui_couvre(ctx, inventaire, configuration)
        {
            return None;
        }
        let j = apparence::jetons();
        let m = apparence::mesures();
        let t = &tr().mode_operatoire;
        let largeur = (ctx.content_rect().width() - 72.).clamp(340., 840.);
        // Le titre et les boutons du bas ne sortent jamais de l'écran : ce qui est entre les deux
        // défile quand il n'y tient pas. Les boutons prennent la hauteur mesurée à la passe
        // d'avant, qu'un échec allonge.
        let hauteur = (ctx.content_rect().height() - 64. - self.atelier.pied).max(160.);
        let mut issue = None;
        let cadre = egui::Frame::new()
            .fill(j.fenetre)
            .stroke(Stroke::new(1.0, j.filet))
            .corner_radius(CornerRadius::same(m.arrondi_fenetre))
            .shadow(apparence::ombre_de_fenetre(m))
            .inner_margin(egui::Margin::same(20));
        // Ni Échap ni un clic à côté ne le ferment : les légendes tapées se perdraient.
        let fenetre = egui::Modal::new(Id::unique("dialogue-du-mode-operatoire"))
            .frame(cadre)
            .backdrop_color(Color32::from_black_alpha(composants::VOILE_D_UN_DIALOGUE))
            .show(ctx, |ui| {
                ui.set_width(largeur);
                let mut geste: Option<(usize, i8)> = None;
                egui::ScrollArea::vertical()
                    .id_salt("guide-et-ses-etapes")
                    .auto_shrink([false, true])
                    .max_height(hauteur)
                    .show(ui, |ui| {
                        let haut = ui.cursor().top();
                        let en_cours = self.fige();
                        ui.label(
                            RichText::new(
                                if self.atelier.version.is_some() || self.etapes.is_empty() {
                                    t.guides
                                } else {
                                    t.titre_du_dialogue
                                },
                            )
                            .font(apparence::gras(m.titre))
                            .color(j.texte),
                        );
                        ui.add_space(6.0);
                        if self.atelier.version.is_none() && !self.etapes.is_empty() {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(t.explication).color(j.texte_second),
                                )
                                .wrap(),
                            );
                        }
                        ui.add_enabled_ui(!en_cours, |ui| {
                            self.commandes_guide(ui, configuration, inventaire);
                            if !self.etapes.is_empty()
                                && !configuration.profils().confidentiel()
                                && ui.button(tr().relecture.titre).clicked()
                            {
                                issue = Some(Issue::Relire);
                            }
                            if !self.etapes.is_empty()
                                && !configuration.profils().confidentiel()
                                && ui.button(tr().exemple.titre).clicked()
                            {
                                issue = Some(Issue::Exemple);
                            }
                        });
                        let en_cours = self.fige();
                        ui.add_space(14.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(t.titre).color(j.texte));
                            ui.add_enabled(
                                !en_cours,
                                egui::TextEdit::singleline(&mut self.titre)
                                    .id_salt("titre-du-guide")
                                    .hint_text(t.titre_par_defaut)
                                    .desired_width(f32::INFINITY),
                            );
                        });
                        ui.add_space(12.0);
                        ui.label(
                            RichText::new((t.nombre_d_etapes)(self.etapes.len()))
                                .size(m.petit)
                                .color(j.texte_second),
                        );
                        ui.add_space(4.0);
                        // La liste défile dans ce que l'en-tête lui laisse. Quand c'est trop peu pour
                        // lire une étape, c'est l'ensemble qui défile.
                        let reste =
                            Some(hauteur - (ui.cursor().top() - haut)).filter(|r| *r >= 320.);
                        if self.atelier.comparer_texte {
                            ui.add_enabled_ui(!en_cours, |ui| self.arbitrer(ui));
                        } else if self.atelier.apercu {
                            self.previsualiser(ui, reste);
                        } else {
                            defiler(ui, reste.map(|r| r.min(480.)), |ui| {
                                let total = self.etapes.len();
                                for (rang, etape) in self.etapes.iter_mut().enumerate() {
                                    if self.atelier.filtre
                                        && matches!(etape.etat(), Etat::Validee | Etat::Inchangee)
                                    {
                                        continue;
                                    }
                                    if rang > 0 {
                                        ui.separator();
                                    }
                                    let reponse = ui.push_id(etape.id.clone(), |ui| {
                                        if let Some(g) =
                                            ligne(ui, apercus, rang, total, etape, en_cours)
                                        {
                                            geste = Some((rang, g));
                                        }
                                        if self.atelier.version.is_some() {
                                            ui.add_enabled_ui(!en_cours, |ui| {
                                                if let Some(g) =
                                                    revision::relire(ui, etape, inventaire)
                                                {
                                                    geste = Some((rang, g));
                                                }
                                            });
                                        }
                                    });
                                    if self.atelier.montrer.as_deref() == Some(&etape.id) {
                                        reponse.response.scroll_to_me(Some(egui::Align::Center));
                                        self.atelier.montrer = None;
                                    }
                                }
                            });
                        }
                    });
                let en_cours = self.fige();
                let pied = ui.cursor().top();
                match geste {
                    Some((rang, 2)) => {
                        let e = self.etapes[rang].dupliquer();
                        self.inserer(rang + 1, e);
                    }
                    Some((rang, 3)) => self.examiner(rang, configuration),
                    Some((rang, 4)) => {
                        self.abandonner(retenue::Abandon::Etape(rang));
                    }
                    Some((rang, 5)) => self.corriger(rang),
                    Some((rang, -1)) => self.monter(rang),
                    Some((rang, 1)) => self.descendre(rang),
                    Some((rang, _)) => self.retirer(rang),
                    None => {}
                }
                if let Some(echec) = &self.echec {
                    ui.add_space(10.0);
                    composants::echec(ui, echec);
                }
                if let Some(i) = self.question_d_abandon(ui, configuration) {
                    issue = Some(i);
                }
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    if self.en_cours() {
                        ui.spinner();
                        let dit = if self.ferme_la_fenetre() {
                            t.fermeture_apres_l_ecriture
                        } else {
                            t.en_cours
                        };
                        ui.label(RichText::new(dit).color(j.texte_second));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        // Les boutons à la place que leur donne le système, comme ceux des
                        // autres dialogues — de droite à gauche ici.
                        let mut ordre = composants::ordre_des_reponses(m.dialogue);
                        ordre.reverse();
                        for reponse in ordre {
                            match reponse {
                                Reponse::Principale => {
                                    let permis = !en_cours && self.export_pret();
                                    if composants::bouton_principal(
                                        ui,
                                        Some(Icone::Exporter),
                                        t.exporter_vers,
                                        permis,
                                        None,
                                        None,
                                    )
                                    .clicked()
                                        && permis
                                    {
                                        issue = Some(Issue::Exporter);
                                    }
                                }
                                Reponse::Annuler => {
                                    if composants::bouton_secondaire(ui, tr().commun.annuler)
                                        .clicked()
                                        && !en_cours
                                    {
                                        issue = self.abandonner(retenue::Abandon::Guide);
                                    }
                                }
                                Reponse::Autre => {}
                            }
                        }
                    });
                });
                self.atelier.pied = ui.min_rect().bottom() - pied;
            });
        composants::recentrer(ctx, &fenetre.response);
        issue
    }
}

/// La taille de l'aperçu d'une étape dans le dialogue, en points.
const APERCU: Vec2 = Vec2::new(112.0, 70.0);
/// La largeur de la colonne des numéros d'étape : deux chiffres.
const RANG: f32 = 24.0;

/// Une étape dans le dialogue : son rang, son aperçu, son nom, ses boutons, sa légende. Rend
/// le geste demandé : -1 monter, 1 descendre, 0 retirer.
fn ligne(
    ui: &mut egui::Ui,
    apercus: &mut Apercus,
    rang: usize,
    total: usize,
    etape: &mut Etape,
    en_cours: bool,
) -> Option<i8> {
    let j = apparence::jetons();
    let m = apparence::mesures();
    let t = &tr().mode_operatoire;
    let mut geste = None;
    ui.horizontal_top(|ui| {
        // Une colonne de largeur fixe : « 1 » est plus étroit que « 2 », et les aperçus ne
        // s'aligneraient pas.
        ui.allocate_ui_with_layout(
            Vec2::new(RANG, APERCU.y),
            egui::Layout::top_down(egui::Align::Max),
            |ui| {
                ui.label(
                    RichText::new(format!("{}", rang + 1))
                        .font(apparence::gras(m.titre))
                        .color(j.texte_second),
                );
            },
        );
        let (case, _) = ui.allocate_exact_size(APERCU, Sense::hover());
        let texture =
            etape
                .fiche
                .signature
                .and_then(|s| match apercus.apercu(&etape.fiche.visible, s) {
                    Apercu::Pret(texture) | Apercu::Attente(Some(texture)) => {
                        Some((texture.id(), texture.size_vec2()))
                    }
                    _ => None,
                });
        match texture {
            Some((id, taille)) if taille.x > 0.0 && taille.y > 0.0 => {
                let s = (APERCU.x / taille.x).min(APERCU.y / taille.y);
                let place = Rect::from_center_size(case.center(), taille * s);
                ui.painter().image(
                    id,
                    place,
                    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            _ => {
                ui.painter().rect_filled(case, CornerRadius::ZERO, j.groupe);
            }
        }
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.add(egui::Label::new(RichText::new(&etape.nom).color(j.texte)).truncate());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if composants::bouton_icone(
                        ui,
                        Icone::Fermer,
                        false,
                        !en_cours,
                        t.retirer,
                        None,
                    )
                    .clicked()
                        && !en_cours
                    {
                        geste = Some(0);
                    }
                    if composants::bouton_icone(
                        ui,
                        Icone::Copier,
                        false,
                        !en_cours,
                        t.dupliquer,
                        None,
                    )
                    .clicked()
                        && !en_cours
                    {
                        geste = Some(2);
                    }
                    let bas = ui
                        .add_enabled(!en_cours && rang + 1 < total, egui::Button::new("↓"))
                        .on_hover_text(t.descendre);
                    if bas.clicked() {
                        geste = Some(1);
                    }
                    let haut = ui
                        .add_enabled(!en_cours && rang > 0, egui::Button::new("↑"))
                        .on_hover_text(t.monter);
                    if haut.clicked() {
                        geste = Some(-1);
                    }
                });
            });
            ui.add_enabled(
                !en_cours,
                egui::TextEdit::multiline(&mut etape.legende)
                    .id_salt(("consigne", &etape.id))
                    .hint_text(t.invite_de_legende)
                    .desired_rows(2)
                    .desired_width(f32::INFINITY),
            );
        });
    });
    geste
}

/// Exporte le mode opératoire `titre` dans un dossier neuf de `parent`, nommé d'après le
/// titre — ` 2`, ` 3`… s'il est pris —, une étape par capture, dans l'ordre donné. Rend le
/// dossier écrit.
///
/// Toutes les images se rendent avant d'écrire quoi que ce soit ; le dossier s'écrit sous un
/// nom provisoire, caché sous macOS et Linux, et ne prend le sien qu'une fois complet.
fn exporter_controle(
    parent: &Path,
    titre: &str,
    etapes: &[(Entree, String)],
    tampon: &Tampon,
    configuration: Option<&crate::configuration::Partage>,
) -> Result<PathBuf, String> {
    let generation = configuration.map(|c| c.generation());
    let images = etapes
        .iter()
        .map(|(entree, _)| bibliotheque::png_a_exporter(entree, tampon, configuration))
        .collect::<Result<Vec<_>, _>>()?;
    if generation != configuration.map(|c| c.generation()) {
        return Err(tr().partage.revoir.into());
    }
    let legendes: Vec<&str> = etapes.iter().map(|(_, l)| l.as_str()).collect();
    let texte = mode_operatoire(titre, tr().mode_operatoire.etape, &legendes);
    ecrire_guide(parent, titre, texte, &images)
}

fn ecrire_guide(
    parent: &Path,
    titre: &str,
    texte: ccraft_coeur::ModeOperatoire,
    images: &[impl AsRef<[u8]>],
) -> Result<PathBuf, String> {
    let nom = nom_du_dossier(titre)
        .or_else(|| nom_du_dossier(tr().mode_operatoire.titre_par_defaut))
        .unwrap_or_else(|| "Capture-Craft".to_owned());

    let brouillon = parent.join(format!(".{nom}.{}.provisoire", versions::identifiant()));
    fs::create_dir(&brouillon).map_err(|e| textes::deux_points(parent.display(), e))?;
    let ecrit = (|| {
        disque::ecrire(
            &brouillon.join(TEXTE_DU_MODE_OPERATOIRE),
            texte.texte.as_bytes(),
        )?;
        for (nom, png) in texte.images.iter().zip(images) {
            disque::ecrire(&brouillon.join(nom), png.as_ref())?;
        }
        Ok::<(), std::io::Error>(())
    })();
    if let Err(e) = ecrit {
        let _ = fs::remove_dir_all(&brouillon);
        return Err(textes::deux_points(parent.display(), e));
    }
    for rang in 1..10_000u32 {
        let dossier = if rang == 1 {
            parent.join(&nom)
        } else {
            parent.join(format!("{nom} {rang}"))
        };
        if dossier.exists() {
            continue;
        }
        match disque::renommer(&brouillon, &dossier) {
            Ok(()) => return Ok(dossier),
            // Pris entre-temps : le suivant.
            Err(_) if dossier.exists() => continue,
            Err(e) => {
                let _ = fs::remove_dir_all(&brouillon);
                return Err(textes::deux_points(dossier.display(), e));
            }
        }
    }
    let _ = fs::remove_dir_all(&brouillon);
    Err(tr().bibliotheque.aucun_nom_libre.to_owned())
}

#[cfg(test)]
fn exporter(
    parent: &Path,
    titre: &str,
    etapes: &[(Entree, String)],
    tampon: &Tampon,
) -> Result<PathBuf, String> {
    exporter_controle(parent, titre, etapes, tampon, None)
}

/// Seules des bases déjà occultées entrent dans le magasin privé. Le texte et
/// les objets restent modifiables selon les mêmes règles que dans une procédure.
pub(crate) fn enregistrer_presentation(
    c: &Partage,
    titre: String,
    prises: Vec<(crate::actualisation::Prise, String)>,
) -> Result<(), String> {
    if c.profils().confidentiel() || prises.is_empty() {
        return Err(tr().mode_operatoire.prive.into());
    }
    let etapes: Vec<_> = prises
        .into_iter()
        .enumerate()
        .map(|(i, (prise, legende))| {
            let nom = format!("{} {}", tr().mode_operatoire.etape, i + 1);
            let mut e = Etape::nouvelle(
                versions::representation(Path::new(""), &nom, true, None),
                nom,
            );
            e.variante = Some(prise);
            e.legende = legende;
            e
        })
        .collect();
    versions::sauver(
        c,
        versions::identifiant(),
        None,
        titre.as_str().into(),
        &etapes,
        None,
        false,
    )
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bibliotheque::Bibliotheque;
    use ccraft_coeur::{
        Annotation, Couleur, Document, GenreMasque, Horodatage, ImageRvba, Provenance, RectPx,
        ZoneMasque, decoder_png,
    };

    fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "capture-craft-mode-operatoire-{}-{nom}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn contenu(dossier: &Path) -> Vec<String> {
        let mut noms: Vec<String> = fs::read_dir(dossier)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        noms.sort();
        noms
    }

    /// Range une capture de `teinte`, prise à 14 h `minute`, et la masque d'un aplat noir
    /// sur son coin haut gauche — 4 × 4 pixels — si `masquee`.
    fn ranger(bibliotheque: &Bibliotheque, minute: u8, teinte: u8, masquee: bool) -> Entree {
        let image = ImageRvba::new(12, 8, [teinte, 90, 30, 255].repeat(96)).unwrap();
        let provenance = Provenance {
            date: format!("2026-11-19T14:{minute:02}:00+01:00"),
            application: Some("Safari".into()),
            fenetre: None,
        };
        let quand = Horodatage::new(2026, 11, 19, 14, minute, 0).unwrap();
        let entree = bibliotheque
            .ranger(&image, quand, provenance, &Tampon::AUCUN)
            .unwrap();
        if masquee {
            let mut document =
                Document::lire(&fs::read_to_string(&entree.document).unwrap()).unwrap();
            document.annotations.push(Annotation::Masque {
                zone: ZoneMasque::Rectangle(RectPx {
                    x: 0,
                    y: 0,
                    largeur: 4,
                    hauteur: 4,
                }),
                motif: GenreMasque::Aplat {
                    couleur: Couleur::opaque(0, 0, 0),
                },
            });
            fs::write(&entree.document, document.ecrire()).unwrap();
        }
        entree
    }

    fn pixel(png: &Path, x: u32, y: u32) -> [u8; 4] {
        decoder_png(&fs::read(png).unwrap())
            .unwrap()
            .image
            .pixel(x, y)
    }

    /// L'image exportée est celle que rend le document, masques compris — même quand l'image
    /// visible de la bibliothèque n'a pas encore été réécrite après l'ajout du masque, et
    /// jamais l'original. L'ordre est celui des étapes, pas celui de la bibliothèque, et rien
    /// n'est écrit dans la bibliothèque.
    #[test]
    fn l_export_sort_les_images_aplaties_dans_l_ordre_des_etapes() {
        let d = dossier("aplaties");
        let bibliotheque = Bibliotheque::a(d.join("bibliotheque"));
        let premiere = ranger(&bibliotheque, 1, 200, true);
        let seconde = ranger(&bibliotheque, 2, 20, false);
        let avant = fs::read(&premiere.visible).unwrap();
        let sortie = d.join("sortie");
        fs::create_dir_all(&sortie).unwrap();

        let ecrit = exporter(
            &sortie,
            "Créer un jeton",
            &[
                (seconde.clone(), "Ouvre".into()),
                (premiere.clone(), "Valide".into()),
            ],
            &Tampon::AUCUN,
        )
        .unwrap();
        assert_eq!(ecrit, sortie.join("Créer un jeton"));
        assert_eq!(contenu(&sortie), ["Créer un jeton"]);
        assert_eq!(contenu(&ecrit), ["01.png", "02.png", "README.md"]);
        // La seconde capture en premier ; la première, masquée.
        assert_eq!(pixel(&ecrit.join("01.png"), 0, 0), [20, 90, 30, 255]);
        assert_eq!(pixel(&ecrit.join("02.png"), 0, 0), [0, 0, 0, 255]);
        assert_eq!(pixel(&ecrit.join("02.png"), 6, 6), [200, 90, 30, 255]);
        // L'image visible de la bibliothèque n'a pas été réécrite par l'export.
        assert_eq!(fs::read(&premiere.visible).unwrap(), avant);
        let texte = fs::read_to_string(ecrit.join("README.md")).unwrap();
        assert!(
            texte.find("Ouvre").unwrap() < texte.find("](01.png)").unwrap()
                && texte.find("Valide").unwrap() > texte.find("](01.png)").unwrap(),
            "{texte}"
        );
        let _ = fs::remove_dir_all(&d);
    }

    /// Un second export du même titre ne remplace pas le premier : il prend le nom suivant.
    /// Un export refusé — une capture effacée entre-temps — ne laisse rien, pas même son
    /// brouillon.
    #[test]
    fn l_export_ne_remplace_rien_et_ne_laisse_rien_a_moitie() {
        let d = dossier("nom-libre");
        let bibliotheque = Bibliotheque::a(d.join("bibliotheque"));
        let capture = ranger(&bibliotheque, 3, 120, false);
        let sortie = d.join("sortie");
        fs::create_dir_all(sortie.join("Guide")).unwrap();
        fs::write(sortie.join("Guide/README.md"), "le mien").unwrap();
        let etapes = [(capture.clone(), String::new())];

        let premier = exporter(&sortie, "Guide", &etapes, &Tampon::AUCUN).unwrap();
        let second = exporter(&sortie, "Guide", &etapes, &Tampon::AUCUN).unwrap();
        assert_eq!(premier, sortie.join("Guide 2"));
        assert_eq!(second, sortie.join("Guide 3"));
        assert_eq!(
            fs::read_to_string(sortie.join("Guide/README.md")).unwrap(),
            "le mien"
        );
        // Un dossier vide aussi est à quelqu'un : sous Linux et macOS, le renommage le
        // remplacerait sans rien dire.
        fs::create_dir(sortie.join("Vide")).unwrap();
        let a_cote = exporter(&sortie, "Vide", &etapes, &Tampon::AUCUN).unwrap();
        assert_eq!(a_cote, sortie.join("Vide 2"));
        assert!(contenu(&sortie.join("Vide")).is_empty());
        fs::remove_dir_all(sortie.join("Vide")).unwrap();
        fs::remove_dir_all(sortie.join("Vide 2")).unwrap();

        let effacee = ranger(&bibliotheque, 4, 60, false);
        fs::remove_file(&effacee.visible).unwrap();
        fs::remove_file(&effacee.document).unwrap();
        let refus = exporter(
            &sortie,
            "Autre",
            &[(capture, String::new()), (effacee, String::new())],
            &Tampon::AUCUN,
        );
        assert!(refus.is_err());
        assert_eq!(contenu(&sortie), ["Guide", "Guide 2", "Guide 3"]);
        let _ = fs::remove_dir_all(&d);
    }

    /// Monter, descendre, retirer : l'ordre suit, et les bords ne bougent pas.
    #[test]
    fn les_etapes_se_reordonnent() {
        // Des fiches lues par la bibliothèque, pas écrites en littéral : un champ ajouté à
        // `Fiche` ne casse pas ce test.
        let d = dossier("ordre");
        let bibliotheque = Bibliotheque::a(d.clone());
        for minute in 1..=3 {
            ranger(&bibliotheque, minute, 100, false);
        }
        let fiches = bibliotheque.inventaire().captures;
        assert_eq!(fiches.len(), 3);
        let etapes = ["a", "b", "c"]
            .iter()
            .zip(fiches)
            .map(|(nom, fiche)| Etape::nouvelle(fiche, (*nom).into()))
            .collect();
        let mut dialogue = Dialogue::new(etapes);
        let ordre = |d: &Dialogue| d.etapes.iter().map(|e| e.nom.clone()).collect::<Vec<_>>();
        dialogue.monter(0);
        dialogue.descendre(2);
        assert_eq!(ordre(&dialogue), ["a", "b", "c"]);
        dialogue.monter(2);
        assert_eq!(ordre(&dialogue), ["a", "c", "b"]);
        dialogue.descendre(0);
        assert_eq!(ordre(&dialogue), ["c", "a", "b"]);
        dialogue.retirer(1);
        dialogue.retirer(7);
        assert_eq!(ordre(&dialogue), ["c", "b"]);
        let _ = fs::remove_dir_all(&d);
    }
    /// 103.2 : une étape faite d'une capture de la bibliothèque se reprend au même endroit, et la
    /// révision le garde. Celle dont on ignore la zone n'en invente pas.
    #[test]
    fn une_etape_de_la_bibliotheque_sait_ou_sa_capture_a_ete_prise() {
        use crate::selection::DerniereZone;
        let d = dossier("zone-connue");
        let b = Bibliotheque::a(d.join("images"));
        let c = Partage::depuis(Ok(d.join("prive/configuration.json")));
        let connue = ranger(&b, 1, 31, false);
        ranger(&b, 2, 32, false);
        let zone: DerniereZone = serde_json::from_value(serde_json::json!({
            "nom": "Écran", "cadre": [0.0, 0.0, 100.0, 80.0], "image": [100, 80],
            "zone": {"x": 5, "y": 6, "largeur": 12, "hauteur": 8},
        }))
        .unwrap();
        let document = Document::lire(&fs::read_to_string(&connue.document).unwrap()).unwrap();
        zone.clone().retenir(&document.origine);
        let mut fiches = b.inventaire().captures;
        fiches.sort_by_key(|f| f.visible != connue.visible);
        let etapes: Vec<_> = (fiches.into_iter())
            .map(|f| Etape::nouvelle(f, "Étape".into()))
            .collect();
        let attendues = [Some(zone), None];
        let zones = |etapes: &[Etape]| -> Vec<_> {
            etapes.iter().map(|e| e.prise().unwrap().zone).collect()
        };
        assert_eq!(zones(&etapes), attendues);
        let v = versions::sauver(&c, "g".into(), None, "N".into(), &etapes, None, false).unwrap();
        let gardees: Vec<Option<DerniereZone>> = (v.guide.etapes.iter())
            .map(|e| e.zone.clone().map(|z| serde_json::from_value(z).unwrap()))
            .collect();
        assert_eq!(gardees, attendues);
        let _ = fs::remove_dir_all(&d);
    }

    /// Le lien de chaque capture vers son guide se pose après l'écriture. Un seul refus faisait
    /// annoncer un échec, la version étant là, et laissait les captures suivantes sans lien : le
    /// nettoyage pouvait les proposer.
    #[test]
    fn un_lien_refuse_ne_fait_pas_echouer_une_version_ecrite() {
        let d = dossier("lien-refuse");
        let c = Partage::depuis(Ok(d.join("prive/configuration.json")));
        let etape = |nom: &str| {
            let b = Bibliotheque::a(d.join(nom));
            ranger(&b, 1, 77, false);
            Etape::nouvelle(b.inventaire().captures[0].clone(), nom.into())
        };
        let etapes = [etape("occupee"), etape("libre")];
        let registre = crate::catalogue::preparer(&d.join("occupee")).unwrap();
        let verrou = crate::catalogue::verrou(&registre, "ecriture").unwrap();
        let sauver = || versions::sauver(&c, "g".into(), None, "N".into(), &etapes, None, false);
        let ecrite = sauver();
        assert_eq!(versions::catalogue(&c).unwrap().len(), 1);
        let liens = |nom: &str| -> usize {
            let r = crate::catalogue::lire(&d.join(nom)).unwrap();
            r.fiches.values().map(|s| s.usages.len()).sum()
        };
        assert_eq!(ecrite.as_ref().err(), None, "la version est écrite");
        assert_eq!([liens("occupee"), liens("libre")], [0, 1]);
        // Le registre se libère : les essais suivants posent le lien, et rien ne manque plus.
        let attendue = ecrite.unwrap();
        assert_eq!(attendue.liens.len(), 1, "le refus se compte");
        let libere = std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(80));
            drop(verrou);
        });
        assert!(attendue.relier().liens.is_empty());
        libere.join().unwrap();
        assert_eq!([liens("occupee"), liens("libre")], [1, 1]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn revisions_privees_et_rattachement_sans_ambiguite() {
        let d = dossier("revisions");
        let b = Bibliotheque::a(d.join("images"));
        let c = Partage::depuis(Ok(d.join("prive/configuration.json")));
        let entree = ranger(&b, 1, 77, true);
        let mut inv = b.inventaire();
        let f = inv.captures[0].clone();
        let mut e = Etape::nouvelle(f.clone(), "Première".into());
        e.legende = "Une".into();
        let mut autre = e.dupliquer();
        autre.legende = "Deux".into();
        let v = versions::sauver(
            &c,
            "g1".into(),
            None,
            "Notice".into(),
            &[e, autre],
            None,
            false,
        )
        .unwrap();
        let premier = v.dossier.clone();
        let mut dialogue = Dialogue::new(vec![]);
        dialogue.ouvrir_dossier(premier.clone(), &inv, &c).unwrap();
        assert_ne!(dialogue.etapes[0].id, dialogue.etapes[1].id);
        assert_eq!(dialogue.etapes[0].etat(), Etat::Confidentialite);
        assert!(!dialogue.version_prete());
        for e in &mut dialogue.etapes {
            let s = e.suivi.as_mut().unwrap();
            assert!(s.incident.is_none());
            assert!(!s.info.valider());
            s.info.verifier_masques();
            assert!(s.info.valider());
        }
        dialogue.descendre(0);
        let valide = versions::sauver(
            &c,
            "g1".into(),
            Some(v.guide.revision),
            "Notice".into(),
            &dialogue.etapes,
            None,
            true,
        )
        .unwrap();
        let seconde = valide.dossier.clone();
        dialogue.ouvrir_version(valide, &inv);
        assert_eq!(dialogue.etapes[0].legende, "Deux");
        assert!(dialogue.version_prete());
        let images = versions::images_validees(&dialogue.etapes, &c).unwrap();
        let guide = &dialogue.atelier.version.as_ref().unwrap().guide;
        let plan = guide.plan();
        let images: Vec<_> = (guide.etapes.iter())
            .map(|e| images[&e.id].as_slice())
            .collect();
        let sortie = ecrire_guide(&d, "Notice", plan, &images).unwrap();
        assert_eq!(contenu(&sortie), ["01.png", "02.png", "README.md"]);
        assert_eq!(pixel(&sortie.join("01.png"), 0, 0), [0, 0, 0, 255]);
        let archive = crate::fichiers::ouvrir(&dialogue.etapes[0].fiche.document).unwrap();
        assert_eq!(archive.document.annotations.len(), 1);
        assert_eq!(archive.origine.image().pixel(0, 0), [77, 90, 30, 255]);
        assert!(entree.document.exists());
        let deplace = b.deplacer(&f, Some("Projet")).unwrap();
        inv = b.inventaire();
        dialogue.ouvrir_dossier(premier, &inv, &c).unwrap();
        assert_eq!(dialogue.etapes[0].legende, "Une");
        let s = dialogue.etapes[0].suivi.as_ref().unwrap();
        assert!(s.incident.is_none());
        assert_eq!(s.info.source, deplace.document);
        fs::remove_file(deplace.document).unwrap();
        assert!(versions::images_validees(&dialogue.etapes, &c).is_err());
        dialogue
            .ouvrir_dossier(seconde, &b.inventaire(), &c)
            .unwrap();
        assert_eq!(dialogue.etapes[0].etat(), Etat::NonVerifiee);
        assert!(!dialogue.version_prete());
        assert_eq!(versions::catalogue(&c).unwrap().len(), 2);
        let _ = fs::remove_dir_all(&d);
    }

    /// 117.5 : dans la plus petite fenêtre courante, le titre et les boutons restent à l'écran,
    /// dans les deux vues du guide.
    #[test]
    fn la_fenetre_des_guides_tient_dans_un_petit_ecran() {
        let mut b = langues::tests::Banc::nouveau("petit");
        b.dialogue.echec = Some("Un échec qui prend une ligne".into());
        for taille in [[1080., 720.], [900., 560.]] {
            for apercu in [false, true] {
                b.dialogue.atelier.apercu = apercu;
                let mut f = composants::banc::Fenetre::nouvelle();
                f.taille = taille.into();
                let mut apercus = None;
                for _ in 0..6 {
                    f.passe(vec![], |ui| montrer(&mut b, ui.ctx(), &mut apercus));
                }
                let t = &tr().mode_operatoire;
                for texte in [t.guides, tr().commun.annuler, t.exporter_vers] {
                    let place = f.texte(texte).place;
                    let ecran = Rect::from_min_size(Pos2::ZERO, taille.into());
                    assert!(
                        ecran.contains_rect(place),
                        "{texte} à {place:?} sur {taille:?}, aperçu {apercu}"
                    );
                }
            }
        }
    }

    /// Dans une fenêtre basse, l'en-tête laisse sa place en défilant : les étapes ne se lisent pas
    /// par une fente entre lui et les boutons.
    #[test]
    fn les_etapes_ont_la_place_d_une_fenetre_basse() {
        let mut b = langues::tests::Banc::nouveau("basse");
        for apercu in [false, true] {
            b.dialogue.atelier.apercu = apercu;
            let mut f = composants::banc::Fenetre::nouvelle();
            f.taille = [1080., 720.].into();
            let mut apercus = None;
            f.passe(vec![], |ui| montrer(&mut b, ui.ctx(), &mut apercus));
            f.passe(
                vec![egui::Event::PointerMoved(Pos2::new(540., 600.))],
                |ui| montrer(&mut b, ui.ctx(), &mut apercus),
            );
            for _ in 0..40 {
                let molette = egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: [0., -100.].into(),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: Default::default(),
                };
                f.passe(vec![molette], |ui| montrer(&mut b, ui.ctx(), &mut apercus));
            }
            let vues: Vec<_> = (f.textes.iter())
                .filter(|t| t.texte.starts_with("Consigne "))
                .map(|t| t.texte.as_str())
                .collect();
            assert_eq!(vues, ["Consigne 1", "Consigne 2", "Consigne 3"], "{apercu}");
        }
    }

    /// La fenêtre se place une fois pour toutes. Recentrée au premier passage de la souris, elle
    /// ferait tomber le clic à côté.
    #[test]
    fn la_fenetre_des_guides_ne_bouge_pas_sous_la_souris() {
        let mut b = langues::tests::Banc::nouveau("bouge");
        let mut f = composants::banc::Fenetre::nouvelle();
        let mut apercus = None;
        let vide = Dialogue::new(vec![]);
        let plein = std::mem::replace(&mut b.dialogue, vide);
        f.reposer(|ui| montrer(&mut b, ui.ctx(), &mut apercus));
        // Ouvrir une version agrandit la fenêtre.
        b.dialogue = plein;
        for _ in 0..2 {
            f.reposer(|ui| montrer(&mut b, ui.ctx(), &mut apercus));
            let avant = f.texte(tr().commun.annuler).place;
            let souris = vec![egui::Event::PointerMoved(Pos2::new(5., 5.))];
            f.passe(souris, |ui| montrer(&mut b, ui.ctx(), &mut apercus));
            assert_eq!(f.texte(tr().commun.annuler).place, avant);
            b.dialogue.atelier.apercu = true;
        }
    }

    fn montrer(b: &mut langues::tests::Banc, ctx: &egui::Context, apercus: &mut Option<Apercus>) {
        let apercus = apercus
            .get_or_insert_with(|| Apercus::lancer(ctx, ctx.viewport_id(), crate::apercus::CADRE));
        apercus.nouvelle_image();
        b.dialogue
            .afficher(ctx, apercus, &b.inventaire, &b.configuration);
    }

    /// 103.3 : une capture abîmée hors de l'application ne retient pas le brouillon des
    /// autres étapes. Le guide garde sa propre copie de chaque image.
    #[test]
    fn une_source_illisible_ne_retient_pas_le_brouillon() {
        type Degat = fn(&Fiche);
        let degats: [Degat; 3] = [
            |f| fs::remove_file(&f.document).unwrap(),
            |f| fs::remove_file(&f.visible).unwrap(),
            |f| fs::write(&f.document, "{").unwrap(),
        ];
        for (n, degat) in degats.iter().enumerate() {
            let d = dossier(&format!("source-{n}"));
            let b = Bibliotheque::a(d.join("images"));
            let c = Partage::depuis(Ok(d.join("prive/configuration.json")));
            ranger(&b, 1, 77, false);
            ranger(&b, 2, 78, false);
            let inv = b.inventaire();
            let etapes: Vec<_> = inv
                .captures
                .iter()
                .map(|f| Etape::nouvelle(f.clone(), f.nom.clone()))
                .collect();
            let garder = |parent, etapes: &[Etape]| {
                versions::sauver(&c, "g".into(), parent, "N".into(), etapes, None, false)
            };
            let v = garder(None, &etapes).unwrap();
            degat(&inv.captures[0]);
            let mut dialogue = Dialogue::new(vec![]);
            let parent = v.guide.revision.clone();
            dialogue.ouvrir_version(v, &b.inventaire());
            dialogue.etapes[1].legende = "Suite".into();
            let v = garder(Some(parent), &dialogue.etapes).unwrap();
            assert_eq!(v.guide.etapes[1].legende, "Suite");
            assert_eq!(versions::catalogue(&c).unwrap().len(), 2);
            let _ = fs::remove_dir_all(&d);
        }
    }

    #[test]
    fn actualiser_une_seule_copie_puis_refuser_un_readme_retouche() {
        use ccraft_coeur::guide::fusion::Fusion;
        let d = dossier("serie");
        let b = Bibliotheque::a(d.join("images"));
        let c = Partage::depuis(Ok(d.join("prive/configuration.json")));
        ranger(&b, 1, 77, false);
        let inv = b.inventaire();
        let e = Etape::nouvelle(inv.captures[0].clone(), "Capture".into());
        let autre = e.dupliquer();
        let v = versions::sauver(
            &c,
            "g1".into(),
            None,
            "Notice".into(),
            &[e, autre],
            None,
            false,
        )
        .unwrap();
        let mut dialogue = Dialogue::new(vec![]);
        dialogue.ouvrir_version(v, &inv);
        let source = dialogue.etapes[1].fiche.clone();
        let original = fs::read(&source.document).unwrap();
        let image = ImageRvba::new(12, 8, [123, 45, 67, 255].repeat(96)).unwrap();
        let png = ccraft_coeur::encoder_png(&image).unwrap();
        let (doc, _) = Document::nouveau("capture.png", &png).unwrap();
        let p = crate::actualisation::Prise {
            document: doc,
            png: std::sync::Arc::new(png),
            zone: None,
            prive: false,
        };
        dialogue.etapes[0].variante = Some(p);
        dialogue.etapes[0].suivi = None;
        let v = versions::sauver(
            &c,
            "g1".into(),
            None,
            "Notice".into(),
            &dialogue.etapes,
            None,
            false,
        )
        .unwrap();
        assert_eq!(fs::read(&source.document).unwrap(), original);
        dialogue.ouvrir_version(v, &inv);
        assert_eq!(
            pixel(&dialogue.etapes[0].fiche.visible, 0, 0),
            [123, 45, 67, 255]
        );
        assert_eq!(
            pixel(&dialogue.etapes[1].fiche.visible, 0, 0),
            [77, 90, 30, 255]
        );
        for e in &mut dialogue.etapes {
            let s = e.suivi.as_mut().unwrap();
            assert!(s.incident.is_none() && s.info.valider());
        }
        let doc = &dialogue.atelier.version.as_ref().unwrap().guide;
        let fichier = d.join("README.md");
        let texte = doc.plan().texte;
        fs::write(&fichier, &texte).unwrap();
        let fusion = Fusion::nouvelle(fichier.clone(), &texte, doc, doc);
        let ecrire = || {
            versions::sauver(
                &c,
                "g1".into(),
                None,
                "Notice".into(),
                &dialogue.etapes,
                Some(fusion.clone()),
                true,
            )
        };
        assert!(ecrire().unwrap().guide.valide());
        fs::write(&fichier, "modification extérieure").unwrap();
        assert!(ecrire().is_err());
        assert_eq!(
            fs::read_to_string(&fichier).unwrap(),
            "modification extérieure"
        );
        let _ = fs::remove_dir_all(&d);
    }
}
