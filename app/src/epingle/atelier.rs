//! L'atelier et les fenêtres d'épingles partagent le contexte egui. Seule
//! la racine ouvre les fenêtres et consulte la pile du bureau.
use super::*;
use crate::{
    appli::partage,
    capture::{
        self,
        ciblee::{self, Cible},
    },
    configuration::Partage,
    formulaire::Decimales,
};
use ccraft_coeur::{decoder_png, empreinte_sha256, encoder_png, recette};
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Default)]
pub struct Disposition {
    pub image: Option<Arc<ImageRvba>>,
    /// La capture d'où cette image a été découpée.
    pub origine: Option<PathBuf>,
    pub groupe: String,
    pub masquee: bool,
    pub suspendue: bool,
    pub cible: Option<Cible>,
    pub derniere_position: Option<[f32; 2]>,
    pub traces: Option<egui::TextureHandle>,
    part: Option<f32>,
    pub decalage: [f32; 2],
    generation: u64,
    densite: Option<f64>,
    sensibilite: u8,
    alternance: bool,
    transparence: bool,
    pub palette: Option<ViewportId>,
    pub preuve_disponible: bool,
    pub afficher_preuve: bool,
}
impl Disposition {
    pub(super) fn autorisee(&self, c: &Partage) -> bool {
        self.generation == c.generation() && !c.profils().confidentiel()
    }
    pub fn volet(&self) -> f32 {
        self.part.unwrap_or(1.)
    }
}
#[derive(Default)]
struct Bureau {
    attente: Vec<Partagee>,
    actives: Vec<Partagee>,
}
fn bureau(ctx: &egui::Context) -> Arc<Mutex<Bureau>> {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Arc<Mutex<Bureau>>>(Id::unique("recette-epingles"))
            .clone()
    })
}
pub fn actives(ctx: &egui::Context) -> Vec<Partagee> {
    let b = bureau(ctx);
    let b = verrou(&b);
    b.actives.iter().chain(&b.attente).cloned().collect()
}
/// La capture `visible` est-elle épinglée ? Une épingle garde son image en mémoire et n'est
/// enregistrée nulle part (ADR 0038) : elle n'utilise pas les fichiers de la capture, et ne les
/// retient pas. La personne qui l'a sous les yeux doit pourtant savoir qu'ils partent.
pub fn epinglee(ctx: &egui::Context, visible: &Path) -> bool {
    actives(ctx).iter().any(|p| {
        let e = verrou(p);
        let fichier = e.sortie.as_ref().map(|s| s.fichier.as_path());
        fichier == Some(visible) || e.bureau.origine.as_deref() == Some(visible)
    })
}
/// Pose une épingle dans un essai, sans la fenêtre principale qui l'ouvrirait.
#[cfg(test)]
pub fn poser_a_l_essai(ctx: &egui::Context, e: Epingle) {
    verrou(&bureau(ctx)).attente.push(Arc::new(Mutex::new(e)));
}
fn reveiller(ctx: &egui::Context) {
    ctx.send_viewport_cmd_to(
        egui::ViewportId::ROOT,
        ViewportCommand::RequestPaintWhileHidden,
    );
    ctx.request_repaint_of(egui::ViewportId::ROOT);
}
pub fn suivre(c: &Cible, pile: &[Cible]) -> Option<Cible> {
    let mut memes = pile.iter().filter(|v| v.id == c.id);
    let trouve = memes.next()?;
    (memes.next().is_none()
        && trouve.pid == c.pid
        && trouve.application == c.application
        && trouve.titre == c.titre)
        .then(|| trouve.clone())
}
impl Epingles {
    pub(super) fn reception(&mut self, ctx: &egui::Context, config: &Partage) {
        let registre = bureau(ctx);
        let mut b = verrou(&registre);
        for p in b.attente.drain(..) {
            let mut e = verrou(&p);
            if !e.bureau.autorisee(config) {
                continue;
            }
            e.numero = self.suivant;
            self.suivant += 1;
            drop(e);
            self.epingles.push(p);
            self.masquees = false;
        }
        self.epingles.retain(|p| {
            let e = verrou(p);
            e.bureau.image.is_none() || e.bureau.autorisee(config)
        });
        b.actives.clone_from(&self.epingles);
    }
    pub(super) fn suivre_cibles(&mut self, ctx: &egui::Context) {
        if !self
            .epingles
            .iter()
            .any(|e| verrou(e).bureau.cible.is_some())
        {
            return;
        }
        let periode = Duration::from_millis(240);
        ctx.request_repaint_after(periode);
        if self.prochain_suivi.is_some_and(|t| t > Instant::now()) {
            return;
        }
        self.prochain_suivi = Some(Instant::now() + periode);
        let pile = ciblee::lister();
        for p in &self.epingles {
            let mut e = verrou(p);
            let Some(c) = e.bureau.cible.clone() else {
                continue;
            };
            let Some(actuelle) = suivre(&c, &pile) else {
                e.bureau.suspendue = true;
                continue;
            };
            if actuelle.cadre[2..] != c.cadre[2..] {
                e.bureau.suspendue = true;
                continue;
            }
            let Some(perimetre) = ciblee::Perimetre::proposer(actuelle.clone()) else {
                e.bureau.suspendue = true;
                continue;
            };
            if e.bureau.densite.is_some_and(|k| k != perimetre.echelle) {
                e.bureau.suspendue = true;
                continue;
            }
            if actuelle.cadre != c.cadre || e.bureau.suspendue || e.bureau.densite.is_none() {
                e.bureau.densite = Some(perimetre.echelle);
                let [x, y, _, _] = actuelle.cadre;
                let [px, py] = plateforme::vers_points([x, y], perimetre.echelle as f32);
                let [dx, dy] = e.bureau.decalage;
                let place = egui::pos2(px + dx, py + dy);
                e.position = Some(place.into());
                e.bureau.cible = Some(actuelle);
                e.bureau.suspendue = false;
                ctx.send_viewport_cmd_to(e.identifiant(), ViewportCommand::OuterPosition(place));
            }
        }
    }
}
pub fn attacher(e: &mut Epingle, cible: Option<Cible>, decalage: [f32; 2]) {
    e.bureau.cible = cible;
    e.bureau.decalage = decalage;
    e.bureau.suspendue = false;
    e.bureau.densite = None;
    if e.bureau.cible.is_some() {
        e.allure.verrouillee = true;
        e.focaliser = 0
    }
    e.forme_a_refaire = PASSES_DE_LA_FORME;
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Vue {
    Image,
    Transparence,
    Volet,
    Alternance,
    Contours,
    Ecarts,
}
impl Vue {
    pub const TOUTES: [Self; 6] = [
        Self::Image,
        Self::Transparence,
        Self::Volet,
        Self::Alternance,
        Self::Contours,
        Self::Ecarts,
    ];
}
pub fn regler(
    ctx: &egui::Context,
    e: &mut Epingle,
    vue: Vue,
    valeur: f32,
    seuil: u8,
    masquer: bool,
) {
    e.bureau.masquee = masquer;
    e.bureau.alternance = vue == Vue::Alternance;
    e.bureau.transparence = vue == Vue::Transparence;
    e.bureau.part = (vue == Vue::Volet).then_some(valeur.clamp(0.01, 1.));
    e.regler_l_opacite(if vue == Vue::Transparence { valeur } else { 1. });
    e.allure.contours = vue == Vue::Contours;
    if vue != Vue::Image {
        e.allure.verrouillee = true;
        e.allure.coins = false;
        e.allure.bordure = false;
        e.allure.ombre = false;
        e.focaliser = 0;
    }
    if e.allure.contours {
        if (e.bureau.traces.is_none() || seuil != e.bureau.sensibilite)
            && let Some(i) = &e.bureau.image
        {
            let t = recette::contours(
                &reduire(i, ctx.input(|i| i.max_texture_side).clamp(1, 8192) as u32),
                seuil,
            );
            e.bureau.traces = Some(ctx.load_texture(
                "contours",
                egui::ColorImage::from_rgba_unmultiplied(
                    [t.largeur() as usize, t.hauteur() as usize],
                    t.octets(),
                ),
                TextureOptions::NEAREST,
            ));
            e.bureau.sensibilite = seuil;
        }
    } else {
        e.bureau.traces = None
    }
    e.forme_a_refaire = PASSES_DE_LA_FORME;
    ctx.request_repaint_of(e.identifiant());
    rafraichir_palette(ctx, e);
    reveiller(ctx);
}
pub fn rafraichir_palette(ctx: &egui::Context, e: &Epingle) {
    if e.bureau.palette.is_some() {
        ctx.request_repaint_of(ViewportId::from_hash_of(("palette-recette", e.numero)));
    }
}
/// La palette et le panneau manipulent la même épingle, même lors d'une
/// alternance où l'image elle-même n'est plus accessible.
pub fn commandes(ui: &mut egui::Ui, e: &mut Epingle) {
    let t = &tr().recette;
    let mut vue = if e.allure.contours {
        Vue::Contours
    } else if e.bureau.part.is_some() {
        Vue::Volet
    } else if e.bureau.alternance {
        Vue::Alternance
    } else if e.bureau.transparence || e.allure.opacite < 1. {
        Vue::Transparence
    } else {
        Vue::Image
    };
    let mut valeur = match vue {
        Vue::Transparence => e.allure.opacite,
        Vue::Volet => e.bureau.volet(),
        _ => 0.5,
    };
    let mut seuil = if e.bureau.sensibilite == 0 {
        40
    } else {
        e.bureau.sensibilite
    };
    let mut change = false;
    let mut masquer = e.bureau.masquee;
    ui.horizontal_wrapped(|ui| {
        for v in Vue::TOUTES {
            if v == Vue::Transparence && !Capacites::du_systeme().opacite {
                continue;
            }
            let nom = t.vues[v as usize];
            if v == Vue::Ecarts {
                if ui
                    .add_enabled(e.bureau.preuve_disponible, egui::Button::new(nom))
                    .clicked()
                {
                    e.bureau.afficher_preuve = true;
                }
            } else if ui.selectable_value(&mut vue, v, nom).changed() {
                change = true;
                masquer = false;
                valeur = 0.5;
                if v == Vue::Image {
                    e.allure.verrouillee = false;
                }
            }
        }
    });
    match vue {
        Vue::Transparence | Vue::Volet => {
            let nom = if vue == Vue::Volet {
                t.volet
            } else {
                t.opacite
            };
            change |= ui
                .add(
                    egui::Slider::new(&mut valeur, 0.1..=1.)
                        .text(nom)
                        .decimales(),
                )
                .changed();
        }
        Vue::Contours => {
            change |= ui
                .add(egui::Slider::new(&mut seuil, 1..=255).text(t.seuil))
                .changed();
        }
        Vue::Alternance => {
            if ui.button(t.basculer).clicked() {
                masquer = !masquer;
                change = true;
            }
        }
        _ => {}
    }
    if change {
        regler(ui.ctx(), e, vue, valeur, seuil, masquer);
    }
}
pub(super) fn montrer_palette(ctx: &egui::Context, p: &Partagee) {
    let (parent, numero) = {
        let e = verrou(p);
        let Some(parent) = e.bureau.palette else {
            return;
        };
        (parent, e.numero)
    };
    let id = ViewportId::from_hash_of(("palette-recette", numero));
    let fenetre = ViewportBuilder::default()
        .with_title(Ephemere::Menu.titre(u64::MAX - numero))
        .with_always_on_top()
        .with_taskbar(false)
        .with_decorations(false)
        .with_inner_size([475., 118.])
        .with_resizable(false);
    let p = p.clone();
    ctx.show_viewport_deferred(id, fenetre, move |ui, _| {
        let ctx = ui.ctx().clone();
        let mut e = verrou(&p);
        ui.visuals_mut().selection.stroke.color = apparence::jetons().sur_accent;
        let mut fermer =
            ctx.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape));
        egui::Frame::window(ui.style()).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            ui.horizontal(|ui| {
                if ui
                    .add(
                        egui::Label::new(
                            egui::RichText::new(format!(
                                "⠿  {} · #{}",
                                tr().recette.palette,
                                numero + 1
                            ))
                            .strong(),
                        )
                        .sense(Sense::drag()),
                    )
                    .on_hover_cursor(CursorIcon::Grab)
                    .drag_started()
                {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                fermer |= ui.button(tr().commun.fermer).clicked();
            });
            commandes(ui, &mut e);
        });
        if fermer {
            e.bureau.palette = None;
            reveiller(&ctx);
        }
        if e.bureau.afficher_preuve {
            ctx.send_viewport_cmd_to(parent, ViewportCommand::Focus);
        }
        if fermer
            || e.bureau.afficher_preuve
            || ctx.input(|i| i.pointer.any_down() || i.pointer.any_released())
        {
            ctx.request_repaint_of(parent);
        }
    });
}
fn nouvelle(ctx: &egui::Context, config: &Partage, i: ImageRvba, groupe: String) -> Epingle {
    let mut e = Epingle::new(
        ctx,
        &i,
        None,
        None,
        ctx.pixels_per_point(),
        None,
        ctx.input(|i| i.viewport().monitor_size),
    );
    e.bureau.image = Some(Arc::new(i));
    e.bureau.groupe = groupe;
    e.bureau.generation = config.generation();
    e
}
pub fn poser(ctx: &egui::Context, config: &Partage, i: ImageRvba, groupe: String) -> Partagee {
    let mut e = nouvelle(ctx, config, i, groupe);
    e.position = ctx.input(|i| {
        i.viewport()
            .outer_rect
            .map(|r| (r.min + Vec2::splat(35.)).into())
    });
    let p = Arc::new(Mutex::new(e));
    verrou(&bureau(ctx)).attente.push(p.clone());
    reveiller(ctx);
    p
}

