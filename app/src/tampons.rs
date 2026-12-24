//! Les tampons dans l'éditeur (issue #53, ADR 0042) : la bibliothèque — les standards du
//! cœur, et ceux de l'utilisateur —, le tiroir de droite où on les choisit, et le dialogue
//! du détourage, qui en fait un d'une capture.
//!
//! Les tampons de l'utilisateur sont des fichiers PNG, dans le dossier `tampons` voisin du
//! fichier de configuration : on les voit, les sauvegarde et les copie sans l'outil, et une
//! image qu'on y dépose devient un tampon. Un document ne les désigne jamais : il contient le
//! dessin de chaque tampon posé. Jeter un tampon d'ici ne change aucune capture.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[cfg(test)]
use ccraft_coeur::encoder_png;
use ccraft_coeur::{
    Dessin, Document, ENCREURS, Erreur, ImageDeTampon, ImageRvba, OrigineChargee, RectPx,
    TOLERANCE_PAR_DEFAUT, decoder_png, decouper, detourer, encreur, icones, vignette,
};
use eframe::egui::{
    self, Color32, CornerRadius, Id, Pos2, Rect, Sense, Stroke, StrokeKind, TextureOptions, Vec2,
};

use crate::apparence;
use crate::bibliotheque::{Corbeille, CorbeilleDuSysteme};
use crate::composants::{self, Message, Reponse};
use crate::configuration;
use crate::dialogues::{self, Dialogue, Place};
use crate::fichiers;
use crate::formulaire::{self, Echelle};
use crate::langue::tr;
use crate::textes;

/// Le nom du dossier des tampons de l'utilisateur, à côté du fichier de configuration.
const DOSSIER: &str = "tampons";

/// La largeur du tiroir des tampons, en points.
pub const LARGEUR_DU_TIROIR: f32 = 248.0;
/// Le côté d'une case d'icône, et celle d'un tampon de l'utilisateur.
const CASE: f32 = 52.0;
/// La hauteur d'une case d'encreur, qui prend la largeur du tiroir.
const CASE_D_ENCREUR: f32 = 34.0;
const MARGE: f32 = 12.0;

/// Le dossier des tampons de l'utilisateur : `tampons`, à côté du fichier de configuration —
/// ou de celui que désigne `CAPTURE_CRAFT_CONFIGURATION`.
pub fn dossier() -> Result<PathBuf, String> {
    let fichier = configuration::fichier_du_systeme()?;
    let parent = fichier
        .parent()
        .ok_or_else(|| fichier.display().to_string())?;
    Ok(parent.join(DOSSIER))
}

/// Un tampon de la bibliothèque : son nom, son dessin, et son fichier s'il est de
/// l'utilisateur.
#[derive(Clone, Debug)]
pub struct Modele {
    pub nom: String,
    pub dessin: Dessin,
    pub fichier: Option<PathBuf>,
}

/// Les tampons standards : les icônes, puis les encreurs, leur texte dans la langue de
/// l'interface.
pub fn standards() -> Vec<Modele> {
    let mut modeles: Vec<Modele> = icones()
        .into_iter()
        .map(|t| Modele {
            nom: t.nom,
            dessin: t.dessin,
            fichier: None,
        })
        .collect();
    let textes = tr().tampons.textes_des_encreurs;
    for (e, texte) in ENCREURS.iter().zip(textes) {
        // Un texte que la police n'aurait pas tomberait sur celui du cœur, en français.
        let vecteur = encreur(texte, e.couleur)
            .or_else(|_| encreur(e.texte, e.couleur))
            .expect("un encreur standard se dessine");
        modeles.push(Modele {
            nom: e.nom.into(),
            dessin: Dessin::Vecteur(vecteur),
            fichier: None,
        });
    }
    modeles
}

