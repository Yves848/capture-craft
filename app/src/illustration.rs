//! Outils de simplification. Les propositions restent dans une copie locale
//! jusqu'à acceptation. Un changement complet entre dans l'historique de
//! l'éditeur en une seule opération.
mod styles;
#[cfg(test)]
mod tests;
mod toile;
use crate::{
    actualisation::Prise,
    apparence,
    appli::partage,
    composants,
    configuration::Partage,
    dialogues::{self, Demande, Dialogue, Place},
    formulaire::Decimales,
    langue::tr,
    modele::nom_outil,
    styles::outil_de,
};
use ccraft_coeur::{
    Couleur, Document, Point, RectPx, SortieDeLImage,
    illustration::{self, Forme, Illustration, Objet, RefusSvg, Role, Style},
};
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};
use std::sync::mpsc::{self, Receiver, TryRecvError};

pub enum Issue {
    Annuler,
    Exclure,
    Appliquer(Option<Illustration>),
}
/// Ce qui s'oppose au SVG.
enum Refus {
    /// Le profil, le filigrane, l'accord manquant : le bouton est grisé, et sa bulle le dit.
    Session(String),
    /// Des éléments du document : le bouton répond et les nomme.
    Elements(String),
}
struct Resultat {
    objets: Vec<Objet>,
    lecture: bool,
    palette: [Couleur; 5],
}
#[derive(Default)]
struct Vue {
    tuiles: Vec<(Rect, egui::TextureHandle)>,
    debut: Option<(Point, bool)>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Affichage {
    Originale,
    Commune,
    #[default]
    Variante,
}
pub struct Atelier {
    pub prise: Prise,
    pub courant: Illustration,
    passe: Vec<Illustration>,
    futur: Vec<Illustration>,
    selection: Vec<u64>,
    outil: Option<Forme>,
    encre: usize,
    vue_choisie: Affichage,
    /// Ce que partagent les étapes d'un guide qui montrent la même capture. Elle se regarde ;
    /// seule la variante se modifie.
    pub(crate) commune: Option<Illustration>,
    zoom: f32,
    vue: Vue,
    analyse: Option<Receiver<Result<Resultat, String>>>,
    suggestions: Vec<Objet>,
    palette: Option<[Couleur; 5]>,
    message: Option<String>,
    dialogue: Option<Dialogue<(String, u64)>>,
    styles: styles::Catalogue,
    /// L'auteur a préféré garder les réglages d'une version dépassée de son préréglage.
    ancien_garde: bool,
    /// Un réglage se tire encore : ses nuances successives ne font qu'un pas.
    geste: bool,
    /// Quitter jetterait des formes : la question est posée.
    quitter: bool,
}
fn nom(f: Forme) -> &'static str {
    let t = &tr().illustration;
    match f {
        Forme::Barre => t.barre,
        Forme::Aplat => t.aplat,
        Forme::Arrondi => t.arrondi,
        Forme::Disque => t.disque,
        Forme::Image => t.image,
        Forme::Plus => t.plus,
    }
}
/// Le style garde les en-têtes : celui-ci n'est pas la cible d'une étape.
fn est_un_entete_garde(o: &Objet, style: &Style) -> bool {
    o.role == Role::Entete && style.garder_entetes
}
impl Atelier {
    pub fn nouveau(prise: Prise, c: &Partage) -> Self {
        let styles = styles::Catalogue::ouvrir(c, prise.prive);
        let courant = prise
            .document
            .illustration
            .clone()
            .unwrap_or_else(|| Illustration {
                style: styles.associe().unwrap_or_default(),
                ..Default::default()
            });
        Self {
            prise,
            courant,
            passe: vec![],
            futur: vec![],
            selection: vec![],
            outil: Some(Forme::Barre),
            encre: 2,
            vue_choisie: Affichage::default(),
            commune: None,
            zoom: 1.,
            vue: Default::default(),
            analyse: None,
            suggestions: vec![],
            palette: None,
            message: None,
            dialogue: None,
            styles,
            ancien_garde: false,
            geste: false,
            quitter: false,
        }
    }
    /// La question de quitter est à l'écran.
    pub fn en_question(&self) -> bool {
        self.quitter
    }
    pub fn demander_a_quitter(&mut self) {
        self.quitter = true;
    }
    #[cfg(test)]
    pub fn changer_pour_l_essai(&mut self) {
        self.modifier(|i, _| i.style.garder_entetes ^= true);
    }
    /// L'auteur a changé quelque chose depuis l'ouverture.
    pub(crate) fn commence(&self) -> bool {
        !self.passe.is_empty()
    }
    fn document(&self) -> Document {
        let mut d = self.prise.document.clone();
        d.illustration = if self.courant.objets.is_empty() {
            None
        } else {
            Some(self.courant.clone())
        };
        d
    }
    fn invalider_vue(&mut self) {
        self.vue = Vue::default();
        self.selection
            .retain(|id| self.courant.objets.iter().any(|o| o.id == *id));
    }
    pub(crate) fn modifier(&mut self, f: impl FnOnce(&mut Illustration, &[u64])) {
        self.changer(f, false);
    }
    /// `tire` : le changement vient d'un réglage qui se tire. Tant que la souris ne l'a pas
    /// lâché, il remplace le pas en cours. Chaque nuance traversée prenait sinon l'un des 64
    /// pas, et chassait les formes tracées avant elle.
    fn changer(&mut self, f: impl FnOnce(&mut Illustration, &[u64]), tire: bool) {
        let mut suite = self.courant.clone();
        f(&mut suite, &self.selection);
        if suite == self.courant {
            return;
        }
        if suite
            .verifier(
                self.prise.document.origine.largeur,
                self.prise.document.origine.hauteur,
            )
            .is_err()
        {
            self.message = Some(tr().illustration.indisponible.into());
            return;
        }
        let style_change = suite.style != self.courant.style;
        suite.approbation = None;
        let avant = std::mem::replace(&mut self.courant, suite);
        if !(tire && self.geste) {
            self.passe.push(avant);
            if self.passe.len() > 64 {
                self.passe.remove(0);
            }
        }
        self.geste = tire;
        // La question portait sur ce qu'il y avait avant : elle se repose.
        self.quitter = false;
        self.futur.clear();
        if style_change {
            self.suggestions.clear();
            self.analyse = None;
        }
        self.invalider_vue();
        self.vue_choisie = Affichage::Variante;
        self.message = None;
    }
    /// Prend les réglages d'un préréglage ou d'une série. Ce qu'ils ne changent pas à l'image se
    /// dit : l'accord tombe quand même.
    pub(crate) fn restyler(&mut self, style: &Style) {
        let t = &tr().illustration;
        let avant = self.courant.clone();
        self.modifier(|i, _| i.restyler(style));
        let i = &self.courant;
        if i.objets.is_empty() {
            self.message = Some(t.style_a_detecter.into());
        } else if i.style != avant.style
            && i.objets == avant.objets
            && i.style.palette == avant.style.palette
        {
            self.message = Some(t.style_sans_effet.into());
        }
    }
    fn annuler(&mut self, retablir: bool) {
        let (source, cible) = if retablir {
            (&mut self.futur, &mut self.passe)
        } else {
            (&mut self.passe, &mut self.futur)
        };
        if let Some(i) = source.pop() {
            cible.push(std::mem::replace(&mut self.courant, i));
            self.quitter = false;
            self.invalider_vue();
            self.message = None;
            self.suggestions.clear();
            self.analyse = None;
        }
    }
    pub fn detecter(&mut self, c: &Partage, ctx: &egui::Context) {
        let p = self.prise.clone();
        let style = self.courant.style.clone();
        let langue = c.langue_du_texte();
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        let hote = ctx.viewport_id();
        self.suggestions.clear();
        self.message = None;
        self.analyse = Some(rx);
        let _ = std::thread::Builder::new()
            .name("simplifier".into())
            .spawn(move || {
                let calcul = || {
                    let image = illustration::analyse(&p.document, &p.origine()?)
                        .map_err(|e| e.to_string())?;
                    let palette = illustration::palette(&p.document, &image);
                    let texte = crate::lecture::lire_les_mots(&image, langue.as_deref());
                    let lecture = texte.is_ok();
                    let objets = illustration::propositions(
                        &p.document,
                        &image,
                        &texte.unwrap_or_default(),
                        &style,
                    );
                    Ok(Resultat {
                        objets,
                        lecture,
                        palette,
                    })
                };
                let _ = tx.send(calcul());
                ctx.request_repaint_of(hote);
            });
    }
    fn recevoir(&mut self) {
        let Some(rx) = &self.analyse else { return };
        let t = &tr().illustration;
        match rx.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) | Ok(Err(_)) => {
                self.message = Some(t.indisponible.into())
            }
            Ok(Ok(r)) => {
                self.palette = Some(r.palette);
                let cadres: Vec<_> = (r.objets.iter().chain(&self.courant.objets))
                    .map(|o| o.cadre)
                    .collect();
                let vues = illustration::viser(&self.prise.document, &cadres);
                self.suggestions = r
                    .objets
                    .into_iter()
                    .filter(|o| {
                        !self
                            .courant
                            .objets
                            .iter()
                            .any(|a| illustration::touche(o.cadre, a.cadre))
                    })
                    .collect();
                if !r.lecture {
                    self.message = Some(t.ocr.into())
                } else if self.suggestions.is_empty() {
                    self.message = Some(t.aucune.into());
                } else if self.courant.style.garder_cibles && vues.sans_forme > 0 {
                    self.message = Some(t.sans_forme.into());
                }
            }
        }
        self.analyse = None;
    }
    /// Fait des formes du moment l'illustration commune. Ce que montre cette seule étape y
    /// redevient simplifié : chacune des autres gardera sa propre cible.
    pub(crate) fn partager(&mut self) -> Illustration {
        let mut commune = self.courant.clone();
        for (o, visee) in commune.objets.iter_mut().zip(self.visees().formes) {
            o.conserve &= !visee || est_un_entete_garde(o, &self.courant.style);
        }
        self.commune = Some(commune.clone());
        self.vue = Vue::default();
        commune
    }
    fn visees(&self) -> illustration::Visees {
        let cadres: Vec<_> = self.courant.objets.iter().map(|o| o.cadre).collect();
        illustration::viser(&self.prise.document, &cadres)
    }
    /// Garde le détail de ce que montrent les annotations de l'étape, et simplifie ce qu'elles
    /// ne montrent plus. Les en-têtes et les repères de l'illustration commune restent.
    pub(crate) fn garder_les_cibles(&mut self) {
        let vues = self.visees();
        let communs: Vec<_> = (self.commune.iter().flat_map(|i| &i.objets))
            .filter(|o| o.conserve)
            .map(|o| o.cadre)
            .collect();
        let mut liberees = 0;
        self.modifier(|i, _| {
            for (o, visee) in i.objets.iter_mut().zip(&vues.formes) {
                let garde = *visee
                    || o.conserve && est_un_entete_garde(o, &i.style)
                    || communs.contains(&o.cadre);
                liberees += usize::from(o.conserve && !garde);
                o.conserve = garde;
            }
        });
        let t = &tr().illustration;
        let mut dit = vec![];
        if liberees > 0 {
            dit.push((t.cibles_liberees)(liberees));
        }
        if vues.sans_forme > 0 {
            dit.push(t.sans_forme.into());
        }
        self.message = (!dit.is_empty()).then(|| dit.join(" "));
    }
    fn accepter(&mut self, choix: Option<usize>) {
        let objets = if let Some(i) = choix {
            vec![self.suggestions.remove(i)]
        } else {
            std::mem::take(&mut self.suggestions)
        };
        self.modifier(|i, _| {
            let mut id = i.prochain_id();
            for mut o in objets {
                o.id = id;
                id = id.saturating_add(1);
                i.objets.push(o);
            }
        });
    }
    fn regler(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().illustration;
        ui.strong(t.palette);
        let mut palette = self.courant.style.palette;
        ui.horizontal(|ui| {
            for (indice, couleur) in palette.iter_mut().enumerate() {
                let mut rgb = [couleur.r, couleur.v, couleur.b];
                ui.vertical(|ui| {
                    if ui.color_edit_button_srgb(&mut rgb).changed() {
                        *couleur = Couleur::opaque(rgb[0], rgb[1], rgb[2]);
                    }
                    if ui
                        .selectable_label(self.encre == indice, format!("{}", indice + 1))
                        .clicked()
                    {
                        self.encre = indice;
                        self.modifier(|i, ids| {
                            for o in &mut i.objets {
                                if ids.contains(&o.id) {
                                    o.couleur = indice;
                                }
                            }
                        })
                    }
                });
            }
        });
        if palette != self.courant.style.palette {
            self.changer(|i, _| i.style.palette = palette, true);
        }
        if ui.button(t.extraire).clicked() {
            let couleurs = self.palette.or_else(|| {
                let image =
                    illustration::analyse(&self.prise.document, &self.prise.origine().ok()?)
                        .ok()?;
                Some(illustration::palette(&self.prise.document, &image))
            });
            if let Some(p) = couleurs {
                self.modifier(|i, _| i.style.palette = p);
            }
        }
        ui.separator();
        let style = self.courant.style.clone();
        let mut regle = style.clone();
        ui.collapsing(t.categories, |ui| {
            ui.add(egui::Slider::new(&mut regle.detail, 1..=3).text(t.detail));
            for (label, b) in [
                (t.textes, &mut regle.textes),
                (t.boutons, &mut regle.boutons),
                (t.images, &mut regle.images),
                (t.tableaux, &mut regle.tableaux),
                (t.entetes, &mut regle.garder_entetes),
                (t.cibles, &mut regle.garder_cibles),
            ] {
                ui.checkbox(b, label);
            }
            for (label, f) in [
                (t.textes, &mut regle.forme_texte),
                (t.boutons, &mut regle.forme_bouton),
                (t.images, &mut regle.forme_image),
            ] {
                egui::ComboBox::from_id_salt(label)
                    .selected_text(format!("{} · {}", label, nom(*f)))
                    .show_ui(ui, |ui| {
                        for forme in Forme::TOUTES {
                            ui.selectable_value(f, forme, nom(forme));
                        }
                    });
            }
        });
        if !self.prise.prive {
            ui.collapsing(t.styles, |ui| match self.styles.afficher(ui, c, &style) {
                Ok(styles::Choix::Rien) => {}
                Ok(styles::Choix::Appliquer(s)) => self.restyler(&s),
                Ok(styles::Choix::Enregistre) => {
                    self.message = Some(t.style_enregistre.into());
                }
                Err(()) => self.message = Some(t.echec.into()),
            });
        }
        if regle != style {
            // Les formes suivent le réglage qu'elles suivaient déjà, comme pour un préréglage.
            self.changer(|i, _| i.restyler(&regle), true);
        }
        if self.analyse.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                if ui.button(tr().commun.annuler).clicked() {
                    self.analyse = None;
                }
            });
        } else if composants::bouton_secondaire(ui, t.proposer).clicked() {
            self.detecter(c, ui.ctx());
        }
        if !self.suggestions.is_empty() {
            ui.label(format!("{} · {}", t.objets, self.suggestions.len()));
            if ui.button(t.accepter).clicked() {
                self.accepter(None);
            }
            if ui.button(t.ignorer).clicked() {
                self.suggestions.clear();
            }
            let mut retenue = None;
            egui::ScrollArea::vertical()
                .id_salt("propositions")
                .max_height(134.)
                .show(ui, |ui| {
                    for (i, o) in self.suggestions.iter().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(format!(
                                "{} · {} × {}",
                                nom(o.forme),
                                o.cadre.largeur,
                                o.cadre.hauteur
                            ));
                            if ui.button("+").on_hover_text(t.accepter).clicked() {
                                retenue = Some((i, true));
                            }
                            if ui.button("×").on_hover_text(t.ignorer).clicked() {
                                retenue = Some((i, false));
                            }
                        });
                    }
                });
            if let Some((i, oui)) = retenue {
                if oui {
                    self.accepter(Some(i))
                } else {
                    self.suggestions.remove(i);
                }
            }
        }
        ui.separator();
        self.objets(ui);
    }

    fn objets(&mut self, ui: &mut egui::Ui) {
        let t = &tr().illustration;
        ui.strong(format!("{} · {}", t.objets, self.courant.objets.len()));
        if self.courant.objets.iter().any(|o| o.a_revoir) {
            ui.colored_label(apparence::jetons().erreur, t.alerte);
        }
        if !self.selection.is_empty() {
            ui.horizontal_wrapped(|ui| {
                if ui.button(t.gauche).clicked() {
                    self.modifier(|i, ids| {
                        let x = i
                            .objets
                            .iter()
                            .filter(|o| ids.contains(&o.id))
                            .map(|o| o.cadre.x)
                            .min()
                            .unwrap_or(0);
                        for o in &mut i.objets {
                            if ids.contains(&o.id) {
                                o.cadre.x = x;
                            }
                        }
                    });
                }
                if ui.button(t.haut).clicked() {
                    self.modifier(|i, ids| {
                        let y = i
                            .objets
                            .iter()
                            .filter(|o| ids.contains(&o.id))
                            .map(|o| o.cadre.y)
                            .min()
                            .unwrap_or(0);
                        for o in &mut i.objets {
                            if ids.contains(&o.id) {
                                o.cadre.y = y;
                            }
                        }
                    });
                }
                let z = self.prise.document.zone_gardee();
                if ui.button(t.centrer).clicked() {
                    self.modifier(|i, ids| {
                        for o in &mut i.objets {
                            if ids.contains(&o.id) && o.cadre.largeur <= z.largeur {
                                o.cadre.x = z.x + (z.largeur - o.cadre.largeur) / 2;
                            }
                        }
                    });
                }
                let conserve = self
                    .courant
                    .objets
                    .iter()
                    .filter(|o| self.selection.contains(&o.id))
                    .all(|o| o.conserve);
                if ui
                    .button(if conserve { t.appliquer } else { t.conserver })
                    .clicked()
                {
                    self.modifier(|i, ids| {
                        for o in &mut i.objets {
                            if ids.contains(&o.id) {
                                o.conserve = !conserve;
                            }
                        }
                    })
                }
                if ui.button(t.verifier).clicked() {
                    self.modifier(|i, ids| {
                        for o in &mut i.objets {
                            if ids.contains(&o.id) {
                                o.a_revoir = false;
                            }
                        }
                    });
                }
                if ui.button(t.effacer).clicked() {
                    self.modifier(|i, ids| i.objets.retain(|o| !ids.contains(&o.id)));
                }
            });
        }
        if !self.courant.objets.is_empty() && ui.button(t.vider).clicked() {
            self.modifier(|i, _| i.objets.clear());
        }
        for o in &self.courant.objets {
            let marque = if o.a_revoir {
                "!"
            } else if o.conserve {
                "○"
            } else {
                "●"
            };
            if ui
                .selectable_label(
                    self.selection.contains(&o.id),
                    format!(
                        "{marque} {} · {} · {} × {}",
                        o.id,
                        nom(o.forme),
                        o.cadre.largeur,
                        o.cadre.hauteur
                    ),
                )
                .clicked()
            {
                if !ui.input(|e| e.modifiers.shift) {
                    self.selection.clear();
                }
                if self.selection.contains(&o.id) {
                    self.selection.retain(|id| *id != o.id)
                } else {
                    self.selection.push(o.id)
                }
                self.outil = None;
            }
        }
    }

    /// Pourquoi le SVG ne s'écrit pas : ce qui tient à la session d'abord, puis ce que l'auteur
    /// peut changer, et les éléments à retirer par leur nom.
    fn refus_du_svg(&self, c: &Partage, d: &Document) -> Option<Refus> {
        let t = &tr().illustration;
        let tampon = c.tampon(SortieDeLImage::Enregistrement);
        if self.prise.prive || c.profils().confidentiel() {
            return Some(Refus::Session(t.svg_prive.into()));
        }
        if tampon.alerte() || tampon.porte_un_filigrane() {
            return Some(Refus::Session(t.svg_filigrane.into()));
        }
        if tampon.reduit() {
            return Some(Refus::Session(t.svg_reduit.into()));
        }
        let mut a_valider = false;
        let mut elements: Vec<String> = vec![];
        for r in illustration::refus_svg(d) {
            let nom = match r {
                RefusSvg::Document(_) => return Some(Refus::Session(t.svg_invalide.into())),
                RefusSvg::SansPapierUni => return Some(Refus::Session(t.svg_papier.into())),
                RefusSvg::NonValidee => {
                    a_valider = true;
                    continue;
                }
                RefusSvg::Cadre => tr().outils.cadre.to_lowercase(),
                RefusSvg::Cotes => t.svg_cote.into(),
                RefusSvg::Annotation(a) if a.est_un_masque() => t.svg_masque.into(),
                RefusSvg::Annotation(a) => nom_outil(outil_de(&a)).to_lowercase(),
            };
            if !elements.contains(&nom) {
                elements.push(nom);
            }
        }
        // Les nommer d'abord : valider ne servirait à rien tant qu'ils sont là.
        if !elements.is_empty() {
            return Some(Refus::Elements((t.svg_elements)(&elements.join(", "))));
        }
        a_valider.then(|| Refus::Session(t.svg_a_valider.into()))
    }

    fn sortie(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().illustration;
        if let Some(((texte, generation), Some(f))) =
            dialogues::suivre(&mut self.dialogue, ui.ctx(), Place::Fenetre)
        {
            let intact = !self.prise.prive
                && generation == c.generation()
                && !c.profils().confidentiel()
                && illustration::svg(&self.document()).is_ok_and(|s| s == texte);
            // Le dialogue du système a déjà demandé s'il fallait remplacer.
            let ecrit = intact && crate::fichiers::ecrire(&f, texte.as_bytes()).is_ok();
            self.message = Some(if ecrit { t.termine } else { t.echec }.into());
        }
        let d = self.document();
        let valide = self.courant.validee(&d);
        if composants::bouton_principal(
            ui,
            None,
            if valide { t.pret } else { t.controle },
            !valide
                && !self.courant.objets.is_empty()
                && self.suggestions.is_empty()
                && self.analyse.is_none(),
            None,
            None,
        )
        .clicked()
        {
            let dit = if self.courant.valider(&d).is_err() {
                t.alerte
            } else {
                t.pret
            };
            self.message = Some(dit.into());
        }
        let refus = self.refus_du_svg(c, &d);
        let possible = self.dialogue.is_none() && !matches!(refus, Some(Refus::Session(_)));
        let mut bouton = ui.add_enabled(possible, egui::Button::new(t.svg));
        if let Some(Refus::Session(dit) | Refus::Elements(dit)) = &refus {
            bouton = bouton.on_hover_text(dit).on_disabled_hover_text(dit);
        }
        if bouton.clicked() {
            if let Some(Refus::Elements(dit)) = refus {
                self.message = Some(dit);
                return;
            }
            let controle = || {
                let image = self
                    .prise
                    .origine()?
                    .aplatir(&d)
                    .map_err(|e| e.to_string())?;
                partage::verifier_sortie(c, Some(&d), &image)
            };
            match (illustration::svg(&d), controle()) {
                (Ok(texte), Ok(())) => {
                    let mut demande = Demande::enregistrer(t.svg, "illustration.svg", "svg");
                    demande.filtre = Some(("svg".into(), &["svg"]));
                    self.dialogue = Some(Dialogue::nouveau(demande, (texte, c.generation())));
                }
                (_, Err(raison)) => self.message = Some(raison),
                (Err(_), _) => self.message = Some(t.echec.into()),
            }
        }
    }

    /// Un préréglage modifié depuis ne change pas l'illustration : l'auteur le décide ici.
    fn proposer_le_prereglage(&mut self, ui: &mut egui::Ui) {
        if self.prise.prive || self.ancien_garde || self.courant.objets.is_empty() {
            return;
        }
        let Some((nom, style)) = self.styles.remplacement(&self.courant.style) else {
            return;
        };
        let (question, style) = ((tr().illustration.style_change)(nom), style.clone());
        let t = &tr().illustration;
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(apparence::jetons().erreur, question);
            if ui.button(t.style_actuel).clicked() {
                self.restyler(&style);
            }
            if ui.button(t.style_garder).clicked() {
                self.ancien_garde = true;
            }
        });
    }

    pub fn afficher(&mut self, ui: &mut egui::Ui, c: &Partage, lot: bool) -> Option<Issue> {
        self.prise.prive |= c.profils().confidentiel();
        self.recevoir();
        let t = &tr().illustration;
        let j = apparence::jetons();
        let mut issue = None;
        ui.horizontal_wrapped(|ui| {
            ui.heading(t.titre);
            let variante = if self.commune.is_some() {
                t.variante_vue
            } else {
                t.simplifiee
            };
            for (vue, label) in [
                (Affichage::Originale, t.originale),
                (Affichage::Commune, t.commune_vue),
                (Affichage::Variante, variante),
            ] {
                if vue == Affichage::Commune && self.commune.is_none() {
                    continue;
                }
                if ui
                    .selectable_value(&mut self.vue_choisie, vue, label)
                    .changed()
                {
                    self.invalider_vue();
                }
            }
            let mut uni = self.courant.autonome;
            if ui.checkbox(&mut uni, t.autonome).changed() {
                self.modifier(|i, _| i.autonome = uni);
            }
            if ui
                .add_enabled(
                    !self.passe.is_empty(),
                    egui::Button::new(tr().editeur.annuler),
                )
                .clicked()
            {
                self.annuler(false);
            }
            if ui
                .add_enabled(
                    !self.futur.is_empty(),
                    egui::Button::new(tr().editeur.retablir),
                )
                .clicked()
            {
                self.annuler(true);
            }
        });
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.outil, None, t.choisir);
            for forme in Forme::TOUTES {
                if ui
                    .selectable_value(&mut self.outil, Some(forme), nom(forme))
                    .clicked()
                {
                    if !self.selection.is_empty() {
                        self.modifier(|i, ids| {
                            for o in &mut i.objets {
                                if ids.contains(&o.id) {
                                    o.forme = forme;
                                    o.role = Role::Manuel;
                                }
                            }
                        });
                        self.selection.clear();
                    }
                }
            }
            ui.add(
                egui::Slider::new(&mut self.zoom, 0.5..=6.)
                    .suffix("×")
                    .decimales(),
            );
        });
        ui.weak(t.avis);
        if illustration::conflit(&self.prise.document) {
            ui.colored_label(j.erreur, t.conflit);
        }
        if let Some(m) = &self.message {
            ui.label(m);
        }
        self.proposer_le_prereglage(ui);
        ui.separator();
        // La question prend la place de l'aide, sur une ligne plus haute.
        let pied = if self.quitter { 118. } else { 94. };
        let hauteur = (ui.available_height() - pied).max(95.);
        let largeur = ui.available_width();
        let commandes = if largeur < 680. { 200. } else { 278. };
        let (r, _) = ui.allocate_exact_size(Vec2::new(largeur, hauteur), Sense::hover());
        let gauche = Rect::from_min_max(r.min, Pos2::new(r.right() - commandes - 12., r.bottom()));
        let droite = Rect::from_min_max(Pos2::new(r.right() - commandes, r.top()), r.max);
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(gauche)
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| {
                ui.set_clip_rect(gauche.intersect(ui.clip_rect()));
                self.dessiner(ui, gauche.size());
            },
        );
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(droite)
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| {
                ui.set_clip_rect(droite.intersect(ui.clip_rect()));
                egui::ScrollArea::vertical()
                    .id_salt("outils-illustration")
                    .max_height(hauteur)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width((commandes - 16.).max(156.));
                        ui.spacing_mut().item_spacing = Vec2::new(6., 6.);
                        self.regler(ui, c);
                    });
            },
        );
        ui.separator();
        ui.horizontal_wrapped(|ui| {
            let quitter = if lot { t.lot_abandonner } else { t.quitter };
            let quitter = ui.add_enabled_ui(!self.quitter, |ui| {
                composants::bouton_secondaire(ui, quitter).clicked()
            });
            if quitter.inner {
                // La série demande elle-même : elle sait ce que les autres étapes perdraient.
                if lot || !self.commence() {
                    issue = Some(Issue::Annuler);
                } else {
                    self.quitter = true;
                }
            }
            if lot && ui.button(t.exclure).clicked() {
                issue = Some(Issue::Exclure);
            }
            self.sortie(ui, c);
            if ui
                .add_enabled(
                    self.suggestions.is_empty()
                        && self.analyse.is_none()
                        && self.dialogue.is_none(),
                    egui::Button::new(if lot { t.passer } else { t.retour }),
                )
                .clicked()
            {
                issue = Some(Issue::Appliquer(self.document().illustration));
            }
        });
        if self.quitter {
            if composants::question(
                ui,
                &mut self.quitter,
                t.quitter_question,
                t.quitter_oui,
                t.quitter_non,
            ) {
                issue = Some(Issue::Annuler);
            }
        } else {
            ui.weak(t.tracer);
        }
        if !ui.input(|i| i.pointer.any_down()) {
            self.geste = false;
        }
        issue
    }
}
