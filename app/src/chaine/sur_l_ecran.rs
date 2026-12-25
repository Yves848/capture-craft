//! L'annotation sur l'écran figé, vue de la chaîne (issue #83, ADR 0060) : la session
//! s'ouvre dans la fenêtre de sélection de l'écran choisi, et la chaîne fait ce qu'elle
//! demande en finissant — ranger, copier, épingler.
//!
//! La panne silencieuse gardée ici : **un fichier qui porte plus que la zone**. Tout ce qui
//! s'écrit passe par [`APrendre::volante`], qui ne reçoit que ce que la session a détaché.
//! Et une sortie qui échoue laisse la session ouverte : c'est le seul endroit où l'annotation
//! existe.

use std::sync::{Arc, Mutex};

use ccraft_coeur::{Detachee, Document, Emprise, RectPx, SortieDeLImage};
use eframe::egui::{self, Pos2, ViewportCommand, ViewportId};

use super::{
    Chaine, Etat, Preparation, Rangee, Suite, ce_qui_detoure, fenetre_de_la_zone, provenance_de,
    retenir_la_zone, zone_en_points,
};
use crate::appli::Appli;
use crate::appli::sur_l_ecran::{Depart, Encadrement, Issue};
use crate::bibliotheque;
use crate::cadres::{self, Habillage};
use crate::capture;
use crate::epingle::Epingle;
use crate::langue::tr;
use crate::pile;
use crate::plateforme;
use crate::selection::{EcranFige, verrou};
use crate::volante::Volante;

/// La capture qu'on annote : son écran figé, et ce qu'on savait d'elle en la prenant.
pub(super) struct APrendre {
    preparation: Preparation,
    /// La zone telle qu'on l'a prise, et la fenêtre qu'on a choisie, s'il y en a une.
    zone: RectPx,
    choisie: Option<usize>,
}

impl APrendre {
    /// Ne garde, des écrans figés, que celui d'`indice` : les autres ne servent plus, et
    /// chacun pèse des dizaines de mégaoctets le temps qu'on annote. Rend aussi leurs cadres,
    /// dont une vignette a besoin.
    pub(super) fn nouvelle(
        mut preparation: Preparation,
        indice: usize,
        zone: RectPx,
        choisie: Option<usize>,
    ) -> Result<(APrendre, Vec<[f64; 4]>), Preparation> {
        if indice >= preparation.ecrans.len() {
            return Err(preparation);
        }
        let garde = preparation.ecrans.swap_remove(indice);
        let voisins = std::mem::replace(&mut preparation.ecrans, vec![garde])
            .iter()
            .filter_map(|fige| fige.ecran.cadre)
            .collect();
        preparation.ecran_du_pointeur = 0;
        let prise = APrendre {
            preparation,
            zone,
            choisie,
        };
        Ok((prise, voisins))
    }

    fn fige(&self) -> &EcranFige {
        &self.preparation.ecrans[0]
    }

    /// Le cadre que `habillage` pose sur `document`, avec et sans le détourage de la fenêtre
    /// choisie.
    pub(super) fn encadrement(&self, habillage: &Habillage, document: &Document) -> Encadrement {
        let fige = self.fige();
        let fenetre = self.choisie.and_then(|r| self.preparation.fenetres.get(r));
        let echelle = cadres::echelle_de_la_capture(fige.image.densite());
        let detouree = ce_qui_detoure(fige, fenetre, habillage, echelle);
        let d_office = habillage
            .cadre
            .as_ref()
            .and_then(|r| r.cadre(echelle, cadres::graine(document)));
        Encadrement {
            sans_detourage: detouree.is_some().then(|| d_office.clone()),
            cadre: cadres::composer(d_office, detouree),
        }
    }

    /// La capture à ranger : ce que la session a détaché de l'écran, la zone qu'elle en a
    /// prise, et d'où elle vient — la fenêtre choisie si l'on n'a pas changé sa zone, sinon
    /// celle que la zone montre le plus.
    pub(super) fn volante(&self, (detachee, zone): (Detachee, RectPx)) -> Result<Volante, String> {
        let choisie = self.choisie.filter(|_| zone == self.zone);
        let fenetre = fenetre_de_la_zone(&self.preparation, self.fige(), zone, choisie);
        let Document {
            cadre,
            annotations,
            reperes,
            ..
        } = detachee.document;
        let mut volante = Volante::nouvelle(
            detachee.origine.image(),
            self.preparation.quand,
            provenance_de(&self.preparation, fenetre),
            |_| cadre,
        )?;
        volante.document.annotations = annotations;
        volante.document.reperes = reperes;
        volante.document.valider().map_err(|e| e.to_string())?;
        retenir_la_zone(&self.preparation, 0, zone, choisie, &volante.document);
        Ok(volante)
    }
}