/// Les tampons de l'utilisateur, les plus récents d'abord, et ce qui ne s'est pas lu. Un
/// dossier absent n'en a aucun.
pub fn lire_les_miens(dossier: &Path) -> (Vec<Modele>, Vec<String>) {
    let mut lus: Vec<(SystemTime, Modele)> = Vec::new();
    let mut echecs = Vec::new();
    let entrees = match fs::read_dir(dossier) {
        Ok(entrees) => entrees,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (Vec::new(), echecs),
        Err(e) => return (Vec::new(), vec![textes::deux_points(dossier.display(), e)]),
    };
    for entree in entrees.flatten() {
        let chemin = entree.path();
        if !chemin
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("png"))
        {
            continue;
        }
        let quand = entree
            .metadata()
            .and_then(|m| m.modified())
            .unwrap_or(SystemTime::UNIX_EPOCH);
        let lu = fs::read(&chemin)
            .map_err(|e| e.to_string())
            .and_then(|png| ImageDeTampon::depuis_png(png).map_err(|e| e.to_string()));
        match lu {
            Ok(image) => lus.push((
                quand,
                Modele {
                    nom: nom_de(&chemin),
                    dessin: Dessin::Image(image),
                    fichier: Some(chemin),
                },
            )),
            Err(e) => echecs.push(textes::deux_points(chemin.display(), e)),
        }
    }
    lus.sort_by(|(qa, a), (qb, b)| qb.cmp(qa).then_with(|| a.nom.cmp(&b.nom)));
    (lus.into_iter().map(|(_, m)| m).collect(), echecs)
}

fn nom_de(chemin: &Path) -> String {
    chemin
        .file_stem()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Un nom de fichier sûr sur les trois systèmes, tiré de `nom` : ce qui n'est ni lettre, ni
/// chiffre, ni tiret devient un tiret.
fn nom_sur(nom: &str) -> String {
    let nom: String = nom
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let nom = nom.trim_matches('-');
    if nom.is_empty() {
        "tampon".into()
    } else {
        nom.chars().take(64).collect()
    }
}

/// Range l'image d'un tampon dans `dossier`, sous `nom` — suivi d'un numéro si ce nom est
/// pris. Le PNG est réécrit : il ne garde que les pixels et la densité. Écrit en entier ou
/// pas du tout.
pub fn ranger(dossier: &Path, nom: &str, image: &ImageRvba) -> Result<Modele, String> {
    let dessin = ImageDeTampon::depuis_image(image).map_err(|e| e.to_string())?;
    fs::create_dir_all(dossier).map_err(|e| textes::deux_points(dossier.display(), e))?;
    let base = nom_sur(nom);
    let mut chemin = dossier.join(format!("{base}.png"));
    let mut n = 2;
    while chemin.exists() {
        chemin = dossier.join(format!("{base}-{n}.png"));
        n += 1;
    }
    fichiers::ecrire(&chemin, dessin.png())?;
    Ok(Modele {
        nom: nom_de(&chemin),
        dessin: Dessin::Image(dessin),
        fichier: Some(chemin),
    })
}

/// Importe une image PNG comme tampon : elle se lit, se vérifie, et se range sous son nom.
pub fn importer(dossier: &Path, fichier: &Path) -> Result<Modele, String> {
    let octets = fs::read(fichier).map_err(|e| textes::deux_points(fichier.display(), e))?;
    let lue = decoder_png(&octets).map_err(|e| e.to_string())?;
    ranger(dossier, &nom_de(fichier), &lue.image)
}

/// Le nom d'un tampon détouré : la date et l'heure, qui les rangent.
fn nom_d_un_detourage() -> String {
    use chrono::{Datelike, Timelike};
    let t = chrono::Local::now();
    format!(
        "tampon-{:04}-{:02}-{:02}-{:02}{:02}{:02}",
        t.year(),
        t.month(),
        t.day(),
        t.hour(),
        t.minute(),
        t.second()
    )
}

// --- Le tiroir ---------------------------------------------------------------------------------

/// Ce que le tiroir demande à l'éditeur.
pub enum Demande {
    /// Prendre ce tampon en main — ou aucun.
    Choisir(Option<Dessin>),
    /// Passer au tracé de la zone à détourer, ou en sortir.
    Detourer(bool),
    Message(Message),
}

/// Ce qu'une case désigne : un tampon standard, ou un fichier de l'utilisateur.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Cle {
    Standard(String),
    Mien(PathBuf),
}

impl Modele {
    fn cle(&self) -> Cle {
        match &self.fichier {
            Some(f) => Cle::Mien(f.clone()),
            None => Cle::Standard(self.nom.clone()),
        }
    }
}

/// Le tiroir des tampons, à droite de la toile, ouvert avec l'outil tampon.
pub struct Tiroir {
    standards: Vec<Modele>,
    miens: Vec<Modele>,
    dossier: Result<PathBuf, String>,
    lu: bool,
    vignettes: HashMap<(Cle, u32), egui::TextureHandle>,
    choisi: Option<Cle>,
    demandes: Vec<Demande>,
    /// Le dialogue qui choisit l'image à importer, ouvert.
    import: Option<Dialogue<()>>,
    /// Pas d'import : le dialogue de fichiers passerait sous l'écran figé (ADR 0060).
    sans_import: bool,
}