#[derive(Serialize, Deserialize)]
struct Instantane {
    version: u8,
    nom: String,
    epingles: Vec<Place>,
}
#[derive(Serialize, Deserialize)]
struct Place {
    position: Option<[f32; 2]>,
    allure: Allure,
    zoom: f32,
    volet: Option<f32>,
    seuil: u8,
    empreinte: String,
}
fn dossier(c: &Partage) -> Result<PathBuf, String> {
    Ok(c.fichier()?.with_file_name("epingles"))
}
fn refus() -> String {
    tr().recette.invalide.into()
}
fn lire(c: &Partage, id: &str) -> Result<(PathBuf, Instantane), String> {
    if id.len() != 64 || !id.bytes().all(|v| v.is_ascii_hexdigit()) {
        return Err(refus());
    }
    let d = dossier(c)?.join(id);
    let octets = fs::read(d.join("groupe.json")).map_err(|_| refus())?;
    if octets.len() > 128 * 1024 || empreinte_sha256(&octets) != id {
        return Err(refus());
    }
    let i: Instantane = serde_json::from_slice(&octets).map_err(|_| refus())?;
    if i.version != 1 || i.epingles.is_empty() || i.epingles.len() > 64 {
        return Err(refus());
    }
    Ok((d, i))
}
pub fn catalogue(c: &Partage) -> Vec<(String, String)> {
    let mut v = vec![];
    if let Ok(d) = dossier(c)
        && let Ok(entrees) = fs::read_dir(d)
    {
        for entree in entrees.flatten() {
            if let Some(id) = entree.file_name().to_str()
                && let Ok((_, i)) = lire(c, id)
            {
                v.push((id.to_owned(), i.nom));
            }
        }
    }
    v.sort_by(|a, b| a.1.cmp(&b.1));
    v
}
pub fn sauver(ctx: &egui::Context, c: &Partage, groupe: &str) -> Result<(), String> {
    if c.profils().confidentiel() || groupe.trim().is_empty() {
        return Err(refus());
    }
    let generation = c.generation();
    let mut images = vec![];
    let mut poids = 0;
    let mut places = vec![];
    #[cfg(target_os = "linux")]
    let clients = crate::linux::hyprland::clients().unwrap_or_default();
    for p in actives(ctx) {
        let e = verrou(&p);
        if e.bureau.groupe != groupe {
            continue;
        }
        let Some(i) = &e.bureau.image else { continue };
        poids += i.octets().len();
        if generation != e.bureau.generation || images.len() >= 64 || poids > 512 * 1024 * 1024 {
            return Err(refus());
        }
        partage::verifier_sortie(c, None, i)?;
        let png = encoder_png(i).map_err(|_| refus())?;
        let position = e.bureau.derniere_position.or(e.position);
        #[cfg(target_os = "linux")]
        let position = clients
            .iter()
            .find(|f| f.pid == std::process::id() as i64 && f.titre == e.titre())
            .map(|f| [f.cadre[0] as f32, f.cadre[1] as f32])
            .or(position);
        places.push(Place {
            allure: e.allure,
            position,
            zoom: e.echelle,
            volet: e.bureau.part,
            seuil: e.bureau.sensibilite,
            empreinte: empreinte_sha256(&png),
        });
        images.push(png);
    }
    if images.is_empty() || generation != c.generation() {
        return Err(refus());
    }
    let meta = serde_json::to_vec(&Instantane {
        version: 1,
        nom: groupe.to_owned(),
        epingles: places,
    })
    .map_err(|_| refus())?;
    let racine = dossier(c)?;
    fs::create_dir_all(&racine).map_err(|e| e.to_string())?;
    let d = racine.join(empreinte_sha256(&meta));
    if d.exists() {
        return Err(tr().recette.existe.into());
    }
    crate::recette::dossier_neuf(&d, tr().recette.invalide, |dir| {
        for (n, png) in images.iter().enumerate() {
            crate::disque::ecrire(&dir.join(format!("{n}.png")), png)?
        }
        if generation != c.generation() {
            return Err(std::io::Error::other(tr().recette.perime));
        }
        crate::disque::ecrire(&dir.join("groupe.json"), &meta)
    })
}
fn replacer(position: Option<[f32; 2]>, ecrans: &[[f64; 4]], facteur: f64) -> Option<[f32; 2]> {
    let [x, y] = position?;
    let (a, b) = (x as f64 * facteur, y as f64 * facteur);
    if ecrans
        .iter()
        .any(|&[l, t, w, h]| a >= l && b >= t && a + 24. <= l + w && b + 24. <= t + h)
    {
        return position;
    }
    ecrans
        .first()
        .map(|[l, t, _, _]| [(l / facteur + 30.) as f32, (t / facteur + 30.) as f32])
}
pub fn restaurer(ctx: &egui::Context, c: &Partage, id: &str) -> Result<(), String> {
    if c.profils().confidentiel() {
        return Err(refus());
    }
    let generation = c.generation();
    let (d, s) = lire(c, id)?;
    let ecrans = capture::du_systeme(cfg!(test) || std::env::args_os().any(|a| a == "--factice"))
        .cadres_des_ecrans()
        .unwrap_or_default();
    let facteur = if cfg!(target_os = "windows") {
        ctx.pixels_per_point() as f64
    } else {
        1.
    };
    let mut toutes = vec![];
    let mut poids = 0;
    for (n, p) in s.epingles.into_iter().enumerate() {
        let png = fs::read(d.join(format!("{n}.png"))).map_err(|_| refus())?;
        if empreinte_sha256(&png) != p.empreinte
            || !(0.1..=1.).contains(&p.allure.opacite)
            || p.volet.is_some_and(|v| !(0.01..=1.).contains(&v))
        {
            return Err(refus());
        }
        let i = decoder_png(&png).map_err(|_| refus())?.image;
        poids += i.octets().len();
        if poids > 512 * 1024 * 1024 {
            return Err(refus());
        }
        partage::verifier_sortie(c, None, &i)?;
        let mut e = nouvelle(ctx, c, i, s.nom.clone());
        e.allure = p.allure;
        e.echelle = borner(p.zoom, e.reelle);
        e.position = replacer(p.position, &ecrans, facteur);
        e.bureau.part = p.volet;
        if p.allure.contours {
            regler(ctx, &mut e, Vue::Contours, 1., p.seuil, false)
        }
        toutes.push(Arc::new(Mutex::new(e)));
    }
    if generation != c.generation() {
        return Err(refus());
    }
    for p in actives(ctx) {
        let mut e = verrou(&p);
        if e.bureau.groupe == s.nom {
            e.demandes.fermer = true
        }
    }
    verrou(&bureau(ctx)).attente.extend(toutes);
    reveiller(ctx);
    Ok(())
}
pub fn actualiser(ctx: &egui::Context, e: &mut Epingle, zoom: f32) {
    e.mettre_a_l_echelle(zoom);
    e.forme_a_refaire = PASSES_DE_LA_FORME;
    ctx.request_repaint_of(e.identifiant());
    reveiller(ctx);
}
pub fn zoom(e: &Epingle) -> f32 {
    e.echelle
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn le_moniteur_retire_ne_garde_pas_les_epingles() {
        assert_eq!(
            replacer(Some([-500., 22.]), &[[0., 0., 1024., 900.]], 1.),
            Some([30., 30.])
        );
        assert_eq!(
            replacer(Some([-500., 22.]), &[[-600., 0., 600., 900.]], 1.),
            Some([-500., 22.])
        );
    }
    #[test]
    fn une_cible_ambigue_reduite_ou_remplacee_ne_se_suit_pas() {
        let c = Cible {
            id: "1".into(),
            pid: 82,
            application: "app".into(),
            titre: "a".into(),
            cadre: [0., 0., 100., 100.],
        };
        let mut d = c.clone();
        d.cadre[0] = 100.;
        assert_eq!(suivre(&c, &[d.clone()]), Some(d.clone()));
        assert!(suivre(&c, &[]).is_none());
        assert!(suivre(&c, &[c.clone(), d.clone()]).is_none());
        d.pid += 1;
        assert!(suivre(&c, &[d]).is_none());
    }
}
#[cfg(test)]
mod groupes {
    use super::*;
    #[test]
    fn disposition_reprise_et_refus_du_groupe_incomplet() {
        let ctx = egui::Context::default();
        let dir = std::env::temp_dir().join(format!(
            "epingles-{}-{}",
            std::process::id(),
            chrono::Local::now().timestamp_nanos_opt().unwrap()
        ));
        let c = Partage::depuis(Ok(dir.join("config.json")));
        let mut liste = Epingles::default();
        let i = ImageRvba::new(100, 50, [1, 2, 3, 255].repeat(5000)).unwrap();
        let une = poser(&ctx, &c, i.clone(), "test".into());
        poser(&ctx, &c, i, "test".into());
        liste.reception(&ctx, &c);
        {
            let mut e = verrou(&une);
            e.allure.opacite = 0.4;
            e.allure.verrouillee = true;
            e.echelle = 1.5;
            e.bureau.part = Some(0.6);
            assert!((e.taille().x - 90.).abs() < 0.01);
        }
        sauver(&ctx, &c, "test").unwrap();
        let id = &catalogue(&c)[0].0;
        restaurer(&ctx, &c, id).unwrap();
        liste.suivre();
        liste.reception(&ctx, &c);
        let v = actives(&ctx);
        assert_eq!(v.len(), 2);
        assert!(verrou(&v[0]).allure.verrouillee);
        assert_eq!(verrou(&v[0]).echelle, 1.5);
        assert_eq!(verrou(&v[0]).allure.opacite, 0.4);
        fs::write(dossier(&c).unwrap().join(id).join("1.png"), b"x").unwrap();
        assert!(restaurer(&ctx, &c, id).is_err());
        assert_eq!(actives(&ctx).len(), 2);
        let mut profils = c.profils();
        profils.actif = ccraft_coeur::CONFIDENTIEL;
        c.enregistrer_les_profils(&profils).unwrap();
        assert!(sauver(&ctx, &c, "test").is_err());
        liste.reception(&ctx, &c);
        assert!(actives(&ctx).is_empty());
        fs::remove_dir_all(dir).unwrap()
    }
}
