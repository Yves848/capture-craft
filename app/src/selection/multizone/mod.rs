//! Une session pour tous les écrans. Les gestes restent en pixels de leur source.
//! Seule la validation peut sortir une image, jamais les écrans ni leurs métadonnées.
mod fichiers;
mod panneau;

use super::*;
use crate::configuration::Tampon;
use ccraft_coeur::multizone::{self as composition, MAX_ZONES, Montage, Refus, Zone};

struct Source {
    image: Arc<ImageRvba>,
    cadre: Option<[f64; 4]>,
}

impl Source {
    fn taille(&self) -> [u32; 2] {
        [self.image.largeur(), self.image.hauteur()]
    }
}

fn ecrans(sources: &[Source]) -> Vec<composition::Ecran<'_>> {
    sources
        .iter()
        .map(|s| composition::Ecran {
            image: &s.image,
            cadre: s.cadre,
        })
        .collect()
}

fn refus(r: Refus) -> String {
    let t = &tr().multizone;
    match r {
        Refus::TropGrand => t.grand,
        Refus::Position => t.position,
        _ => t.erreur,
    }
    .into()
}

#[derive(Clone, Default)]
struct Choix {
    montage: Montage,
    active: usize,
    /// Fait partie de l’historique pour qu’annuler ne contourne jamais la revue.
    modele: bool,
}

#[derive(PartialEq, Eq, Default, Clone, Copy)]
enum Volet {
    #[default]
    Aucun,
    Disposition,
    Modeles,
    Export,
    Apercu,
}

#[derive(Default)]
pub(super) struct Session {
    sources: Vec<Source>,
    choix: Choix,
    historique: Vec<Choix>,
    volet: Volet,
    pub(super) retour: Option<&'static str>,
    pub(super) controle: bool,
    pub(super) tampon: Option<Tampon>,
    pub(super) sortie: Option<ImageRvba>,
    aimant: bool,
    masque: bool,
    verifie: bool,
    nom: String,
    modeles: Vec<String>,
    dossier: String,
    prefixe: String,
    message: Option<Result<String, String>>,
    apercu: Option<panneau::Apercu>,
    vignettes: Vec<(Zone, egui::TextureHandle)>,
    glissee: Option<usize>,
    /// Écran choisi pour la prochaine zone au clavier, même sans souris.
    cible: Option<usize>,
}

impl Session {
    pub(super) fn zones(&self) -> Vec<ccraft_coeur::multizone::Zone> {
        self.choix.montage.zones.clone()
    }

    pub(super) fn nouvelle(figes: &[EcranFige]) -> Self {
        Self {
            sources: figes
                .iter()
                .map(|f| Source {
                    image: f.image.clone(),
                    cadre: f.ecran.cadre,
                })
                .collect(),
            aimant: true,
            ..Default::default()
        }
    }

    fn memoriser(&mut self, avant: Choix) {
        if avant.montage == self.choix.montage && avant.modele == self.choix.modele {
            return;
        }
        if self.historique.len() >= 64 {
            self.historique.remove(0);
        }
        self.historique.push(avant);
        self.modifie();
    }

    fn modifie(&mut self) {
        self.verifie = false;
        self.message = None;
        self.glissee = None;
        self.apercu = None;
        self.vignettes
            .retain(|(z, _)| self.choix.montage.zones.contains(z));
    }

    fn annuler(&mut self) {
        if let Some(ancien) = self.historique.pop() {
            self.choix = ancien;
            self.modifie();
        }
    }

    fn ajouter(&mut self, zone: Zone) {
        let n = self.choix.montage.zones.len();
        if n >= MAX_ZONES {
            self.message = Some(Err(tr().multizone.trop.into()));
            return;
        }
        let avant = self.choix.clone();
        self.choix.active = n;
        self.choix.montage.zones.push(zone);
        self.memoriser(avant);
    }

    fn centrer(&mut self, ecran: usize) {
        let [w, h] = self.sources[ecran].taille();
        let (largeur, hauteur) = ((w / 4).max(1), (h / 5).max(1));
        self.ajouter(Zone {
            ecran,
            rect: RectPx {
                x: (w - largeur) / 2,
                y: (h - hauteur) / 2,
                largeur,
                hauteur,
            },
        });
    }