/// Où se pose l'image d'une zone de `ecran` pour la recouvrir, en points d'egui : `zone` en
/// pixels de son image, large de `largeur`, et `emprise` ce qu'un cadre y ajoute. `None` si
/// le système ne dit pas où est l'écran.
pub(super) fn a_sa_place(
    ecran: &capture::Ecran,
    largeur: u32,
    zone: RectPx,
    emprise: Emprise,
) -> Option<Pos2> {
    let [x, y, l, _] = ecran.cadre?;
    let unite = ecran.unite_par_point.max(0.1);
    let [x, y] = plateforme::vers_points([x, y], unite as f32);
    let par_pixel = (l / unite) as f32 / largeur.max(1) as f32;
    let decalage = egui::vec2(
        zone.x as f32 - emprise.x as f32,
        zone.y as f32 - emprise.y as f32,
    );
    Some(Pos2::new(x, y) + decalage * par_pixel)
}

/// L'éditeur de la session, partagé avec la fenêtre qui le montre.
struct EnCours {
    appli: Appli,
    issue: Option<Issue>,
}

/// La session en cours.
pub(super) struct Annotation {
    prise: APrendre,
    voisins: Vec<[f64; 4]>,
    suite: Suite,
    depuis_l_accueil: bool,
    partage: Arc<Mutex<EnCours>>,
    /// Les passes pendant lesquelles on lui donne encore le clavier : choisi au clavier,
    /// l'écran n'est pas toujours celui dont la fenêtre l'avait.
    focaliser: u32,
    /// « Quitter » attend sa réponse.
    quitter: bool,
}

impl Annotation {
    fn fenetre(&self) -> ViewportId {
        self.prise.fige().identifiant()
    }
}