impl Default for Tiroir {
    fn default() -> Self {
        Tiroir::new(dossier())
    }
}

impl Tiroir {
    pub fn new(dossier: Result<PathBuf, String>) -> Tiroir {
        Tiroir {
            standards: standards(),
            miens: Vec::new(),
            dossier,
            lu: false,
            vignettes: HashMap::new(),
            choisi: None,
            demandes: Vec::new(),
            import: None,
            sans_import: false,
        }
    }

    /// Ne propose plus d'importer une image.
    pub fn sans_import(&mut self) {
        self.sans_import = true;
    }

    /// Le dialogue de l'import est ouvert.
    pub fn importe(&self) -> bool {
        self.import.is_some()
    }

    /// Ouvre le dialogue de l'import s'il est demandé, et importe l'image qu'on y choisit.
    pub fn recevoir_l_import(&mut self, ctx: &egui::Context) {
        if let Some(((), Some(fichier))) = dialogues::suivre(&mut self.import, ctx, Place::Fenetre)
        {
            self.importer(&fichier);
        }
    }

    /// Relit les tampons de l'utilisateur au prochain affichage : on a pu en déposer.
    pub fn relire(&mut self) {
        self.lu = false;
    }

    fn lire(&mut self) {
        self.lu = true;
        let Ok(dossier) = &self.dossier else {
            return;
        };
        let (miens, echecs) = lire_les_miens(dossier);
        self.miens = miens;
        if let Some(echec) = echecs.first() {
            self.demandes.push(Demande::Message(Message::echec((tr()
                .tampons
                .impossible_de_lire)(
                echec
            ))));
        }
        // Un tampon choisi qui a disparu du dossier ne l'est plus.
        if let Some(Cle::Mien(f)) = &self.choisi
            && !self.miens.iter().any(|m| m.fichier.as_ref() == Some(f))
        {
            self.choisir(None);
        }
    }

    /// Ce que le tiroir a demandé depuis la dernière fois.
    pub fn demandes(&mut self) -> Vec<Demande> {
        std::mem::take(&mut self.demandes)
    }

    fn choisir(&mut self, modele: Option<&Modele>) {
        self.choisi = modele.map(Modele::cle);
        self.demandes
            .push(Demande::Choisir(modele.map(|m| m.dessin.clone())));
    }

    /// Range l'image d'un détourage parmi les tampons de l'utilisateur, et la prend en main.
    pub fn ajouter_un_detourage(&mut self, image: &ImageRvba) {
        let t = &tr().tampons;
        let range = self
            .dossier
            .clone()
            .and_then(|d| ranger(&d, &nom_d_un_detourage(), image));
        match range {
            Ok(modele) => {
                self.choisir(Some(&modele));
                self.miens.insert(0, modele);
                self.demandes
                    .push(Demande::Message(Message::info(t.ajoute)));
            }
            Err(e) => self.demandes.push(Demande::Message(Message::echec((t
                .impossible_d_enregistrer)(
                &e
            )))),
        }
    }

    fn demander_l_import(&mut self) {
        let t = &tr().tampons;
        let demande = dialogues::Demande::ouvrir(t.choisir_une_image, t.image_png, &["png"]);
        self.import
            .get_or_insert_with(|| Dialogue::nouveau(demande, ()));
    }

    fn importer(&mut self, fichier: &Path) {
        let t = &tr().tampons;
        match self.dossier.clone().and_then(|d| importer(&d, fichier)) {
            Ok(modele) => {
                self.choisir(Some(&modele));
                self.miens.insert(0, modele);
                self.demandes
                    .push(Demande::Message(Message::info(t.ajoute)));
            }
            Err(e) => self
                .demandes
                .push(Demande::Message(Message::echec((t.impossible_d_importer)(
                    &e,
                )))),
        }
    }

    fn jeter(&mut self, fichier: &Path) {
        match CorbeilleDuSysteme.jeter(fichier) {
            Ok(()) => {
                self.miens.retain(|m| m.fichier.as_deref() != Some(fichier));
                if self.choisi == Some(Cle::Mien(fichier.to_path_buf())) {
                    self.choisir(None);
                }
            }
            Err(e) => self.demandes.push(Demande::Message(Message::echec((tr()
                .tampons
                .impossible_de_jeter)(
                &e
            )))),
        }
    }

