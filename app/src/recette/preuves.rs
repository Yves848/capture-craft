use super::*;
use crate::disque;
use ccraft_coeur::{diffusion::ligne_jira, encoder_png};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::fs;

fn erreur(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn maintenant() -> String {
    chrono::Local::now()
        .timestamp_nanos_opt()
        .unwrap_or_default()
        .to_string()
}

/// Un nouveau répertoire privé, jamais de fichier remplacé dans un ancien rapport. Quand le
/// système refuse, `refus` le dit dans la langue de l'interface ; la raison que `remplir`
/// donne lui-même passe telle quelle.
pub(crate) fn dossier_neuf(
    d: &Path,
    refus: &str,
    remplir: impl FnOnce(&Path) -> std::io::Result<()>,
) -> Result<(), String> {
    let mut constructeur = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        constructeur.mode(0o700);
    }
    #[cfg(not(unix))]
    let _ = &mut constructeur;
    let dire = |e: std::io::Error| {
        e.get_ref()
            .map_or_else(|| refus.into(), ToString::to_string)
    };
    constructeur.create(d).map_err(dire)?;
    if let Err(e) = remplir(d) {
        let _ = fs::remove_dir_all(d);
        return Err(dire(e));
    }
    Ok(())
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Archive {
    version: u8,
    date: String,
    systeme: String,
    plan: Plan,
    bilan: Bilan,
    dimensions: RectPx,
    reference: String,
    observation: String,
}
pub(super) struct Suivi {
    anciens: Vec<(PathBuf, Archive)>,
    pub(super) base: Option<usize>,
}
fn racine(c: &Partage, id: &str) -> Result<PathBuf, String> {
    Ok(c.fichier()?.with_file_name("recettes").join(id))
}
impl Suivi {
    pub fn charger(c: &Partage, id: &str, taille: RectPx) -> Self {
        let mut anciens = vec![];
        if !c.profils().confidentiel()
            && let Ok(dossier) = racine(c, id)
            && let Ok(entrees) = fs::read_dir(dossier)
        {
            let mut chemins = entrees.flatten().map(|e| e.path()).collect::<Vec<_>>();
            chemins.sort();
            for d in chemins.into_iter().rev().take(100) {
                let fichier = d.join("controle.json");
                if fs::metadata(&fichier).is_ok_and(|m| m.len() <= 4_000_000)
                    && let Ok(o) = fs::read(fichier)
                    && let Ok(a) = serde_json::from_slice::<Archive>(&o)
                    && a.version == 1
                    && a.dimensions == taille
                    && verifier_plan(&a.plan, taille).is_ok()
                    && fs::read(d.join("reference.png"))
                        .is_ok_and(|b| empreinte_sha256(&b) == a.reference)
                    && fs::read(d.join("observation.png"))
                        .is_ok_and(|b| empreinte_sha256(&b) == a.observation)
                {
                    anciens.push((d, a))
                }
            }
        }
        Self {
            anciens,
            base: None,
        }
    }
}
fn evolution(avant: Etat, apres: Etat) -> &'static str {
    use Etat::*;
    tr().recette.changements[match (avant, apres) {
        (NonVerifie, _) | (_, NonVerifie) => 2,
        (Ecart, Conforme | Tolere) => 0,
        (Conforme | Tolere, Ecart) => 1,
        _ => 3,
    }]
}
fn mesures(m: &Mesure, d: [i32; 2], echelle: f64) -> Vec<String> {
    let t = &tr().recette;
    let r = m.zone.cadre;
    let mut lignes = vec![format!("{} · {}", t.mesure[0], cadre(r))];
    if let Some(s) = m.observe {
        if matches!(
            m.zone.regle,
            Regle::Geometrie | Regle::Mobile | Regle::Dynamique
        ) {
            let x = s.x as i64 - r.x as i64;
            let y = s.y as i64 - r.y as i64;
            lignes.push(format!("{} · {}", t.mesure[1], cadre(s)));
            lignes.push(format!(
                "{} · {:+}, {:+} px",
                t.mesure[3],
                x + d[0] as i64,
                y + d[1] as i64
            ));
            lignes.push(format!(
                "{} · {x:+}, {y:+} px · {} / {} (1×)",
                t.mesure[2],
                (tr().commun.centiemes)((x as f64 / echelle) as f32),
                (tr().commun.centiemes)((y as f64 / echelle) as f32)
            ));
            lignes.push(format!(
                "{} · {:+} × {:+} px",
                t.contexte[5],
                s.largeur as i64 - r.largeur as i64,
                s.hauteur as i64 - r.hauteur as i64
            ));
        }
        lignes.push(format!("{} · {}", t.mesure[4], m.pixels));
        if m.zone.regle == Regle::Couleur {
            lignes.push(format!("{} · {}", t.mesure[5], m.canal))
        }
    }
    if let Some(raison) = m.motif {
        lignes.push(motif(raison).into())
    }
    lignes
}
/// Jira lit « # » comme une liste et « [0, 24] » comme un lien : son brouillon
/// prend la notation de Jira, comme celui d'une pièce jointe.
fn ticket(r: &Revue, p: &Plan, date: &str, destination: Destination) -> String {
    let t = &tr().recette;
    let b = &r.bilan;
    let jira = destination == Destination::Jira;
    let [titre, regle] = if jira { ["h2.", "h3."] } else { ["##", "###"] };
    let texte = |s: String| if jira { ligne_jira(&s) } else { s };
    let mut s = format!(
        "{titre} {}\n\n",
        texte(format!("{} — {}", t.controle, verdict(b.etat)))
    );
    for (nom, v) in [
        (t.contexte[0], std::env::consts::OS.to_owned()),
        (t.contexte[1], lisible(date)),
        (
            t.contexte[3],
            a_la_virgule(format_args!("{}× → {}×", p.echelles[0], p.echelles[1])),
        ),
        (t.translation, format!("{:?} px", b.translation)),
        (t.mesure[6], cadre(b.comparable)),
    ] {
        let _ = writeln!(s, "- {}", texte(format!("{nom} · {v}")));
    }
    if let Some(ab) = b.reperes {
        for (nom, p) in ["A", "B"].into_iter().zip(ab) {
            let _ = writeln!(s, "- {}", texte(format!("{nom} {p:?}")));
        }
    }
    for (n, m) in b.mesures.iter().enumerate() {
        let ligne = format!(
            "{} {} · {} · {} (±{})",
            t.contexte[2],
            n + 1,
            t.types[m.zone.regle as usize],
            verdict(m.etat),
            m.zone.tolerance
        );
        let _ = writeln!(s, "\n{regle} {}", texte(ligne));
        for ligne in mesures(m, b.translation, p.echelles[0]) {
            let _ = writeln!(s, "- {}", texte(ligne));
        }
    }
    if b.mesures.is_empty() {
        s.push_str(&texte(t.rien.into()))
    }
    s
}
/// La date gardée avec un contrôle, à la seconde et à l'heure d'ici.
fn lisible(date: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(date).map_or_else(
        |_| date.to_owned(),
        |d| {
            let d = d.with_timezone(&chrono::Local);
            format!("{} {}", d.format("%F"), d.format("%T"))
        },
    )
}
impl Atelier {
    fn autoriser(&self, c: &Partage) -> Result<&Revue, String> {
        let r = self.revue.as_ref().ok_or(tr().recette.perime)?;
        let b = self.b.as_ref().ok_or(tr().recette.attente)?;
        if c.profils().confidentiel() || self.generation != c.generation() {
            return Err(tr().recette.confidentiel.into());
        }
        partage::verifier_sortie(c, self.a.document.as_ref(), &r.reference)?;
        partage::verifier_sortie(c, b.document.as_ref(), &r.observation)?;
        if self.generation != c.generation() {
            return Err(tr().recette.perime.into());
        }
        Ok(r)
    }
    pub(super) fn exporter(&self, c: &Partage, dossier: &Path) -> Result<PathBuf, String> {
        let r = self.autoriser(c)?;
        let a = encoder_png(&r.reference).map_err(erreur)?;
        let b = encoder_png(&r.observation).map_err(erreur)?;
        let dessin = annoter(r);
        partage::verifier_sortie(c, None, &dessin)?;
        let preuve = encoder_png(&dessin).map_err(erreur)?;
        let meta = Archive {
            version: 1,
            date: self.date.clone(),
            systeme: std::env::consts::OS.to_string(),
            plan: self.plan.clone(),
            bilan: r.bilan.clone(),
            dimensions: entier(&r.reference),
            reference: empreinte_sha256(&a),
            observation: empreinte_sha256(&b),
        };
        let json = serde_json::to_vec_pretty(&meta).map_err(erreur)?;
        let texte = ticket(r, &self.plan, &self.date, self.destination);
        let brouillon = if self.destination == Destination::Jira {
            "ticket.txt"
        } else {
            "ticket.md"
        };
        let d = dossier.join(format!("recette-{}", maintenant()));
        if self.generation != c.generation() {
            return Err(tr().recette.perime.into());
        }
        dossier_neuf(&d, tr().instant.destination, |dir| {
            for (nom, octets) in [
                ("reference.png", a.as_slice()),
                ("observation.png", &b),
                ("ecarts.png", &preuve),
                (brouillon, texte.as_bytes()),
                ("controle.json", &json),
            ] {
                disque::ecrire(&dir.join(nom), octets)?;
            }
            if self.generation != c.generation() {
                return Err(std::io::Error::other(tr().recette.perime));
            }
            Ok(())
        })?;
        Ok(d)
    }
    fn garder(&mut self, c: &Partage) -> Result<(), String> {
        if self.generation != c.generation() || c.profils().confidentiel() {
            return Err(tr().recette.confidentiel.into());
        }
        let d = racine(c, &self.empreinte)?;
        fs::create_dir_all(&d).map_err(erreur)?;
        self.exporter(c, &d)?;
        self.suivi = Suivi::charger(c, &self.empreinte, entier(&self.a.image));
        self.suivi.base = Some(0);
        Ok(())
    }
    pub(super) fn resultats(&mut self, ui: &mut egui::Ui, c: &Partage) {
        let t = &tr().recette;
        let ctx = ui.ctx().clone();
        if let Some(r) = &self.revue {
            let b = &r.bilan;
            ui.heading(verdict(b.etat));
            ui.label(format!("{} · {:?} px", t.translation, b.translation));
            ui.small(format!("{} · {}", t.mesure[6], cadre(b.comparable)));
            let precedent = self
                .suivi
                .base
                .and_then(|n| self.suivi.anciens.get(n))
                .map(|(_, a)| a)
                .filter(|a| a.plan == self.plan);
            if let Some(a) = precedent {
                ui.strong(evolution(a.bilan.etat, b.etat));
            }
            if b.mesures.is_empty() {
                ui.label(t.rien);
            } else {
                let n = b.mesures.len();
                ui.horizontal_wrapped(|ui| {
                    if ui.button("‹").clicked() {
                        self.choix = (self.choix + n - 1) % n
                    }
                    ui.label(format!("{} / {}", self.choix + 1, n));
                    if ui.button("›").clicked() {
                        self.choix = (self.choix + 1) % n
                    }
                });
                let m = &b.mesures[self.choix];
                ui.strong(format!(
                    "{} · {} (±{})",
                    t.types[m.zone.regle as usize],
                    verdict(m.etat),
                    m.zone.tolerance
                ));
                for ligne in mesures(m, b.translation, self.plan.echelles[0]) {
                    ui.label(ligne);
                }
                if let Some(ancien) =
                    precedent.and_then(|a| a.bilan.mesures.iter().find(|v| v.zone == m.zone))
                {
                    ui.label(evolution(ancien.etat, m.etat));
                }
            }
            ui.separator();
            ui.label(t.alerte);
            ui.horizontal_wrapped(|ui| {
                ui.label(tr().diffusion.cible);
                for d in [Destination::GitLab, Destination::GitHub, Destination::Jira] {
                    ui.selectable_value(&mut self.destination, d, d.nom());
                }
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button(t.ticket).clicked() {
                    self.message = self
                        .autoriser(c)
                        .and_then(|r| {
                            plateforme::copier_texte(
                                &ctx,
                                &ticket(r, &self.plan, &self.date, self.destination),
                            )
                        })
                        .map_or_else(|e| e, |_| t.copie.into());
                }
                if bouton(ui, t.rapport, self.dialogue.is_none()) {
                    self.dialogue = Some(Dialogue::nouveau(
                        Demande::dossier(t.rapport),
                        Fichier::Preuves,
                    ))
                }
                if ui.button(t.garder).clicked() {
                    self.message = self.garder(c).map_or_else(|e| e, |_| t.fait.into());
                }
            });
        } else if self.calcul.is_none() {
            ui.label(if self.b.is_some() {
                t.perime
            } else {
                t.attente
            });
        }
        if ui.button(t.rejouer).clicked() {
            self.demander(&ctx, self.derniere_cible.clone(), true);
        }
        ui.separator();
        ui.strong(t.historique);
        for (n, (chemin, a)) in self.suivi.anciens.iter().enumerate() {
            ui.push_id(n, |ui| {
                ui.label(format!("{} · {}", lisible(&a.date), verdict(a.bilan.etat)));
                if ui
                    .selectable_label(self.suivi.base == Some(n), t.reprendre)
                    .clicked()
                {
                    self.plan = a.plan.clone();
                    self.choisie = None;
                    self.suivi.base = Some(n);
                    self.points = a.bilan.reperes.map_or([None; 2], |ab| ab.map(Some));
                }
                if ui.small_button(t.ouvrir_dossier).clicked()
                    && let Err(e) = plateforme::ouvrir_dossier(chemin)
                {
                    self.message = e
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::decoder_png;
    fn source(f: &str, c: &Partage) -> Source {
        Source::fichier(&Path::new("../essai/recette").join(f), c).unwrap()
    }
    fn essai() -> (PathBuf, Partage, Atelier) {
        let dir =
            std::env::temp_dir().join(format!("recette-{}-{}", std::process::id(), maintenant()));
        fs::create_dir_all(&dir).unwrap();
        let c = Partage::depuis(Ok(dir.join("configuration.json")));
        let mut a = Atelier::nouveau(source("reference.png", &c), &c);
        a.plan.zones.push(Zone {
            cadre: RectPx {
                x: 40,
                y: 224,
                largeur: 520,
                hauteur: 60,
            },
            regle: Regle::Geometrie,
            tolerance: 2,
        });
        a.observer(source("livraison.png", &c));
        (dir, c, a)
    }
    /// « Bords incertains. Ajuste la zone » : l'ajustement reste celui de la règle choisie.
    #[test]
    fn une_regle_choisie_se_corrige_au_clavier_et_en_retracant() {
        let (d, _, mut a) = essai();
        let t = &tr().recette;
        let choisir = format!("1 · {}", t.types[Regle::Geometrie as usize]);
        let mut f = crate::composants::banc::Fenetre::nouvelle();
        f.cliquer(&choisir, |ui| a.zones(ui));
        a.selection.hauteur = 61;
        f.passe(vec![], |ui| a.zones(ui));
        assert!(f.affiche(t.actualiser) && !f.affiche(t.ajouter));
        f.cliquer(t.actualiser, |ui| a.zones(ui));
        assert_eq!((a.plan.zones.len(), a.plan.zones[0].cadre.hauteur), (1, 61));
        // Retracée sur le même composant, c'est toujours elle ; ailleurs, une autre règle.
        a.selection = RectPx {
            x: 38,
            y: 222,
            ..a.selection
        };
        f.passe(vec![], |ui| a.zones(ui));
        assert!(f.affiche(t.actualiser));
        let ailleurs = RectPx {
            x: 440,
            y: 140,
            largeur: 100,
            hauteur: 36,
        };
        a.selection = ailleurs;
        f.cliquer(t.ajouter, |ui| a.zones(ui));
        assert_eq!(a.plan.zones.len(), 2);
        // La règle ajoutée est la règle choisie, même quand on en retire une autre.
        a.selection.largeur = 90;
        f.cliquer(t.actualiser, |ui| a.zones(ui));
        assert_eq!(a.plan.zones[1].cadre.largeur, 90);
        f.cliquer(t.retirer, |ui| a.zones(ui));
        assert_eq!(a.plan.zones.len(), 1);
        assert_eq!(a.plan.zones[0].cadre.largeur, 90);
        a.selection.largeur = 80;
        f.passe(vec![], |ui| a.zones(ui));
        assert!(f.affiche(t.actualiser));
        f.cliquer(t.retirer, |ui| a.zones(ui));
        assert!(a.plan.zones.is_empty() && f.affiche(t.ajouter));
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn l_historique_dit_l_heure_sans_fuseau_ni_nanosecondes() {
        let ici = chrono::Local::now();
        let attendu = format!("{} {}", ici.format("%F"), ici.format("%T"));
        assert_eq!(lisible(&ici.to_rfc3339()), attendu);
        assert_eq!(lisible("illisible"), "illisible");
    }
    fn calculer(a: &mut Atelier) {
        let b = &a.b.as_ref().unwrap().image;
        a.revue = Some(verifier(&a.a.image, b, &a.plan).unwrap());
    }
    #[test]
    fn le_ticket_distingue_le_mouvement_global_du_defaut_et_rejoue_la_correction() {
        let (d, c, mut a) = essai();
        calculer(&mut a);
        let b = &a.revue.as_ref().unwrap().bilan;
        assert_eq!(b.etat, Etat::Ecart);
        assert_eq!(b.translation, [0, 24]);
        assert_eq!(b.mesures[0].observe.unwrap().y, 236);
        a.garder(&c).unwrap();
        let p = a.suivi.anciens[0].0.clone();
        let avant = fs::read(p.join("reference.png")).unwrap();
        let t = fs::read_to_string(p.join("ticket.md")).unwrap();
        assert!(t.contains("+36 px") && t.contains("+12 px"));
        assert!(t.contains(" · 0,00 / 12,00 (1×)"), "{t}");
        assert!(t.contains(&format!(" · {}\n", lisible(&a.date))), "{t}");
        a.observer(source("correction.png", &c));
        assert!(a.exporter(&c, &d).is_err());
        calculer(&mut a);
        assert_eq!(a.revue.as_ref().unwrap().bilan.etat, Etat::Conforme);
        a.garder(&c).unwrap();
        assert_eq!(a.suivi.anciens.len(), 2);
        assert_eq!(fs::read(p.join("reference.png")).unwrap(), avant);
        fs::write(p.join("observation.png"), b"abc").unwrap();
        assert_eq!(
            Suivi::charger(&c, &a.empreinte, entier(&a.a.image))
                .anciens
                .len(),
            1
        );
        fs::remove_dir_all(d).unwrap();
    }
    /// Jira lit « ## » comme une liste numérotée et « [0, 24] » comme un lien.
    #[test]
    fn le_ticket_s_ecrit_dans_la_notation_de_sa_destination() {
        let (d, c, mut a) = essai();
        calculer(&mut a);
        let texte = |cible| ticket(a.revue.as_ref().unwrap(), &a.plan, "2026", cible);
        let titres = |t: &str, n2: &str, n3: &str| {
            let n = |debut: &str| t.lines().filter(|l| l.starts_with(debut)).count();
            (n(n2), n(n3), n("- ") > 8)
        };
        for cible in [Destination::GitLab, Destination::GitHub] {
            let t = texte(cible);
            assert_eq!(titres(&t, "## ", "### "), (1, 1, true), "{t}");
            assert!(t.contains("[0, 24] px"), "{t}");
        }
        let t = texte(Destination::Jira);
        assert_eq!(titres(&t, "h2. ", "h3. "), (1, 1, true), "{t}");
        assert!(!t.contains('#'), "{t}");
        assert!(t.contains(r"\[0, 24] px"), "{t}");
        assert_eq!(t.matches('[').count(), t.matches(r"\[").count(), "{t}");
        // Le fichier du dossier suit la même destination.
        for (cible, nom, absent) in [
            (Destination::Jira, "ticket.txt", "ticket.md"),
            (Destination::GitHub, "ticket.md", "ticket.txt"),
        ] {
            a.destination = cible;
            let dossier = a.exporter(&c, &d).unwrap();
            let ecrit = fs::read_to_string(dossier.join(nom)).unwrap();
            assert_eq!(
                ecrit.starts_with("h2. "),
                cible == Destination::Jira,
                "{ecrit}"
            );
            assert!(!dossier.join(absent).exists());
        }
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn les_deux_prises_du_rapport_cachent_les_informations_privees() {
        let (d, c, mut a) = essai();
        a.plan.calage = Calage::Manuel([0, 24]);
        a.plan.zones.push(Zone {
            cadre: RectPx {
                x: 460,
                y: 149,
                largeur: 80,
                hauteur: 36,
            },
            regle: Regle::Confidentielle,
            tolerance: 0,
        });
        calculer(&mut a);
        let dir = a.exporter(&c, &d).unwrap();
        for nom in ["reference.png", "observation.png", "ecarts.png"] {
            let i = decoder_png(&fs::read(dir.join(nom)).unwrap())
                .unwrap()
                .image;
            assert_eq!(i.pixel(482, 165), [27, 30, 42, 255]);
        }
        let mut profils = c.profils();
        profils.actif = ccraft_coeur::CONFIDENTIEL;
        c.enregistrer_les_profils(&profils).unwrap();
        assert!(a.exporter(&c, &d).is_err());
        assert!(a.garder(&c).is_err());
        assert!(!racine(&c, &a.empreinte).unwrap().exists());
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn annuler_ou_perdre_une_cible_invalide_la_preuve() {
        let (d, c, mut a) = essai();
        a.plan.calage = Calage::Manuel([0, 24]);
        calculer(&mut a);
        let ctx = egui::Context::default();
        a.demander(&ctx, None, false);
        a.recevoir(None, &c, &ctx);
        assert!(a.revue.is_none() && a.b.is_none());
        assert!(a.garder(&c).is_err());
        let cible = Cible {
            id: "1".into(),
            pid: 1,
            titre: String::new(),
            application: String::new(),
            cadre: [0., 0., 600., 364.],
        };
        assert!(prendre(cible).is_err());
        a.recevoir(Some(Err(tr().recette.limite.into())), &c, &ctx);
        assert!(a.incident.is_some() && a.revue.is_none());
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn le_zoom_de_lecture_ne_remplace_pas_un_etalonnage() {
        let (d, c, mut a) = essai();
        a.plan.echelles[1] = 1.25;
        a.zoom = 3.;
        a.observer(source("correction.png", &c));
        assert_eq!(a.plan.echelles[1], 1.25);
        a.densite_observation = Some(2.);
        let suivant = source("livraison.png", &c);
        let k = echelle(&suivant.image);
        a.observer(suivant);
        assert_eq!(a.plan.echelles[1], k);
        assert!(a.revue.is_none());
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn echec_sans_rapport_partiel_ni_remplacement() {
        let dir = std::env::temp_dir().join(format!("recette-{}", maintenant()));
        let raison = dossier_neuf(&dir, "refus", |p| {
            fs::write(p.join("a"), b"a")?;
            Err(std::io::Error::other("x"))
        });
        assert_eq!(raison, Err("x".into()));
        assert!(!dir.exists());
        let refus = dossier_neuf(&dir, "refus", |p| fs::write(p.join("absent/a"), b"a"));
        assert_eq!(refus, Err("refus".into()));
        assert!(!dir.exists());
        dossier_neuf(&dir, "refus", |p| fs::write(p.join("a"), b"a")).unwrap();
        let refus = dossier_neuf(&dir, "refus", |_| Ok(()));
        assert_eq!(refus, Err("refus".into()));
        assert_eq!(fs::read(dir.join("a")).unwrap(), b"a");
        fs::remove_dir_all(dir).unwrap()
    }
}