impl Chaine {
    /// Ouvre la session d'annotation sur l'écran `indice`, dans la fenêtre où l'on vient de
    /// choisir `zone`. Ce qui l'en empêcherait ne perd pas la capture : elle se range.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn annoter_sur_l_ecran(
        &mut self,
        ctx: &egui::Context,
        preparation: Preparation,
        fond: Option<egui::TextureHandle>,
        indice: usize,
        zone: RectPx,
        choisie: Option<usize>,
        suite: Suite,
        depuis_l_accueil: bool,
    ) {
        let (prise, voisins) = match APrendre::nouvelle(preparation, indice, zone, choisie) {
            Ok(prise) => prise,
            Err(preparation) => {
                plateforme::fermer_la_selection();
                self.ranger(
                    ctx,
                    preparation,
                    indice,
                    zone,
                    choisie,
                    suite,
                    depuis_l_accueil,
                );
                return;
            }
        };
        let fige = prise.fige();
        let fenetre = provenance_de(
            &prise.preparation,
            fenetre_de_la_zone(&prise.preparation, fige, zone, choisie),
        );
        let depart = Depart {
            fenetre: fige.identifiant(),
            image: fige.image.clone(),
            fond,
            nom: bibliotheque::nom_de_la_capture(prise.preparation.quand, &fenetre),
            zone,
        };
        let habillage = self.configuration.habillage();
        let appli = Appli::sur_l_ecran(
            ctx,
            depart,
            |document| prise.encadrement(&habillage, document),
            self.configuration.clone(),
        );
        match appli {
            Ok(mut appli) => {
                if suite.confidentielle() {
                    appli.imposer_la_confidentialite();
                }
                plateforme::ne_garder_que(fige.ecran.rang);
                let fenetre = fige.identifiant();
                self.etat = Etat::SurLEcran(Box::new(Annotation {
                    prise,
                    voisins,
                    suite,
                    depuis_l_accueil,
                    partage: Arc::new(Mutex::new(EnCours { appli, issue: None })),
                    focaliser: 3,
                    quitter: false,
                }));
                ctx.request_repaint_of(fenetre);
                Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
                ctx.request_repaint();
            }
            Err(e) => {
                plateforme::fermer_la_selection();
                let preparation = prise.preparation;
                self.ranger(ctx, preparation, 0, zone, choisie, suite, depuis_l_accueil);
                self.signaler(e);
            }
        }
    }

    /// Montre la session pour cette passe, et fait ce qu'elle a demandé.
    pub(super) fn suivre_l_annotation(&mut self, ctx: &egui::Context) {
        let Etat::SurLEcran(annotation) = &mut self.etat else {
            return;
        };
        let fenetre = annotation.fenetre();
        let partage = Arc::clone(&annotation.partage);
        ctx.show_viewport_deferred(
            fenetre,
            annotation.prise.fige().constructeur(),
            move |ui, _| {
                let mut en_cours = verrou(&partage);
                if let Some(issue) = en_cours.appli.afficher_sur_l_ecran(ui) {
                    en_cours.issue = Some(issue);
                    ui.ctx().request_repaint_of(ViewportId::ROOT);
                }
            },
        );
        if annotation.focaliser > 0 {
            annotation.focaliser -= 1;
            plateforme::donner_le_clavier(ctx, fenetre);
            // La fenêtre est celle de la sélection : redessinée avant de recevoir la vue de la
            // session, elle garderait l'image de la sélection jusqu'au premier mouvement de la
            // souris. On la redemande donc une fois la vue en place.
            ctx.request_repaint_of(fenetre);
            Chaine::racine(ctx, ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint();
        }
        let (issue, attend) = {
            let mut en_cours = verrou(&annotation.partage);
            let attend = en_cours.appli.attend_une_reponse();
            (en_cours.issue.take(), attend)
        };
        match issue {
            Some(Issue::Abandonner) => self.fermer_l_annotation(ctx),
            Some(issue) => self.finir_l_annotation(ctx, issue),
            // On a répondu « Annuler » : on ne quitte plus.
            None if annotation.quitter && !attend => {
                annotation.quitter = false;
                self.quitter = false;
                self.relancer = false;
            }
            None => {}
        }
    }

    /// Une session est ouverte : « Quitter » lui demande d'abord de fermer, et elle pose sa
    /// question s'il y a quelque chose à perdre.
    pub(super) fn demander_a_l_annotation_de_fermer(&mut self, ctx: &egui::Context) {
        if let Etat::SurLEcran(annotation) = &mut self.etat {
            annotation.quitter = true;
            let mut en_cours = verrou(&annotation.partage);
            en_cours.appli.demander_la_fermeture();
            // Rien à perdre : elle ferme à sa prochaine passe, sans question.
            ctx.request_repaint_of(annotation.prise.fige().identifiant());
        }
    }

    /// Dit `message` dans la session : l'accueil, derrière l'écran figé, ne se verrait pas.
    pub(super) fn dire_a_l_annotation(&mut self, ctx: &egui::Context) -> bool {
        let Etat::SurLEcran(annotation) = &self.etat else {
            return false;
        };
        if let Some(message) = self.message.take() {
            let mut en_cours = verrou(&annotation.partage);
            en_cours.appli.relayer(message.texte, message.erreur);
            ctx.request_repaint_of(annotation.fenetre());
        }
        true
    }

    /// Ferme la session sans rien garder, comme on renonce à une sélection.
    fn fermer_l_annotation(&mut self, ctx: &egui::Context) {
        let Etat::SurLEcran(annotation) = std::mem::replace(&mut self.etat, Etat::Repos) else {
            return;
        };
        plateforme::fermer_la_selection();
        if annotation.depuis_l_accueil {
            self.montrer_l_accueil(ctx);
        } else {
            self.au_repos(ctx);
            plateforme::rendre_la_main(self.appli_d_avant.take());
        }
    }

    /// Range ce que la session garde, puis le copie ou l'épingle, et fait ce qui suit chaque
    /// capture. Si elle ne se range pas, la session reste, et le dit ; la copie demandée se
    /// fait quand même.
    fn finir_l_annotation(&mut self, ctx: &egui::Context, issue: Issue) {
        let Etat::SurLEcran(annotation) = &self.etat else {
            return;
        };
        if annotation.suite.confidentielle() || verrou(&annotation.partage).appli.confidentielle() {
            verrou(&annotation.partage)
                .appli
                .relayer(tr().partage.memoire, true);
            ctx.request_repaint_of(annotation.fenetre());
            return;
        }
        let tampon = self.configuration.tampon(SortieDeLImage::Enregistrement);
        let detachee = verrou(&annotation.partage).appli.detacher();
        let finie = detachee.and_then(|(detachee, zone)| {
            let emprise = detachee.document.emprise();
            let volante = annotation.prise.volante((detachee, zone))?;
            Ok((volante, zone, emprise))
        });
        let rangee = finie.as_ref().map_err(Clone::clone).and_then(|(v, ..)| {
            let bibliotheque = self.bibliotheque.as_ref().map_err(Clone::clone)?;
            let projet = self.configuration.projet();
            v.ranger(&bibliotheque.dans_le_projet(projet.as_deref()), &tampon)
        });
        let entree = match rangee {
            Ok(entree) => entree,
            Err(e) => {
                let mut dire = vec![(tr().accueil.capture_non_rangee)(&e)];
                if issue == Issue::Copier
                    && let Ok((volante, ..)) = &finie
                {
                    let copie = self.configuration.tampon(SortieDeLImage::Copie);
                    let faite = volante
                        .sortie(&tampon)
                        .and_then(|s| s.copier_controlee(ctx, &self.configuration));
                    dire.push(pile::message_de_la_copie(faite, &copie).texte);
                }
                verrou(&annotation.partage)
                    .appli
                    .relayer(dire.join(tr().commun.separateur), true);
                ctx.request_repaint_of(annotation.fenetre());
                // « Quitter » n'emporte pas ce qui n'a pas pu se ranger.
                self.quitter = false;
                self.relancer = false;
                return;
            }
        };
        let Etat::SurLEcran(annotation) = std::mem::replace(&mut self.etat, Etat::Repos) else {
            return;
        };
        plateforme::fermer_la_selection();
        let Annotation {
            prise,
            voisins,
            mut suite,
            depuis_l_accueil,
            ..
        } = *annotation;
        if issue == Issue::DejaCopiee || self.configuration.profils().controle_requis() {
            suite.actions.copier = false;
        } else {
            suite.actions.copier |= issue == Issue::Copier;
        }
        let fige = prise.fige();
        let (ecran, largeur) = (fige.ecran.clone(), fige.image.largeur());
        let rangee = Rangee {
            entree: entree.clone(),
            ecran: ecran.clone(),
            voisins,
            avertissements: prise.preparation.avertissements,
            tampon: tampon.clone(),
        };
        self.apres_la_capture(ctx, rangee, suite, depuis_l_accueil);
        if issue == Issue::Epingler
            && let Ok((_, zone, emprise)) = finie
        {
            // Accordée dans l'aperçu si le profil l'exige : elle ne se contrôle pas deux fois,
            // un accord donné sous un profil qui demande « toujours » serait refusé.
            match bibliotheque::sortie(&entree, &tampon) {
                Ok(sortie) => {
                    let densite = Chaine::densite_de_l_ecran(ctx);
                    let document = entree.document.clone();
                    let epingle = match a_sa_place(&ecran, largeur, zone, emprise) {
                        Some(coin) => Epingle::a_sa_place(ctx, sortie, document, densite, coin),
                        None => Epingle::de_la_sortie(
                            ctx,
                            sortie,
                            Some(document),
                            densite,
                            zone_en_points(&ecran),
                            None,
                        ),
                    };
                    self.poser_l_epingle(ctx, epingle);
                }
                Err(e) => {
                    self.signaler((tr().epingle.ne_s_epingle_pas)(&e));
                    self.montrer_l_accueil(ctx);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use ccraft_coeur::{
        Annotation as Dessin, Cadre, Couleur, GenreMasque, OrigineChargee, ZoneMasque, decoder_png,
    };
    use chrono::Local;

    use super::*;
    use crate::bibliotheque::Bibliotheque;
    use crate::capture::factice::Factice;
    use crate::chaine::{preparer, ranger_la_zone, rogner, toute_l_image};
    use crate::configuration::Tampon;
    use crate::selection::DerniereZone;

    /// Sur l'écran B : 1 600 × 1 200 pixels, deux par point, à 1 280 points du premier.
    const B: usize = 1;
    const ZONE: RectPx = RectPx {
        x: 300,
        y: 200,
        largeur: 500,
        hauteur: 300,
    };

    fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "capture-craft-sur-l-ecran-{}-{nom}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&d);
        d
    }

    fn preparation() -> Preparation {
        preparer(&Factice::accordee(), Local::now()).unwrap()
    }

    fn prendre(indice: usize, zone: RectPx, choisie: Option<usize>) -> APrendre {
        match APrendre::nouvelle(preparation(), indice, zone, choisie) {
            Ok((prise, _)) => prise,
            Err(_) => panic!("l'écran {indice} existe"),
        }
    }

    /// Ce qu'une session garderait de `zone`, avec ces annotations mesurées sur l'écran.
    fn detacher(prise: &APrendre, zone: RectPx, dessins: Vec<Dessin>) -> (Detachee, RectPx) {
        let image = prise.fige().image.clone();
        let (origine, chargee) = OrigineChargee::en_memoire("ecran.png", image);
        let mut document = Document::de_l_origine(origine);
        document.rognage = Some(zone);
        document.annotations = dessins;
        (chargee.detacher(&document).unwrap(), zone)
    }

    /// 97.2 : annotée sur l'écran, une capture se reprend elle aussi au même endroit — celui
    /// qu'elle a gardé, si l'on a changé sa zone.
    #[test]
    fn une_capture_annotee_sur_l_ecran_sait_d_ou_elle_vient() {
        let zone = RectPx {
            x: 33,
            y: 21,
            largeur: 87,
            hauteur: 59,
        };
        let entier = toute_l_image(&preparation().ecrans[0]);
        let prise = prendre(0, entier, None);
        let volante = prise.volante(detacher(&prise, zone, Vec::new())).unwrap();
        assert_eq!(
            DerniereZone::connue(&volante.document.origine),
            Some(DerniereZone::de(prise.fige(), zone))
        );
    }

    /// Tous les fichiers sous `racine`.
    fn fichiers(racine: &Path) -> Vec<PathBuf> {
        let mut tous = Vec::new();
        for entree in fs::read_dir(racine).unwrap() {
            let chemin = entree.unwrap().path();
            if chemin.is_dir() {
                tous.extend(fichiers(&chemin));
            } else {
                tous.push(chemin);
            }
        }
        tous
    }

    /// Aucun fichier de la capture ne porte autre chose que la zone : ni l'image visible, ni
    /// l'original, et le document ne dit pas qu'il y en avait davantage.
    #[test]
    fn rien_du_reste_de_l_ecran_ne_s_ecrit() {
        let racine = dossier("rien-du-reste");
        let prise = prendre(B, ZONE, None);
        let masque = Dessin::Masque {
            zone: ZoneMasque::Rectangle(RectPx {
                x: 350,
                y: 250,
                largeur: 40,
                hauteur: 30,
            }),
            motif: GenreMasque::Aplat {
                couleur: Couleur::opaque(0, 0, 0),
            },
        };
        let attendue = rogner(&prise.fige().image, ZONE).unwrap();
        let volante = prise.volante(detacher(&prise, ZONE, vec![masque])).unwrap();
        let entree = volante
            .ranger(&Bibliotheque::a(racine.clone()), &Tampon::AUCUN)
            .unwrap();
        let images: Vec<_> = fichiers(&racine)
            .into_iter()
            .filter(|f| f.extension().is_some_and(|e| e == "png"))
            .collect();
        assert_eq!(images.len(), 2, "{images:?}");
        for chemin in &images {
            let image = decoder_png(&fs::read(chemin).unwrap()).unwrap().image;
            assert_eq!(
                (image.largeur(), image.hauteur()),
                (ZONE.largeur, ZONE.hauteur),
                "{chemin:?}"
            );
            if *chemin != entree.visible {
                assert!(
                    image.octets() == attendue.octets(),
                    "l'original est la zone"
                );
            }
        }
        let json = fs::read_to_string(&entree.document).unwrap();
        let document = Document::lire(&json).unwrap();
        assert_eq!(document.rognage, None);
        let Dessin::Masque {
            zone: ZoneMasque::Rectangle(z),
            ..
        } = &document.annotations[0]
        else {
            panic!("{json}");
        };
        assert_eq!((z.x, z.y), (50, 50), "mesuré depuis le coin de la zone");
        let _ = fs::remove_dir_all(&racine);
    }

    /// Finir sans rien avoir annoté range exactement ce que rangeait une capture : la même
    /// image, la même provenance, la même densité.
    #[test]
    fn sans_annotation_c_est_la_capture_d_avant() {
        let racines = [dossier("avant"), dossier("maintenant")];
        let avant = preparation();
        let directe = ranger_la_zone(
            &avant,
            B,
            ZONE,
            None,
            &Habillage::default(),
            &Bibliotheque::a(racines[0].clone()),
            &Tampon::AUCUN,
        )
        .unwrap();
        let (quand, date) = (avant.quand, avant.date.clone());
        let Ok((prise, voisins)) = APrendre::nouvelle(avant, B, ZONE, None) else {
            panic!("l'écran existe");
        };
        // Il ne reste que l'écran annoté, et la place des autres.
        assert_eq!(prise.preparation.ecrans.len(), 1);
        assert_eq!(voisins, [[0.0, 0.0, 1280.0, 720.0]]);
        let annotee = prise
            .volante(detacher(&prise, ZONE, Vec::new()))
            .unwrap()
            .ranger(&Bibliotheque::a(racines[1].clone()), &Tampon::AUCUN)
            .unwrap();
        assert_eq!(prise.preparation.quand, quand);
        assert!(fs::read(&directe.visible).unwrap() == fs::read(&annotee.visible).unwrap());
        assert_eq!(directe.visible.file_name(), annotee.visible.file_name());
        let lire = |e: &Path| Document::lire(&fs::read_to_string(e).unwrap()).unwrap();
        let (directe, annotee) = (lire(&directe.document), lire(&annotee.document));
        assert_eq!(directe.provenance.as_ref().unwrap().date, date);
        assert!(directe == annotee);
        for racine in racines {
            let _ = fs::remove_dir_all(&racine);
        }
    }

    /// Une fenêtre choisie signe la capture tant que sa zone n'a pas changé. Retaillée, la
    /// capture vient de ce qu'elle montre le plus.
    #[test]
    fn la_provenance_suit_la_zone_qu_on_garde() {
        let c = &tr().capture;
        let fenetre = RectPx {
            x: 100,
            y: 100,
            largeur: 600,
            hauteur: 400,
        };
        let application = |prise: &APrendre, zone| {
            let volante = prise.volante(detacher(prise, zone, Vec::new())).unwrap();
            volante.document.provenance.unwrap().application.unwrap()
        };
        // Le bureau, choisi, quoi que sa zone montre.
        let prise = prendre(0, fenetre, Some(1));
        assert_eq!(application(&prise, fenetre), c.bureau_factice);
        let retaillee = RectPx {
            largeur: 500,
            ..fenetre
        };
        assert_eq!(application(&prise, retaillee), c.mire);
    }

    /// Le cadre d'une fenêtre prise, et ce qu'il en reste si l'on change sa zone.
    #[test]
    fn la_fenetre_prise_se_detoure_et_le_dit_a_la_session() {
        let zone = RectPx {
            x: 100,
            y: 100,
            largeur: 600,
            hauteur: 400,
        };
        let encadrement = |choisie| {
            let prise = prendre(0, zone, choisie);
            let image = prise.fige().image.clone();
            let document = Document::de_l_origine(OrigineChargee::en_memoire("e.png", image).0);
            prise.encadrement(&Habillage::detoure(), &document)
        };
        let prise = encadrement(Some(0));
        assert_eq!(
            prise.cadre,
            Some(cadres::de_fenetre(plateforme::rayon_des_fenetres(), 1.0))
        );
        assert_eq!(prise.sans_detourage, Some(None::<Cadre>));
        let tracee = encadrement(None);
        assert_eq!((tracee.cadre, tracee.sans_detourage), (None, None));
    }

    /// Épinglée, l'image recouvre exactement la zone ; un cadre déborde autour.
    #[test]
    fn l_epingle_se_pose_sur_la_zone() {
        let prise = prendre(B, ZONE, None);
        let ecran = &prise.fige().ecran;
        let largeur = prise.fige().image.largeur();
        let nue = Emprise::sans_cadre(ZONE.largeur, ZONE.hauteur);
        assert_eq!(
            a_sa_place(ecran, largeur, ZONE, nue),
            Some(Pos2::new(1280.0 + 150.0, 100.0))
        );
        let encadree = Emprise { x: 12, y: 8, ..nue };
        assert_eq!(
            a_sa_place(ecran, largeur, ZONE, encadree),
            Some(Pos2::new(1280.0 + 144.0, 96.0))
        );
        let sans_place = capture::Ecran {
            cadre: None,
            ..ecran.clone()
        };
        assert_eq!(a_sa_place(&sans_place, largeur, ZONE, nue), None);
    }

    /// Un écran disparu ne perd pas la capture : elle revient à qui l'a demandée.
    #[test]
    fn un_ecran_inconnu_rend_la_preparation() {
        let Err(rendue) = APrendre::nouvelle(preparation(), 7, ZONE, None) else {
            panic!("l'écran 7 n'existe pas");
        };
        assert_eq!(rendue.ecrans.len(), 2);
    }
}