    /// La vignette d'un tampon, rendue par le cœur au côté `cote` en pixels, gardée.
    fn vignette(
        &mut self,
        ctx: &egui::Context,
        modele: &Modele,
        cote: u32,
    ) -> Option<egui::TextureId> {
        let cle = (modele.cle(), cote);
        if let Some(t) = self.vignettes.get(&cle) {
            return Some(t.id());
        }
        let image = vignette(&modele.dessin, cote).ok()?;
        let texture = ctx.load_texture(
            format!("tampon-{}-{cote}", modele.nom),
            egui::ColorImage::from_rgba_unmultiplied(
                [image.largeur() as usize, image.hauteur() as usize],
                image.octets(),
            ),
            TextureOptions::LINEAR,
        );
        let id = texture.id();
        self.vignettes.insert(cle, texture);
        Some(id)
    }

    /// Une case : la vignette du tampon centrée, son fond quand on la survole ou qu'elle est
    /// choisie. Rend la réponse de la case.
    fn case(&mut self, ui: &mut egui::Ui, modele: &Modele, taille: Vec2) -> egui::Response {
        let j = apparence::jetons();
        let (rect, reponse) = ui.allocate_exact_size(taille, Sense::click());
        let choisie = self.choisi.as_ref() == Some(&modele.cle());
        let fond = if choisie {
            Some(j.fond_choisi(j.chrome))
        } else if reponse.hovered() {
            Some(j.survol)
        } else {
            None
        };
        if let Some(fond) = fond {
            ui.painter().rect_filled(rect, CornerRadius::same(6), fond);
        }
        if choisie {
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(6),
                Stroke::new(1.5, j.bord_du_choisi),
                StrokeKind::Inside,
            );
        }
        let interieur = rect.shrink(6.0);
        let ppp = ui.ctx().pixels_per_point();
        let cote = (interieur.width().max(interieur.height()) * ppp)
            .round()
            .max(8.0) as u32;
        if let Some(id) = self.vignette(ui.ctx(), modele, cote) {
            let (l, h) = modele.dessin.dimensions().unwrap_or((1.0, 1.0));
            let k = (interieur.width() / l).min(interieur.height() / h);
            let place = Rect::from_center_size(interieur.center(), Vec2::new(l * k, h * k));
            ui.painter().image(
                id,
                place,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        reponse.on_hover_text(modele.nom.clone())
    }

    /// Une grille de cases carrées, autant par rangée que la largeur en tient.
    fn grille(&mut self, ui: &mut egui::Ui, modeles: &[Modele]) -> Option<(Modele, bool)> {
        let mut clic = None;
        let par_rangee = ((ui.available_width() + 4.0) / (CASE + 4.0))
            .floor()
            .max(1.0) as usize;
        for rangee in modeles.chunks(par_rangee) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for modele in rangee {
                    let reponse = self.case(ui, modele, Vec2::splat(CASE));
                    if reponse.clicked() {
                        clic = Some((modele.clone(), false));
                    }
                    if modele.fichier.is_some() {
                        reponse.context_menu(|ui| {
                            if ui.button(tr().tampons.mettre_a_la_corbeille).clicked() {
                                clic = Some((modele.clone(), true));
                                ui.close();
                            }
                        });
                    }
                }
            });
            ui.add_space(4.0);
        }
        clic
    }

    /// Dessine le tiroir dans `ui`, le panneau qui le porte. `detourage` : la zone à
    /// détourer se trace sur la capture ; `capture` : une capture est ouverte, où détourer.
    pub fn afficher(&mut self, ui: &mut egui::Ui, detourage: bool, capture: bool) {
        if !self.lu {
            self.lire();
        }
        let j = apparence::jetons();
        let t = &tr().tampons;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin::same(MARGE as i8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            egui::RichText::new(t.titre)
                                .font(apparence::gras(apparence::mesures().texte))
                                .color(j.texte),
                        );
                        ui.add_space(8.0);

                        composants::titre_de_section(ui, t.les_miens);
                        ui.add_space(4.0);
                        let miens = self.miens.clone();
                        if miens.is_empty() {
                            // Elle invite à importer : sans ce bouton, elle mentirait.
                            if !self.sans_import {
                                ui.label(
                                    egui::RichText::new(t.aucun_des_miens)
                                        .size(apparence::mesures().petit)
                                        .color(j.texte_second),
                                );
                                ui.add_space(4.0);
                            }
                        } else if let Some((modele, jeter)) = self.grille(ui, &miens) {
                            match (jeter, &modele.fichier) {
                                (true, Some(fichier)) => self.jeter(fichier),
                                _ => self.choisir(Some(&modele)),
                            }
                        }
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            // En cours, de l'accent : un clic en sort.
                            let clic = if detourage {
                                composants::bouton_principal(ui, None, t.detourer, true, None, None)
                                    .clicked()
                            } else {
                                ui.add_enabled_ui(capture, |ui| {
                                    composants::bouton_secondaire(ui, t.detourer).clicked()
                                })
                                .inner
                            };
                            if clic {
                                self.demandes.push(Demande::Detourer(!detourage));
                            }
                            if !self.sans_import
                                && composants::bouton_secondaire(ui, t.importer).clicked()
                            {
                                self.demander_l_import();
                            }
                        });
                        if detourage {
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(t.aide_du_detourage)
                                    .size(apparence::mesures().petit)
                                    .color(j.texte_second),
                            );
                        }
                        ui.add_space(12.0);

                        let nombre_d_icones = self.standards.len() - ENCREURS.len();
                        let (icones, encreurs) = {
                            let s = self.standards.clone();
                            let (i, e) = s.split_at(nombre_d_icones);
                            (i.to_vec(), e.to_vec())
                        };
                        composants::titre_de_section(ui, t.icones);
                        ui.add_space(4.0);
                        if let Some((modele, _)) = self.grille(ui, &icones) {
                            self.choisir(Some(&modele));
                        }
                        ui.add_space(8.0);
                        composants::titre_de_section(ui, t.encreurs);
                        ui.add_space(4.0);
                        let largeur = ui.available_width();
                        for modele in &encreurs {
                            if self
                                .case(ui, modele, Vec2::new(largeur, CASE_D_ENCREUR))
                                .clicked()
                            {
                                self.choisir(Some(modele));
                            }
                            ui.add_space(2.0);
                        }
                    });
            });
    }
}