    fn retirer(&mut self) {
        if self.choix.montage.zones.is_empty() {
            return;
        }
        let avant = self.choix.clone();
        let z = &mut self.choix.montage.zones;
        z.remove(self.choix.active);
        self.choix.active = self.choix.active.min(z.len().saturating_sub(1));
        self.memoriser(avant);
    }

    fn classer(&mut self, de: usize, a: usize) {
        let avant = self.choix.clone();
        let z = &mut self.choix.montage.zones;
        if de >= z.len() || a >= z.len() {
            return;
        }
        let extrait = z.remove(de);
        z.insert(a, extrait);
        self.choix.active = a;
        self.memoriser(avant);
    }

    fn corriger(&mut self, rect: RectPx) {
        let avant = self.choix.clone();
        if let Some(z) = self.choix.montage.zones.get_mut(self.choix.active) {
            z.rect = rect;
            self.memoriser(avant);
        }
    }

    fn charger(&mut self, modele: Montage) {
        let avant = self.choix.clone();
        self.choix = Choix {
            montage: modele,
            modele: true,
            active: 0,
        };
        self.memoriser(avant);
        self.modifie();
        self.masque = false;
        self.volet = Volet::Apercu;
    }

    fn a_revoir(&self) -> bool {
        self.choix.modele && !self.verifie
    }

    fn valider(&mut self) -> Action {
        if self.choix.montage.zones.is_empty() {
            return Action::Rien;
        }
        if self.a_revoir() {
            self.masque = false;
            self.volet = Volet::Apercu;
            self.message = Some(Err(tr().multizone.verifier.into()));
            return Action::Rien;
        }
        let resultat = self
            .choix
            .montage
            .plan(&ecrans(&self.sources))
            .and_then(|p| p.rendre(None));
        match resultat {
            Ok(image) => {
                self.sortie = Some(image);
                Action::Montage
            }
            Err(e) => {
                self.masque = false;
                self.message = Some(Err(refus(e)));
                Action::Rien
            }
        }
    }

    fn clavier(&mut self, ctx: &egui::Context, indice: usize, entree: &Entree) {
        let index = self.choix.active;
        let n = self.choix.montage.zones.len();
        let clavier = ctx.input(|i| i.modifiers);
        let touche = |k| ctx.input(|i| i.key_pressed(k));
        if touche(Key::Z) && (clavier.command || clavier.ctrl) {
            self.annuler();
        } else if touche(Key::Delete) || touche(Key::Backspace) {
            self.retirer();
        } else if touche(Key::H) {
            self.masque = !self.masque;
        } else if touche(Key::A) {
            self.aimant = !self.aimant;
        } else if touche(Key::N) {
            self.centrer(self.cible.unwrap_or(indice));
        } else if touche(Key::E) {
            self.cible = Some((self.cible.unwrap_or(indice) + 1) % self.sources.len());
        } else if touche(Key::P) {
            self.ouvrir(Volet::Apercu);
        } else if n > 0 && (touche(Key::PageUp) || touche(Key::PageDown)) {
            let dest = if touche(Key::PageUp) {
                index.saturating_sub(1)
            } else {
                (index + 1).min(n - 1)
            };
            if clavier.ctrl {
                self.classer(index, dest);
            } else {
                self.choix.active = dest;
            }
        } else if entree.fleche != [0, 0]
            && let Some(z) = self.choix.montage.zones.get(index)
        {
            let taille = self.sources[z.ecran].taille();
            self.corriger(if clavier.alt {
                etirer(z.rect, [1, 1], entree.fleche, taille)
            } else {
                deplacer(z.rect, entree.fleche, taille)
            });
        }
    }
}