// --- Le détourage ------------------------------------------------------------------------------

/// La partie de la capture que `zone` découpe, à détourer : l'image telle qu'on la voit —
/// annotations et masques posés —, sans le cadre, dont la marge décalerait la zone. Prise sur
/// l'image d'origine, elle rendrait lisible dans un tampon ce qu'un masque cache (ADR 0042).
/// `zone` est en coordonnées de l'image d'origine, dans la zone gardée.
pub fn morceau_a_detourer(
    origine: &OrigineChargee,
    document: &Document,
    zone: RectPx,
) -> Result<ImageRvba, Erreur> {
    let mut vue = document.clone();
    vue.cadre = None;
    // L'image aplatie commence au coin de la zone gardée, la zone tracée à celui de l'origine :
    // sans ce décalage, une capture rognée donnerait le morceau d'à côté, ou aucun.
    let garde = document.zone_gardee();
    let zone = RectPx {
        x: zone.x.saturating_sub(garde.x),
        y: zone.y.saturating_sub(garde.y),
        ..zone
    };
    decouper(&origine.aplatir(&vue)?, Some(zone))
}

/// Ce que le dialogue du détourage a décidé.
pub enum Issue {
    /// Ranger ce tampon.
    Ajouter(ImageRvba),
    Annuler,
}

/// Le dialogue du détourage : la partie de la capture choisie, son fond retiré, que la
/// tolérance et le fond enfermé règlent ; on la range parmi ses tampons, ou on y renonce.
pub struct Detourage {
    morceau: ImageRvba,
    /// D'où il vient dans l'image d'origine : de quoi le vérifier avant de le ranger.
    zone: RectPx,
    reglage: ccraft_coeur::Detourage,
    resultat: Option<ImageRvba>,
    texture: Option<egui::TextureHandle>,
    calcule: bool,
}

/// Le côté de l'aperçu du détourage, en points.
const APERCU: f32 = 280.0;

impl Detourage {
    /// Le dialogue, sur `morceau` : la partie de l'image rendue que `zone` découpe.
    pub fn nouveau(morceau: ImageRvba, zone: RectPx) -> Detourage {
        Detourage {
            morceau,
            zone,
            reglage: ccraft_coeur::Detourage {
                tolerance: TOLERANCE_PAR_DEFAUT,
                partout: false,
            },
            resultat: None,
            texture: None,
            calcule: false,
        }
    }

    /// La partie de la capture, avant détourage, et d'où elle vient.
    pub fn morceau(&self) -> (&ImageRvba, RectPx) {
        (&self.morceau, self.zone)
    }

    fn calculer(&mut self, ctx: &egui::Context) {
        self.calcule = true;
        self.resultat = detourer(&self.morceau, None, self.reglage).ok();
        self.texture = self.resultat.as_ref().map(|image| {
            ctx.load_texture(
                "apercu-du-detourage",
                egui::ColorImage::from_rgba_unmultiplied(
                    [image.largeur() as usize, image.hauteur() as usize],
                    image.octets(),
                ),
                TextureOptions::NEAREST,
            )
        });
    }

    /// Le résultat à ranger, en PNG : de quoi le vérifier sans dialogue.
    #[cfg(test)]
    pub fn png(&mut self, ctx: &egui::Context) -> Option<Vec<u8>> {
        if !self.calcule {
            self.calculer(ctx);
        }
        self.resultat.as_ref().and_then(|i| encoder_png(i).ok())
    }

    /// Dessine le dialogue. Rend l'issue choisie, une fois.
    pub fn afficher(&mut self, ctx: &egui::Context) -> Option<Issue> {
        if !self.calcule {
            self.calculer(ctx);
        }
        let j = apparence::jetons();
        let m = apparence::mesures();
        let t = &tr().tampons;
        let mut issue = None;
        let cadre = egui::Frame::new()
            .fill(j.fenetre)
            .stroke(Stroke::new(1.0, j.filet))
            .corner_radius(CornerRadius::same(m.arrondi_fenetre))
            .shadow(apparence::ombre_de_fenetre(m))
            .inner_margin(egui::Margin::same(20));
        let modal = egui::Modal::new(Id::unique("dialogue-du-detourage"))
            .frame(cadre)
            .show(ctx, |ui| {
                ui.set_width(APERCU);
                ui.label(
                    egui::RichText::new(t.titre_du_detourage)
                        .font(apparence::gras(m.titre))
                        .color(j.texte),
                );
                ui.add_space(12.0);
                let (zone, _) = ui.allocate_exact_size(Vec2::splat(APERCU), Sense::hover());
                damier(ui.painter(), zone);
                match (&self.texture, &self.resultat) {
                    (Some(texture), Some(image)) => {
                        let (l, h) = (image.largeur() as f32, image.hauteur() as f32);
                        let k = (zone.width() / l).min(zone.height() / h).min(8.0);
                        let place = Rect::from_center_size(zone.center(), Vec2::new(l * k, h * k));
                        ui.painter().image(
                            texture.id(),
                            place,
                            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                            Color32::WHITE,
                        );
                    }
                    _ => {
                        ui.put(
                            zone.shrink(16.0),
                            egui::Label::new(
                                egui::RichText::new(t.rien_ne_se_detache).color(j.texte),
                            )
                            .wrap(),
                        );
                    }
                }
                ui.add_space(12.0);
                let avant = self.reglage;
                let tolerance = ui.scope(|ui| {
                    let (valeur, pas) = (&mut self.reglage.tolerance, Echelle::entiere(" %"));
                    formulaire::ligne(ui, t.tolerance, |ui| {
                        formulaire::glissiere(ui, valeur, 0..=60, pas)
                    })
                });
                composants::infobulle(tolerance.response, t.aide_de_la_tolerance, None);
                let partout = &mut self.reglage.partout;
                let partout = formulaire::interrupteur(ui, partout, t.partout, None);
                composants::infobulle(partout, t.aide_de_partout, None);
                if self.reglage != avant {
                    self.calculer(ui.ctx());
                }
                ui.add_space(16.0);
                ui.horizontal(|ui| {
                    // Les boutons à la place que leur donne le système, comme ceux des
                    // autres dialogues.
                    for reponse in composants::ordre_des_reponses(m.dialogue) {
                        match reponse {
                            Reponse::Principale => {
                                let permis = self.resultat.is_some();
                                if composants::bouton_principal(
                                    ui, None, t.ajouter, permis, None, None,
                                )
                                .clicked()
                                    && let Some(image) = &self.resultat
                                {
                                    issue = Some(Issue::Ajouter(image.clone()));
                                }
                            }
                            Reponse::Annuler => {
                                if composants::bouton_secondaire(ui, tr().commun.annuler).clicked()
                                {
                                    issue = Some(Issue::Annuler);
                                }
                            }
                            Reponse::Autre => {}
                        }
                    }
                });
            });
        if issue.is_none() && modal.should_close() {
            issue = Some(Issue::Annuler);
        }
        issue
    }
}