pub(super) fn vue(
    ui: &mut egui::Ui,
    indice: usize,
    fige: &mut EcranFige,
    c: &mut Commun,
    e: &Entree,
) -> (usize, Action) {
    let ctx = ui.ctx().clone();
    let cadre = ui.max_rect();
    let taille = fige.taille();
    let a_vue = |r: RectPx| {
        let k = cadre.size() / Vec2::new(taille[0] as f32, taille[1] as f32);
        Rect::from_min_size(
            cadre.min + Vec2::new(r.x as f32, r.y as f32) * k,
            Vec2::new(r.largeur as f32, r.hauteur as f32) * k,
        )
    };
    let ici = c.ecran_du_pointeur == indice;
    let clavier = ctx.memory(|m| m.focused().is_none());
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        return (indice, Action::Annulee);
    }
    if let Some(mode) = e.vers
        && !ctx.input(|i| i.modifiers.command || i.modifiers.ctrl)
    {
        fige.appui = None;
        c.changer_de_mode(&ctx, c.mode.bascule(mode));
        return (indice, Action::Rien);
    }
    if clavier
        && ctx.input(|i| {
            i.events
                .iter()
                .any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))
        })
    {
        c.multi.clavier(&ctx, c.ecran_du_pointeur, e);
        c.repeindre_tout(&ctx);
    }
    let barre = (ici && !c.multi.masque).then(|| barre(&ctx, cadre, c, None));
    let sur_barre = |p: Pos2| barre.as_ref().is_some_and(|b| b.cadre.contains(p));
    let mut valider = e.valider.is_some();
    let mut seule = e.ctrl;

    // Le panneau est une couche au-dessus de l’écran. Ses gestes ne doivent jamais
    // créer de rectangle, même lorsque le bouton disparaît pendant un clic.
    let panneau = if ici && !c.multi.masque {
        let (r, sortie) = c.multi.panneau(&ctx, indice, cadre);
        if let Some(copie) = sortie {
            valider = true;
            seule = copie;
        }
        Some(r)
    } else {
        None
    };
    let zone_libre = |p: Pos2| {
        cadre.contains(p)
            && !sur_barre(p)
            && !panneau.is_some_and(|r| r.contains(p))
            && !egui::Popup::is_any_open(&ctx)
    };
    let pointeur = e.pointeur.filter(|p| zone_libre(*p));
    let m = &mut c.multi;
    let active = m.choix.active;
    let vise = |p: Pos2| {
        m.choix
            .montage
            .zones
            .iter()
            .rposition(|z| z.ecran == indice && a_vue(z.rect).contains(p))
    };
    let prise = |p: Pos2| {
        m.choix
            .montage
            .zones
            .get(active)
            .filter(|z| z.ecran == indice)
            .and_then(|z| {
                prise_sous(
                    p,
                    &poignees(a_vue(z.rect), cadre, Mode::Multizone, Contrainte::Libre),
                )
            })
    };
    let proposition = |p| {
        if m.aimant {
            composition::element(&fige.image, pixel_sous(p, cadre, taille))
        } else {
            None
        }
    };
    let mut suggestion = None;
    if let Some(p) = pointeur {
        let poignee = prise(p);
        let cible = vise(p);
        if poignee.is_none() && cible.is_none() && fige.appui.is_none() && !e.enfoncee {
            suggestion = proposition(p);
        }
        ctx.set_cursor_icon(if let Some(k) = poignee {
            curseur_de_la_prise(k)
        } else if cible.is_some() {
            CursorIcon::Grab
        } else if suggestion.is_some() {
            CursorIcon::PointingHand
        } else {
            CursorIcon::Crosshair
        });
        if e.pressee {
            if let Some(id) = ctx.memory(|m| m.focused()) {
                ctx.memory_mut(|m| m.surrender_focus(id));
            }
            m.cible = None;
            fige.appui = Some(if let Some(k) = poignee {
                Appui::Etirer(p, m.choix.montage.zones[active].rect, k)
            } else if let Some(i) = cible {
                m.choix.active = i;
                Appui::Deplacer(p, m.choix.montage.zones[i].rect, true)
            } else {
                Appui::Zone(p)
            });
        }
    } else if e.pressee {
        fige.appui = e
            .pointeur
            .filter(|p| sur_barre(*p))
            .map(|p| Appui::Barre(element_sous(p, barre.as_ref(), None)));
    }
    if e.relachee
        && let (Some(Appui::Barre(Some(Element::Mode(mode)))), Some(p)) = (fige.appui, e.pointeur)
        && element_sous(p, barre.as_ref(), None) == Some(Element::Mode(mode))
    {
        fige.appui = None;
        c.changer_de_mode(&ctx, mode);
        return (indice, Action::Rien);
    }
    let mut provisoire = None;
    if let (Some(geste), Some(p)) = (fige.appui, e.pointeur) {
        let delta = |d: Pos2| {
            let v = (p - d) / cadre.size() * Vec2::new(taille[0] as f32, taille[1] as f32);
            [v.x.round() as i64, v.y.round() as i64]
        };
        let rect = match geste {
            Appui::Zone(d) if p == d && m.aimant => {
                composition::element(&fige.image, pixel_sous(d, cadre, taille))
            }
            Appui::Zone(d) => selection_en_pixels(
                [
                    d.x - cadre.min.x,
                    d.y - cadre.min.y,
                    p.x - cadre.min.x,
                    p.y - cadre.min.y,
                ],
                [cadre.width(), cadre.height()],
                taille,
            ),
            Appui::Deplacer(d, r, _) => Some(deplacer(r, delta(d), taille)),
            Appui::Etirer(d, r, k) => Some(etirer(r, k, delta(d), taille)),
            _ => None,
        };
        if let Some(rect) = rect {
            let creation = matches!(geste, Appui::Zone(_));
            if e.relachee {
                if creation {
                    m.ajouter(Zone {
                        ecran: indice,
                        rect,
                    });
                } else {
                    m.corriger(rect);
                }
            } else {
                provisoire = Some((creation, rect));
            }
        }
    }
    if e.relachee {
        fige.appui = None;
    }
    if valider && fige.appui.is_none() {
        let action = m.valider();
        c.presse_papiers = seule && action == Action::Montage;
        c.repeindre_tout(&ctx);
        return (c.ecran_du_pointeur, action);
    }

    let peintre = ui.painter();
    let id = fige.texture.as_ref().unwrap().id();
    let tout = Rect::from_min_max(Pos2::ZERO, Pos2::new(1., 1.));
    peintre.image(id, cadre, tout, Color32::WHITE);
    peintre.rect_filled(cadre, 0., Color32::from_black_alpha(120));
    let accent = apparence::accent();
    let montrer = |r: RectPx| {
        let zone = a_vue(r);
        peintre
            .with_clip_rect(zone)
            .image(id, cadre, tout, Color32::WHITE);
        zone
    };
    let mut rectangles = Vec::new();
    for (i, z) in m
        .choix
        .montage
        .zones
        .iter()
        .enumerate()
        .filter(|(_, z)| z.ecran == indice)
    {
        let r = if i == m.choix.active
            && let Some((false, r)) = provisoire
        {
            r
        } else {
            z.rect
        };
        rectangles.push((i, montrer(r)));
    }
    if let Some((true, r)) = provisoire {
        rectangles.push((m.choix.montage.zones.len(), montrer(r)));
    }
    if let Some(r) = suggestion {
        let zone = montrer(r);
        peintre.rect_stroke(
            zone,
            3.,
            Stroke::new(2., flottant::MENTHE),
            StrokeKind::Inside,
        );
    }
    for (i, zone) in rectangles {
        let active = i == m.choix.active;
        flottant::cerner(
            peintre,
            zone,
            if active { accent } else { Color32::WHITE },
            true,
        );
        if active {
            for (p, _) in poignees(zone, cadre, Mode::Multizone, Contrainte::Libre) {
                flottant::poignee(peintre, p, flottant::POIGNEE, accent);
            }
        }
        let centre = cadre.shrink(13.).clamp(zone.min + Vec2::splat(15.));
        peintre.circle_filled(
            centre,
            11.,
            if active {
                apparence::Jetons::NUIT.choisi
            } else {
                apparence::Jetons::NUIT.chrome
            },
        );
        peintre.text(
            centre,
            Align2::CENTER_CENTER,
            (i + 1).to_string(),
            apparence::gras(13.),
            Color32::WHITE,
        );
    }
    if let Some((_, r)) = provisoire {
        etiquette_au_dessus(
            peintre,
            cadre,
            a_vue(r),
            &format!("{} × {}", r.largeur, r.hauteur),
        );
    }
    if let Some(b) = barre {
        dessiner_la_barre(ui, &b, Mode::Multizone, false, e.pointeur);
    }
    if e.pressee || e.relachee || e.fleche != [0, 0] {
        c.repeindre_tout(&ctx);
    }
    (indice, Action::Rien)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};
    fn dossier(id: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "cc-multizone-{id}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&p).unwrap();
        p
    }
    fn session() -> Session {
        let mut s = Session::default();
        let data = (0..200).flat_map(|x| [x, 8, 7, 255]).collect();
        s.sources.push(Source {
            image: Arc::new(ImageRvba::new(20, 10, data).unwrap()),
            cadre: None,
        });
        for x in [2, 8, 16] {
            s.ajouter(Zone {
                ecran: 0,
                rect: RectPx {
                    x,
                    y: 0,
                    largeur: 3,
                    hauteur: 3,
                },
            });
        }
        s
    }
    #[test]
    fn modele_sans_pixels_et_revue_obligatoire_meme_apres_annulation() {
        let base = dossier("modele");
        let mut s = session();
        s.classer(2, 0);
        s.choix.montage.numeros = true;
        fichiers::sauver(&base, "Rapport", &s.choix.montage, &s.sources).unwrap();
        assert_eq!(fichiers::liste(&base).unwrap(), ["Rapport"]);
        assert!(fichiers::sauver(&base, "Rapport", &s.choix.montage, &s.sources).is_err());
        let json = fs::read_to_string(base.join("Rapport.json")).unwrap();
        assert!(!json.contains("image") && !json.contains("pixel"));
        assert!(fichiers::charger(&base, "Rapport", &[]).is_err());
        let m = fichiers::charger(&base, "Rapport", &s.sources).unwrap();
        assert_eq!(m, s.choix.montage);
        s.charger(m);
        assert_eq!(s.valider(), Action::Rien);
        assert!(s.sortie.is_none());
        s.verifie = true;
        s.retirer();
        s.annuler();
        assert!(s.a_revoir());
        s.verifie = true;
        assert_eq!(s.valider(), Action::Montage);
        s.sources[0].image = Arc::new(ImageRvba::new(40, 20, vec![0; 3200]).unwrap());
        let m = fichiers::charger(&base, "Rapport", &s.sources).unwrap();
        assert_eq!(m.zones[0].rect.x, 32);
        assert_eq!(m.zones[0].rect.hauteur, 6);
        fs::remove_dir_all(base).unwrap();
    }
    #[test]
    fn export_ordonne_sans_zone_supprimee_ni_ecrasement() {
        let base = dossier("png");
        let mut s = session();
        s.choix.active = 1;
        s.retirer();
        s.classer(1, 0);
        let export = |nom: &str| {
            fichiers::exporter(&base, nom, &s.choix.montage, &s.sources, &Tampon::AUCUN)
        };
        assert!(export("../ailleurs").is_err());
        fs::write(base.join("lot-02.png"), b"ancien").unwrap();
        assert!(export("lot").is_err());
        assert_eq!(fs::read(base.join("lot-02.png")).unwrap(), b"ancien");
        assert!(!base.join("lot-01.png").exists());
        export("billet").unwrap();
        for (i, x) in [(1, 16), (2, 2)] {
            let fichier = fs::read(base.join(format!("billet-0{i}.png"))).unwrap();
            let image = ccraft_coeur::decoder_png(&fichier).unwrap().image;
            assert_eq!(image.largeur(), 3);
            assert_eq!(image.pixel(0, 0)[0], x);
        }
        assert!(!base.join("billet-03.png").exists());
        assert_eq!(s.valider(), Action::Montage);
        let im = s.sortie.unwrap();
        assert_eq!(im.pixel(0, 0)[0], 16);
        assert_eq!(im.pixel(0, 15)[0], 2);
        assert!(!im.octets().chunks_exact(4).any(|p| p[0] == 8));
        fs::remove_dir_all(base).unwrap();
    }
}