/// Le damier qui dit, sous un tampon, où il est transparent.
fn damier(peintre: &egui::Painter, zone: Rect) {
    let pas = 10.0;
    peintre.rect_filled(zone, CornerRadius::same(4), Color32::from_gray(250));
    let (colonnes, rangees) = (
        (zone.width() / pas).ceil() as i32,
        (zone.height() / pas).ceil() as i32,
    );
    for y in 0..rangees {
        for x in 0..colonnes {
            if (x + y) % 2 == 0 {
                continue;
            }
            let min = zone.min + Vec2::new(x as f32 * pas, y as f32 * pas);
            let case = Rect::from_min_size(min, Vec2::splat(pas)).intersect(zone);
            peintre.rect_filled(case, CornerRadius::ZERO, Color32::from_gray(222));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dossier_d_essai(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "capture-craft-tampons-{}-{nom}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&d);
        d
    }

    fn image(l: u32, h: u32) -> ImageRvba {
        let mut octets = Vec::new();
        for i in 0..l * h {
            octets.extend_from_slice(&[200, (i % 256) as u8, 40, 255]);
        }
        ImageRvba::new(l, h, octets).unwrap()
    }

    #[test]
    fn les_standards_ont_un_nom_et_un_dessin_chacun() {
        let s = standards();
        assert_eq!(s.len(), icones().len() + ENCREURS.len());
        let mut noms: Vec<&str> = s.iter().map(|m| m.nom.as_str()).collect();
        noms.sort_unstable();
        noms.dedup();
        assert_eq!(noms.len(), s.len());
    }

    #[test]
    fn un_tampon_range_se_relit_et_ne_remplace_pas_son_voisin() {
        let d = dossier_d_essai("ranger");
        let a = ranger(&d, "logo de l'équipe", &image(4, 2)).unwrap();
        let b = ranger(&d, "logo de l'équipe", &image(3, 3)).unwrap();
        assert_ne!(a.fichier, b.fichier);
        assert_eq!(a.nom, "logo-de-l-équipe");
        assert_eq!(b.nom, "logo-de-l-équipe-2");
        let (miens, echecs) = lire_les_miens(&d);
        assert!(echecs.is_empty(), "{echecs:?}");
        assert_eq!(miens.len(), 2);
        // Aucun fichier provisoire ne reste.
        let restes: Vec<_> = fs::read_dir(&d)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with('.'))
            .collect();
        assert!(restes.is_empty());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn un_dossier_absent_n_a_aucun_tampon_et_une_image_illisible_se_dit() {
        let d = dossier_d_essai("illisible");
        assert!(lire_les_miens(&d).0.is_empty());
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("casse.png"), b"pas un png").unwrap();
        fs::write(d.join("notes.txt"), b"ignore").unwrap();
        ranger(&d, "bon", &image(2, 2)).unwrap();
        let (miens, echecs) = lire_les_miens(&d);
        assert_eq!(miens.len(), 1);
        assert_eq!(echecs.len(), 1);
        assert!(echecs[0].contains("casse.png"), "{echecs:?}");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn importer_reecrit_le_png_et_refuse_une_image_vide() {
        let d = dossier_d_essai("importer");
        fs::create_dir_all(&d).unwrap();
        let source = d.join("Mon Logo.png");
        fs::write(&source, encoder_png(&image(5, 5)).unwrap()).unwrap();
        let modele = importer(&d.join("tampons"), &source).unwrap();
        assert_eq!(modele.nom, "Mon-Logo");
        let transparente = d.join("vide.png");
        fs::write(
            &transparente,
            encoder_png(&ImageRvba::new(2, 2, vec![0; 16]).unwrap()).unwrap(),
        )
        .unwrap();
        let refus = importer(&d.join("tampons"), &transparente).unwrap_err();
        assert!(refus.contains("transparente"), "{refus}");
        let _ = fs::remove_dir_all(&d);
    }

    /// Ce qu'un masque cache reste caché dans un tampon détouré : le morceau se prend sur
    /// l'image annotée, pas sur l'origine. Le cadre, lui, n'y entre pas : sa marge décalerait
    /// la zone tracée sur la capture.
    #[test]
    fn le_morceau_a_detourer_est_l_image_masquee_sans_son_cadre() {
        let (l, h) = (40u32, 30u32);
        let mut octets = Vec::new();
        for i in 0..l * h {
            octets.extend_from_slice(&[230, (i % 200) as u8, 40, 255]);
        }
        let png = encoder_png(&ImageRvba::new(l, h, octets).unwrap()).unwrap();
        let (mut document, _) = Document::nouveau("capture.png", &png).unwrap();
        let origine = OrigineChargee::charger(&document.origine, &png).unwrap();
        let noir = ccraft_coeur::Couleur::opaque(0, 0, 0);
        document.annotations.push(ccraft_coeur::Annotation::Masque {
            zone: ccraft_coeur::ZoneMasque::Rectangle(RectPx {
                x: 10,
                y: 10,
                largeur: 10,
                hauteur: 10,
            }),
            motif: ccraft_coeur::GenreMasque::Aplat { couleur: noir },
        });
        document.cadre = Some(ccraft_coeur::Cadre {
            marge: 24,
            fond: Some(ccraft_coeur::Couleur::opaque(255, 255, 255)),
            ..Default::default()
        });
        let zone = RectPx {
            x: 5,
            y: 5,
            largeur: 20,
            hauteur: 20,
        };
        let morceau = morceau_a_detourer(&origine, &document, zone).unwrap();
        assert_eq!((morceau.largeur(), morceau.hauteur()), (20, 20));
        let pixel = |x: u32, y: u32| {
            let i = ((y * morceau.largeur() + x) * 4) as usize;
            &morceau.octets()[i..i + 4]
        };
        // Le pixel (12, 12) de la capture, sous le masque, est noir ; (6, 6) est l'origine.
        assert_eq!(pixel(7, 7), &[0, 0, 0, 255]);
        let i = ((6 * l + 6) * 4) as usize;
        assert_eq!(pixel(1, 1), &origine_octet(&png)[i..i + 4]);
    }

    /// La zone se trace en coordonnées de l'image d'origine. Une capture rognée — et toute
    /// capture sur l'écran figé, dont la zone est un rognage de l'écran — doit donner le même
    /// morceau que la capture entière, pas celui d'à côté.
    #[test]
    fn le_morceau_a_detourer_d_une_capture_rognee_est_celui_qu_on_a_trace() {
        let (l, h) = (40u32, 30u32);
        let octets = (0..l * h)
            .flat_map(|i| [(i % l) as u8, (i / l) as u8, 40, 255])
            .collect();
        let png = encoder_png(&ImageRvba::new(l, h, octets).unwrap()).unwrap();
        let (mut document, _) = Document::nouveau("capture.png", &png).unwrap();
        let origine = OrigineChargee::charger(&document.origine, &png).unwrap();
        let zone = RectPx {
            x: 24,
            y: 18,
            largeur: 8,
            hauteur: 6,
        };
        let entier = morceau_a_detourer(&origine, &document, zone).unwrap();
        document.rognage = Some(RectPx {
            x: 10,
            y: 12,
            largeur: 25,
            hauteur: 15,
        });
        let rogne = morceau_a_detourer(&origine, &document, zone).unwrap();
        assert_eq!((rogne.largeur(), rogne.hauteur()), (8, 6));
        assert_eq!(&rogne.octets()[..4], &[24, 18, 40, 255]);
        assert_eq!(rogne.octets(), entier.octets());
    }

    fn origine_octet(png: &[u8]) -> Vec<u8> {
        decoder_png(png).unwrap().image.octets().to_vec()
    }

    #[test]
    fn le_dialogue_detoure_ce_que_la_zone_montre() {
        // Un carré rouge sur du blanc : le dialogue en tire le carré seul.
        let mut octets = Vec::new();
        for y in 0..20u32 {
            for x in 0..30u32 {
                let rouge = (10..18).contains(&x) && (5..12).contains(&y);
                octets.extend_from_slice(if rouge {
                    &[229, 72, 77, 255]
                } else {
                    &[255; 4]
                });
            }
        }
        let zone = RectPx {
            x: 0,
            y: 0,
            largeur: 30,
            hauteur: 20,
        };
        let mut dialogue = Detourage::nouveau(ImageRvba::new(30, 20, octets).unwrap(), zone);
        let png = dialogue.png(&egui::Context::default()).unwrap();
        let image = decoder_png(&png).unwrap().image;
        assert_eq!((image.largeur(), image.hauteur()), (8, 7));
    }
}
