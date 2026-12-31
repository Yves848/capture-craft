//! Hyprland, par sa prise de commandes — issue #82, ADR 0057.
//!
//! Wayland ne laisse une application ni placer ses fenêtres, ni les cacher, ni les garder
//! au-dessus des autres, ni savoir où est le pointeur, ni prendre un raccourci global : c'est
//! au compositeur de le faire. Hyprland, celui d'Omarchy, répond à tout cela par deux prises
//! de son dossier d'exécution : `.socket.sock`, une question et sa réponse, et `.socket2.sock`,
//! le fil des événements.
//!
//! La panne silencieuse : **le rechargement de la configuration**. Hyprland recharge la sienne
//! dès qu'un de ses fichiers change — un thème choisi dans Omarchy y suffit —, et oublie tout
//! ce qui lui a été ajouté depuis : nos règles de fenêtres et nos raccourcis disparaissent
//! sans rien dire. Le fil des événements l'annonce ; [`Regles`] est alors redit, et les
//! raccourcis aussi (`raccourci.rs`).

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::capture::nos_fenetres::{ACCUEIL, Ephemere};
use crate::langue::tr;
use crate::selection::verrou;

/// L'identifiant de nos fenêtres, celui de `capture-craft.desktop`.
pub const APPLICATION: &str = "capture-craft";

/// L'espace de travail où attend ce qui est caché : l'accueil et les épingles.
///
/// Un espace ordinaire, que rien ne montre, et pas un espace spécial, où `render_unfocused` est
/// sans effet dès qu'un écran montre un espace spécial, n'importe lequel : Hyprland y tient alors
/// toute fenêtre pour visible, et ne lui demande plus d'images (`Renderer.cpp`,
/// `shouldRenderWindow`, 0.57.2). La fenêtre principale s'arrêterait dès la sélection ouverte,
/// sans un mot. La barre d'Omarchy ne montre pas les espaces nommés.
pub const COULISSES: &str = "capture-craft-coulisses";

/// Le délai d'une réponse. Hyprland répond en une fraction de milliseconde ; un compositeur
/// figé ne doit pas figer l'application avec lui.
const DELAI: Duration = Duration::from_secs(2);

// --- Les prises -----------------------------------------------------------------------------

/// Le dossier des prises de la session, si Hyprland la mène. Jamais sous test : les essais
/// poseraient leurs règles et leurs raccourcis dans la session de qui les lance.
fn dossier() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    let instance = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").filter(|v| !v.is_empty())?;
    let execution = std::env::var_os("XDG_RUNTIME_DIR").filter(|v| !v.is_empty())?;
    let dossier = PathBuf::from(execution).join("hypr").join(instance);
    dossier.join(".socket.sock").exists().then_some(dossier)
}

/// La session est-elle menée par Hyprland ?
pub fn present() -> bool {
    dossier().is_some()
}

/// Pose une question à Hyprland et rend sa réponse.
fn demander(question: &str) -> Result<String, String> {
    let echec = |e: std::io::Error| (tr().systeme.hyprland_muet)(&e.to_string());
    let dossier = dossier().ok_or(tr().systeme.sans_hyprland)?;
    let mut prise = UnixStream::connect(dossier.join(".socket.sock")).map_err(echec)?;
    prise.set_read_timeout(Some(DELAI)).map_err(echec)?;
    prise.set_write_timeout(Some(DELAI)).map_err(echec)?;
    prise.write_all(question.as_bytes()).map_err(echec)?;
    let mut reponse = Vec::new();
    prise.read_to_end(&mut reponse).map_err(echec)?;
    Ok(String::from_utf8_lossy(&reponse).into_owned())
}

fn lire<T: serde::de::DeserializeOwned>(quoi: &str) -> Result<T, String> {
    let reponse = demander(&format!("j/{quoi}"))?;
    serde_json::from_str(&reponse).map_err(|e| (tr().systeme.hyprland_muet)(&e.to_string()))
}

/// Fait exécuter `lua` par Hyprland. Sa réponse est `ok`, ou l'erreur.
pub fn evaluer(lua: &str) -> Result<(), String> {
    let reponse = demander(&format!("eval {lua}"))?;
    match reponse.trim() {
        "ok" => Ok(()),
        autre => Err((tr().systeme.hyprland_muet)(autre)),
    }
}

/// Un texte de Lua, entre guillemets.
pub fn texte_lua(texte: &str) -> String {
    let mut ecrit = String::with_capacity(texte.len() + 2);
    ecrit.push('"');
    for c in texte.chars() {
        match c {
            '"' | '\\' => ecrit.extend(['\\', c]),
            '\n' => ecrit.push_str("\\n"),
            '\r' => ecrit.push_str("\\r"),
            '\0' => ecrit.push_str("\\0"),
            _ => ecrit.push(c),
        }
    }
    ecrit.push('"');
    ecrit
}

// --- Les écrans et les fenêtres ---------------------------------------------------------------

#[derive(Clone, Debug, Default, Deserialize, PartialEq)]
struct EspaceDit {
    #[serde(default)]
    name: String,
}

#[derive(Clone, Debug, Deserialize)]
struct MoniteurDit {
    id: i64,
    name: String,
    width: f64,
    height: f64,
    x: f64,
    y: f64,
    scale: f64,
    #[serde(default)]
    transform: i64,
    #[serde(default)]
    reserved: [f64; 4],
    #[serde(default)]
    focused: bool,
    #[serde(default)]
    disabled: bool,
    #[serde(default, rename = "activeWorkspace")]
    active_workspace: EspaceDit,
    #[serde(default, rename = "specialWorkspace")]
    special_workspace: EspaceDit,
    #[serde(default = "oui", rename = "hardwareCursorsInUse")]
    pointeur_materiel: bool,
}

fn oui() -> bool {
    true
}

/// Un écran de Hyprland.
#[derive(Clone, Debug, PartialEq)]
pub struct Moniteur {
    pub id: i64,
    pub nom: String,
    /// x, y, largeur, hauteur, en points : le repère où Hyprland place les fenêtres.
    pub cadre: [f64; 4],
    /// Le cadre moins ce que la barre et les autres surfaces d'ancrage réservent.
    pub zone_utile: [f64; 4],
    /// Celui qui a le clavier.
    pub actif: bool,
    /// L'espace de travail montré, et l'espace spécial ouvert par-dessus, s'il y en a un.
    pub espace: String,
    pub special: Option<String>,
    /// Son pointeur est dessiné dans l'image de l'écran, et pas posé par-dessus par la carte
    /// graphique : une capture l'emporte.
    pub pointeur_dessine: bool,
    /// Un écran sans carte graphique derrière lui : celui d'un bureau à distance.
    pub sans_carte: bool,
    /// Combien de pixels font un point.
    pub echelle: f64,
    /// Comment l'image est tournée ou retournée, dans l'ordre de `wl_output`.
    pub transformation: i64,
}

impl Moniteur {
    /// La place la plus proche de `place` d'où une fenêtre de cette taille tient sur l'écran.
    fn contenir(&self, [x, y]: [f64; 2], [l, h]: [f64; 2]) -> [f64; 2] {
        let [a, b, el, eh] = self.zone_utile;
        [x.min(a + el - l).max(a), y.min(b + eh - h).max(b)]
    }
}

impl From<MoniteurDit> for Moniteur {
    fn from(m: MoniteurDit) -> Moniteur {
        let sans_carte = m.name.starts_with("HEADLESS");
        // Un quart de tour échange la largeur et la hauteur : les transformations impaires.
        let (l, h) = if m.transform % 2 == 1 {
            (m.height, m.width)
        } else {
            (m.width, m.height)
        };
        let echelle = if m.scale > 0.0 { m.scale } else { 1.0 };
        let (l, h) = ((l / echelle).round(), (h / echelle).round());
        let [gauche, haut, droite, bas] = m.reserved;
        Moniteur {
            id: m.id,
            nom: m.name,
            cadre: [m.x, m.y, l, h],
            zone_utile: [
                m.x + gauche,
                m.y + haut,
                (l - gauche - droite).max(1.0),
                (h - haut - bas).max(1.0),
            ],
            actif: m.focused,
            espace: m.active_workspace.name,
            special: Some(m.special_workspace.name).filter(|n| !n.is_empty()),
            // Un écran sans carte se dit « matériel » lui aussi, et le dessine pourtant.
            pointeur_dessine: !m.pointeur_materiel || sans_carte,
            sans_carte,
            echelle,
            transformation: m.transform,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
struct FenetreDite {
    address: String,
    #[serde(default)]
    mapped: bool,
    #[serde(default)]
    hidden: bool,
    at: [f64; 2],
    size: [f64; 2],
    #[serde(default)]
    workspace: EspaceDit,
    #[serde(default)]
    floating: bool,
    #[serde(default)]
    pinned: bool,
    #[serde(default)]
    fullscreen: i64,
    #[serde(default, rename = "allowedOverFullscreen")]
    allowed_over_fullscreen: bool,
    monitor: i64,
    #[serde(default)]
    class: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    pid: i64,
}

/// Une fenêtre de Hyprland.
#[derive(Clone, Debug, PartialEq)]
pub struct Client {
    pub adresse: String,
    pub classe: String,
    pub titre: String,
    /// Sans la bordure, dans le repère de [`Moniteur::cadre`].
    pub cadre: [f64; 4],
    pub espace: String,
    pub moniteur: i64,
    pub pid: i64,
    pub flottante: bool,
    pub epinglee: bool,
    pub plein_ecran: bool,
    /// Une fenêtre flottante que Hyprland laisse au-dessus d'une fenêtre en plein écran.
    par_dessus_le_plein_ecran: bool,
    cachee: bool,
}

impl From<FenetreDite> for Client {
    fn from(c: FenetreDite) -> Client {
        Client {
            adresse: c.address,
            classe: c.class,
            titre: c.title,
            cadre: [c.at[0], c.at[1], c.size[0], c.size[1]],
            espace: c.workspace.name,
            moniteur: c.monitor,
            pid: c.pid,
            flottante: c.floating,
            epinglee: c.pinned,
            // 1 : agrandie, la barre reste ; 2 : plein écran.
            plein_ecran: c.fullscreen > 0,
            par_dessus_le_plein_ecran: c.allowed_over_fullscreen,
            cachee: c.hidden || !c.mapped,
        }
    }
}

pub fn moniteurs() -> Result<Vec<Moniteur>, String> {
    Ok(ranger_les_moniteurs(lire("monitors")?))
}

fn ranger_les_moniteurs(dits: Vec<MoniteurDit>) -> Vec<Moniteur> {
    dits.into_iter()
        .filter(|m| !m.disabled)
        .map(Moniteur::from)
        .collect()
}

/// Toutes les fenêtres, dans l'ordre où Hyprland les range : parmi les flottantes, la
/// dernière est la plus en avant.
pub fn clients() -> Result<Vec<Client>, String> {
    Ok(lire::<Vec<FenetreDite>>("clients")?
        .into_iter()
        .map(Client::from)
        .collect())
}

/// Où est le pointeur, dans le repère de [`Moniteur::cadre`].
pub fn pointeur() -> Result<[f64; 2], String> {
    #[derive(Deserialize)]
    struct Point {
        x: f64,
        y: f64,
    }
    lire::<Point>("cursorpos").map(|p| [p.x, p.y])
}

/// Les fenêtres qui paraissent à l'écran, de la plus en avant à la plus en arrière.
///
/// Hyprland ne donne pas cet ordre : il se déduit. Sur chaque écran, l'espace spécial est
/// au-dessus de l'autre ; dans un espace, une fenêtre en plein écran couvre tout, sauf les
/// flottantes qu'il laisse passer devant ; les flottantes sont au-dessus de celles qui se
/// partagent l'écran, et une fenêtre épinglée au-dessus des flottantes, sur tout espace.
pub fn a_l_ecran<'a>(clients: &'a [Client], moniteurs: &[Moniteur]) -> Vec<&'a Client> {
    let mut vues: Vec<(u8, &Client)> = Vec::new();
    for moniteur in moniteurs {
        let sur = |espace: &str| -> Vec<&'a Client> {
            clients
                .iter()
                .filter(|c| !c.cachee && c.moniteur == moniteur.id && c.espace == espace)
                .collect()
        };
        for (special, espace) in [
            (true, moniteur.special.as_deref()),
            (false, Some(moniteur.espace.as_str())),
        ] {
            let Some(espace) = espace else { continue };
            let ici = sur(espace);
            let couvert = ici.iter().any(|c| c.plein_ecran);
            for client in ici {
                if couvert && !client.plein_ecran && !client.par_dessus_le_plein_ecran {
                    continue;
                }
                let rang = match (special, client) {
                    (_, c) if c.epinglee => 1,
                    (true, c) if c.flottante && !c.plein_ecran => 0,
                    (true, _) => 2,
                    (false, c) if c.flottante && !c.plein_ecran => 3,
                    (false, _) => 4,
                };
                vues.push((rang, client));
            }
        }
        // Une fenêtre épinglée garde l'espace où elle l'a été, et paraît sur tous.
        for client in clients {
            if client.epinglee
                && !client.cachee
                && client.moniteur == moniteur.id
                && !vues.iter().any(|(_, c)| c.adresse == client.adresse)
            {
                vues.push((1, client));
            }
        }
    }
    // La dernière rangée est la plus en avant, à rang égal.
    vues.reverse();
    vues.sort_by_key(|(rang, _)| *rang);
    vues.into_iter().map(|(_, c)| c).collect()
}

/// Notre fenêtre titrée `titre`.
fn la_notre(titre: &str) -> Option<Client> {
    les_notres().ok()?.into_iter().find(|c| c.titre == titre)
}

/// Nos fenêtres, sans celles des sélections déjà fermées.
fn les_notres() -> Result<Vec<Client>, String> {
    let pid = i64::from(std::process::id());
    Ok(sans_les_partantes(clients()?, pid, &mut verrou(&PARTANTES)))
}

/// Les adresses des fenêtres de sélection fermées que Hyprland listait encore à l'ouverture de la
/// suivante.
static PARTANTES: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Celles de `clients` qui sont à une sélection : à l'ouverture d'une autre, elles s'en vont.
fn partantes(clients: &[Client], pid: i64) -> Vec<String> {
    let prefixe = format!("{}-", Ephemere::Selection.prefixe());
    clients
        .iter()
        .filter(|c| c.pid == pid && c.titre.starts_with(&prefixe))
        .map(|c| c.adresse.clone())
        .collect()
}

/// Nos fenêtres parmi `clients`. Une sélection rouverte aussitôt a les titres de la précédente :
/// prise pour elle, une fenêtre détruite changerait de taille, et winit s'arrête net. Une adresse
/// que Hyprland ne liste plus peut resservir : elle s'oublie.
fn sans_les_partantes(clients: Vec<Client>, pid: i64, partantes: &mut Vec<String>) -> Vec<Client> {
    partantes.retain(|adresse| clients.iter().any(|c| c.adresse == *adresse));
    clients
        .into_iter()
        .filter(|c| c.pid == pid && !partantes.contains(&c.adresse))
        .collect()
}

// --- Les règles de nos fenêtres -----------------------------------------------------------------

/// Les règles posées à Hyprland, par leur nom : une règle du même nom remplace la précédente.
/// Gardées pour être redites après un rechargement de sa configuration.
static REGLES: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

/// Ce qui vaut pour toutes nos petites fenêtres : rien de ce qu'une configuration donne aux
/// fenêtres de tout le monde — bordure, transparence, flou, entrée animée — ne les déforme.
const NUE: &str = "no_anim=true, no_blur=true, no_dim=true, border_size=0, \
                   opacity=\"1.0 override 1.0 override 1.0 override\"";

/// Une règle de fenêtre, en Lua. `titre` : une expression régulière.
fn regle(nom: &str, titre: &str, effets: &str) -> String {
    regle_sur(nom, "title", &format!("^{titre}$"), effets)
}

/// Une règle pour celles de nos fenêtres dont le `critere` vaut `valeur`.
fn regle_sur(nom: &str, critere: &str, valeur: &str, effets: &str) -> String {
    format!(
        "hl.window_rule({{name={}, match={{class={}, {critere}={}}}, {effets}}})",
        texte_lua(&format!("capture-craft-{nom}")),
        texte_lua(&format!("^{APPLICATION}$")),
        texte_lua(valeur),
    )
}

/// Les règles qui valent tout le temps de l'application.
fn regles_permanentes() -> Vec<(&'static str, String)> {
    let numero = r"\d+";
    vec![
        // `render_unfocused` : cachée, la fenêtre principale continue de passer. Sans lui,
        // Hyprland cesse de lui demander des images, et eframe ne crée plus aucune fenêtre
        // fille : la sélection ne s'ouvrirait jamais.
        (
            "accueil",
            regle(
                "accueil",
                ACCUEIL,
                "float=true, center=true, no_anim=true, render_unfocused=true",
            ),
        ),
        (
            "vignettes",
            regle(
                "vignettes",
                &Ephemere::Vignette.titre(numero),
                &format!("float=true, pin=true, rounding={RAYON_DES_CARTES}, {NUE}"),
            ),
        ),
        (
            "panneaux",
            regle(
                "panneaux",
                &Ephemere::Panneau.titre(numero),
                &format!(
                    "float=true, pin=true, no_initial_focus=true, \
                     rounding={RAYON_DES_CARTES}, {NUE}"
                ),
            ),
        ),
        // Une fenêtre de travail écartée passe par les coulisses : elle continue de se dessiner,
        // sans quoi eframe attendrait sa prochaine image, et l'application avec.
        (
            ECARTEE,
            regle_sur(
                ECARTEE,
                "tag",
                &format!("{APPLICATION}-{ECARTEE}"),
                "no_anim=true, render_unfocused=true",
            ),
        ),
        (
            "epingles",
            regle(
                "epingles",
                &Ephemere::Epingle.titre(numero),
                &format!("float=true, pin=true, rounding={RAYON_DES_CARTES}, {NUE}"),
            ),
        ),
    ]
}

/// Le rayon des coins des cartes et des épingles, en points : celui des autres systèmes.
pub const RAYON_DES_CARTES: u32 = 12;

/// Pose ou remplace la règle `nom`.
fn poser_la_regle(nom: &str, lua: String) -> Result<(), String> {
    let mut regles = verrou(&REGLES);
    if regles.get(nom) == Some(&lua) {
        return Ok(());
    }
    evaluer(&lua)?;
    regles.insert(nom.to_owned(), lua);
    Ok(())
}

/// Retire la règle `nom`. Hyprland n'oublie une règle qu'au rechargement : elle est éteinte.
fn retirer_la_regle(nom: &str) {
    if verrou(&REGLES).remove(nom).is_some() {
        let _ = evaluer(&format!(
            "hl.window_rule({{name={}, enabled=false}})",
            texte_lua(&format!("capture-craft-{nom}"))
        ));
    }
}

/// À appeler avant d'ouvrir la première fenêtre : une règle ne place que les fenêtres qui
/// s'ouvrent après elle.
pub fn installer_les_regles() -> Result<(), String> {
    for (nom, lua) in regles_permanentes() {
        poser_la_regle(nom, lua)?;
    }
    Ok(())
}

/// Redit toutes les règles : Hyprland vient de recharger sa configuration.
pub fn redire_les_regles() {
    if let Some(remplace) = verrou(&REMPLACE).as_mut() {
        remplace.reglages.clear();
    }
    for lua in verrou(&REGLES).values() {
        let _ = evaluer(lua);
    }
}

/// La règle qui ouvre la fenêtre de sélection de l'écran `rang` en plein écran sur lui, dans
/// un espace spécial à elle. Elle passe ainsi devant la barre et devant une fenêtre déjà en
/// plein écran, sans l'en faire sortir.
///
/// `clavier` : elle le prend en s'ouvrant, celle de l'écran du pointeur. Les autres s'ouvrent
/// sans rien activer (`silent`) : Hyprland mène le pointeur au milieu de ce qu'il active. Et
/// le clavier ne se donne pas après coup : viser une fenêtre d'un espace spécial quand un
/// autre écran est actif amène cet espace sur cet autre écran.
fn regle_de_selection(rang: usize, ecran: &str, clavier: bool) -> String {
    let silence = if clavier { "" } else { " silent" };
    regle(
        &format!("selection-{rang}"),
        &Ephemere::Selection.titre(rang),
        &format!(
            "workspace={}, monitor={}, fullscreen=true, no_initial_focus={}, rounding=0, \
             no_shadow=true, {NUE}",
            texte_lua(&espace_de_selection(rang)),
            texte_lua(&format!("{ecran}{silence}")),
            !clavier,
        ),
    )
}

fn espace_de_selection(rang: usize) -> String {
    format!("special:capture-craft-selection-{rang}")
}

/// À appeler avant d'ouvrir les fenêtres de sélection : le rang de chacune, son écran, et si
/// elle prend le clavier.
pub fn preparer_la_selection<'a>(
    ecrans: impl IntoIterator<Item = (usize, &'a str, bool)>,
) -> Result<(), String> {
    let moniteurs = moniteurs()?;
    // Sans cette liste, la capture part quand même.
    let listees = clients().unwrap_or_default();
    *verrou(&PARTANTES) = partantes(&listees, i64::from(std::process::id()));
    let mut remplaces = Vec::new();
    for (rang, ecran, clavier) in ecrans {
        poser_la_regle(
            &format!("selection-{rang}"),
            regle_de_selection(rang, ecran, clavier),
        )?;
        remplaces.push((
            ecran.to_owned(),
            moniteurs
                .iter()
                .find(|m| m.nom == ecran)
                .and_then(|m| m.special.clone()),
            espace_de_selection(rang),
        ));
    }
    suspendre(remplaces)
}

/// Ce qui ouvre cette fenêtre de sélection sur son écran est-il posé ? Pas pour les écrans
/// inventés de la capture factice, que Hyprland ne connaît pas.
pub fn selection_preparee(rang: usize) -> bool {
    verrou(&REGLES).contains_key(&format!("selection-{rang}"))
}

/// Veille à ce que Hyprland montre la sélection, et rend le clavier à la fenêtre de l'écran
/// `rang`, celui du pointeur, si aucune de celles-ci ne l'a. Les nôtres s'effacent avant elle, et
/// Hyprland rend le clavier à la fenêtre d'avant, parfois sur un autre écran, qu'il active : la
/// sélection s'ouvrait alors sans clavier, `Échap` et les lettres sans effet jusqu'au premier
/// mouvement de la souris. Rend faux si cette sélection n'est pas de Hyprland : il n'y a pas à y
/// revenir.
pub fn tenir_la_selection(rang: usize) -> bool {
    #[derive(Deserialize)]
    struct Active {
        #[serde(default)]
        title: String,
        #[serde(default)]
        pid: i64,
    }
    if !selection_preparee(rang) {
        return false;
    }
    let Ok(active) = lire::<Active>("activewindow") else {
        return true;
    };
    let nous = i64::from(std::process::id());
    let titre = (active.pid == nous).then_some(active.title);
    let (Ok(moniteurs), Ok(nos)) = (moniteurs(), les_notres()) else {
        return true;
    };
    let voulu = Ephemere::Selection.titre(rang);
    let Some(fenetre) = nos.iter().find(|c| c.titre == voulu) else {
        return true;
    };
    let ouverts = (verrou(&REMPLACE).as_ref()).map_or_else(Vec::new, |r| r.ecrans.clone());
    let mut gestes = gestes_pour_remontrer(&ouverts, &nos, &moniteurs);
    // Remontrer active un autre écran : le clavier est à redonner.
    let titre = titre.filter(|_| gestes.is_empty());
    gestes.extend(gestes_pour_le_clavier(
        titre.as_deref(),
        fenetre,
        &moniteurs,
    ));
    if !gestes.is_empty() {
        faire_sans_le_pointeur(&gestes);
    }
    true
}

/// Ce qui remontre l'espace d'une sélection ouverte que son écran ne montre pas. Hyprland le
/// referme parfois en l'ouvrant : il active au passage la dernière fenêtre de l'espace d'en
/// dessous, si elle est affichée sur un autre écran. La sélection restait alors invisible, et rien
/// ne le disait ; sa fenêtre n'a pas non plus reçu le plein écran de sa règle.
fn gestes_pour_remontrer(
    ouverts: &[(String, Option<String>, String)],
    nos: &[Client],
    moniteurs: &[Moniteur],
) -> Vec<String> {
    ouverts
        .iter()
        .filter_map(|(ecran, _, espace)| {
            let m = moniteurs.iter().find(|m| m.nom == *ecran)?;
            let fenetre = nos.iter().find(|c| c.espace == *espace)?;
            (m.special.as_ref() != Some(espace)).then(|| {
                let nom = espace.strip_prefix("special:").unwrap_or(espace);
                [
                    format!("focus({{monitor={}}})", texte_lua(ecran)),
                    format!("workspace.toggle_special({})", texte_lua(nom)),
                    format!(
                        "window.fullscreen({{mode=\"fullscreen\", action=\"set\", window={}}})",
                        fenetre_lua(fenetre)
                    ),
                ]
            })
        })
        .flatten()
        .collect()
}

/// `active` : le titre de la nôtre qui a le clavier. L'écran d'abord : viser une fenêtre d'un
/// espace spécial quand un autre écran est actif amène cet espace sur cet autre écran.
fn gestes_pour_le_clavier(
    active: Option<&str>,
    selection: &Client,
    moniteurs: &[Moniteur],
) -> Vec<String> {
    let prefixe = format!("{}-", Ephemere::Selection.prefixe());
    if active.is_some_and(|titre| titre.starts_with(&prefixe)) {
        return Vec::new();
    }
    let ecran = moniteurs.iter().find(|m| m.id == selection.moniteur);
    ecran
        .map(|m| format!("focus({{monitor={}}})", texte_lua(&m.nom)))
        .into_iter()
        .chain([format!("focus({{window={}}})", fenetre_lua(selection))])
        .collect()
}

// --- Les espaces de la sélection -----------------------------------------------------------------

/// Ce que la sélection suspend ou remplace, à rendre quand elle se ferme.
struct Remplace {
    /// L'espace spécial ouvert sur chaque écran avant elle, et celui qu'elle y ouvre.
    ecrans: Vec<(String, Option<String>, String)>,
    /// De quoi rendre à la configuration ce qui en est suspendu, en Lua. Vide si elle a été
    /// rechargée depuis : elle s'est rendue seule.
    reglages: String,
}

static REMPLACE: Mutex<Option<Remplace>> = Mutex::new(None);

/// Les deux animations d'un espace spécial, qui s'ouvre et se ferme.
const ANIMATIONS: [&str; 2] = ["specialWorkspaceIn", "specialWorkspaceOut"];

#[derive(Clone, Debug, Default, Deserialize)]
struct AnimationDite {
    name: String,
    #[serde(default)]
    enabled: bool,
    #[serde(default)]
    speed: f64,
    #[serde(default)]
    bezier: String,
    #[serde(default)]
    style: String,
    #[serde(default)]
    overridden: bool,
}

/// Coupe ou non le pavé tactile pendant la frappe, en Lua.
fn couper_le_pave(oui: bool) -> String {
    format!(" hl.config({{input={{touchpad={{disable_while_typing={oui}}}}}}})")
}

/// Ce que la sélection suspend, en Lua. `pave_coupe` : le pavé tactile se coupe pendant la
/// frappe, le défaut de Hyprland. Une touche tenue compte pour de la frappe : Espace tenue, le
/// pavé ne bougerait plus rien, et la zone ne se déplacerait qu'à la souris (issue #241).
fn suspendre_les_reglages(pave_coupe: bool) -> String {
    let mut lua = format!(
        "hl.config({{decoration={{dim_special=0}}}}) {}",
        ANIMATIONS
            .map(|nom| format!("hl.animation({{leaf={}, enabled=false}})", texte_lua(nom)))
            .join(" ")
    );
    if pave_coupe {
        lua += &couper_le_pave(false);
    }
    lua
}

/// De quoi rendre ces animations, cet assombrissement et la coupure du pavé tactile.
fn rendre_les_reglages(
    animations: &[AnimationDite],
    assombrissement: f64,
    pave_coupe: bool,
) -> String {
    let reglee = |nom: &str| animations.iter().find(|a| a.name == nom && a.overridden);
    let mut lua = format!("hl.config({{decoration={{dim_special={assombrissement}}}}})");
    for nom in ANIMATIONS {
        // Celle que rien ne règle suit la plus proche de ses parentes qui l'est.
        let Some(a) = [nom, "specialWorkspace", "workspaces", "global"]
            .into_iter()
            .find_map(reglee)
        else {
            continue;
        };
        lua += &format!(
            " hl.animation({{leaf={}, enabled={}",
            texte_lua(nom),
            a.enabled
        );
        if a.enabled {
            lua += &format!(", speed={}, bezier={}", a.speed, texte_lua(&a.bezier));
            if !a.style.is_empty() {
                lua += &format!(", style={}", texte_lua(&a.style));
            }
        }
        lua += "})";
    }
    if pave_coupe {
        lua += &couper_le_pave(true);
    }
    lua
}

/// Ouvre la place de la sélection : retient ce qu'elle remplace, et suspend ce que la
/// configuration fait d'un espace spécial. Celle d'Omarchy le fait descendre du haut, et
/// assombrit de 60 % tout ce qui est dessous.
fn suspendre(ecrans: Vec<(String, Option<String>, String)>) -> Result<(), String> {
    #[derive(Deserialize)]
    struct Reglage {
        float: f64,
    }
    #[derive(Deserialize)]
    struct Coupure {
        bool: bool,
    }
    // Une sélection dont les espaces sont restés : ce qu'elle a suspendu est encore à rendre.
    fermer_la_selection();
    let (animations, _): (Vec<AnimationDite>, serde_json::Value) = lire("animations")?;
    let assombrissement = lire::<Reglage>("getoption decoration:dim_special")?.float;
    // Illisible, il reste tel quel : la capture n'en dépend pas.
    let pave_coupe = lire::<Coupure>("getoption input:touchpad:disable_while_typing")
        .is_ok_and(|reglage| reglage.bool);
    *verrou(&REMPLACE) = Some(Remplace {
        ecrans,
        reglages: rendre_les_reglages(&animations, assombrissement, pave_coupe),
    });
    evaluer(&suspendre_les_reglages(pave_coupe))
}

/// Ferme l'espace de la sélection sur chaque écran, en y rendant l'espace spécial d'avant.
/// L'écran actif passe en dernier : il le reste.
fn gestes_pour_fermer(
    ecrans: &[(String, Option<String>, String)],
    moniteurs: &[Moniteur],
) -> Vec<String> {
    let mut a_fermer: Vec<_> = moniteurs
        .iter()
        .filter_map(|m| {
            let (_, avant, le_notre) = ecrans.iter().find(|(nom, ..)| *nom == m.nom)?;
            // Basculer un espace déjà fermé le rouvrirait.
            (m.special.as_ref() == Some(le_notre)).then(|| (m, avant.as_ref().unwrap_or(le_notre)))
        })
        .collect();
    a_fermer.sort_by_key(|(m, _)| m.actif);
    let mut gestes: Vec<_> = a_fermer
        .iter()
        .flat_map(|(m, espace)| {
            let nom = espace.strip_prefix("special:").unwrap_or(espace);
            [
                format!("focus({{monitor={}}})", texte_lua(&m.nom)),
                format!("workspace.toggle_special({})", texte_lua(nom)),
            ]
        })
        .collect();
    if let Some(actif) = moniteurs.iter().find(|m| m.actif)
        && a_fermer.last().is_some_and(|(m, _)| !m.actif)
    {
        gestes.push(format!("focus({{monitor={}}})", texte_lua(&actif.nom)));
    }
    gestes
}

/// Activer un écran mène le pointeur en son milieu : il est remis où il était.
fn faire_sans_le_pointeur(gestes: &[String]) {
    let _ = evaluer(&format!(
        "local p=hl.get_cursor_pos() {} hl.dispatch(hl.dsp.cursor.move({{x=p.x, y=p.y}}))",
        en_lua(gestes)
    ));
}

/// Sépare l'espace de sélection de l'écran `rang` de ceux des autres.
fn autres_que(
    ecrans: Vec<(String, Option<String>, String)>,
    rang: usize,
) -> (
    Vec<(String, Option<String>, String)>,
    Vec<(String, Option<String>, String)>,
) {
    let garde = espace_de_selection(rang);
    ecrans
        .into_iter()
        .partition(|(.., le_notre)| *le_notre == garde)
}

/// Ferme la sélection sur les autres écrans que `rang`, où l'on annote la capture qu'on y a
/// prise (ADR 0060) : leurs fenêtres s'en vont, et l'espace resté ouvert y cacherait le
/// bureau. L'écran gardé devient l'actif, avec le clavier : on a pu le choisir au clavier,
/// depuis un autre. Ce que la sélection a suspendu reste suspendu jusqu'à sa fermeture.
pub fn ne_garder_que(rang: usize) {
    let (garde, autres) = {
        let mut remplace = verrou(&REMPLACE);
        let Some(remplace) = remplace.as_mut() else {
            return;
        };
        let (garde, autres) = autres_que(std::mem::take(&mut remplace.ecrans), rang);
        remplace.ecrans = garde.clone();
        (garde, autres)
    };
    let Ok(moniteurs) = moniteurs() else {
        return;
    };
    let mut gestes = gestes_pour_fermer(&autres, &moniteurs);
    let actif = moniteurs.iter().find(|m| m.actif).map(|m| &m.nom);
    if let Some((ecran, ..)) = garde.first()
        && (!gestes.is_empty() || actif != Some(ecran))
    {
        gestes.push(format!("focus({{monitor={}}})", texte_lua(ecran)));
    }
    if !gestes.is_empty() {
        faire_sans_le_pointeur(&gestes);
    }
}

/// Ferme les espaces de la sélection et rend ce qu'elle a suspendu, sans attendre que ses
/// fenêtres se ferment : à appeler avant d'en ouvrir une autre. Ouverte dans un de ces
/// espaces, elle le garderait : le bureau resterait assombri, et sans clavier.
pub fn fermer_la_selection() {
    let Some(remplace) = verrou(&REMPLACE).take() else {
        return;
    };
    let gestes = moniteurs()
        .map(|m| gestes_pour_fermer(&remplace.ecrans, &m))
        .unwrap_or_default();
    faire_sans_le_pointeur(&gestes);
    if !remplace.reglages.is_empty() {
        let _ = evaluer(&remplace.reglages);
    }
}

// --- Le pointeur des captures --------------------------------------------------------------------

/// Ce que met un écran sans carte à se redessiner sans son pointeur.
const IMAGE_SUIVANTE: std::time::Duration = std::time::Duration::from_millis(450);

/// Le pointeur, caché tant que ceci vit.
pub struct SansPointeur(());

impl SansPointeur {
    /// Cache le pointeur s'il est dessiné dans l'image d'un de ces écrans : `grim` l'emporte
    /// alors, qu'on le lui demande ou non.
    pub fn si_besoin(moniteurs: &[Moniteur]) -> Option<SansPointeur> {
        #[derive(Deserialize)]
        struct Reglage {
            #[serde(default)]
            int: i64,
            #[serde(default)]
            bool: bool,
        }
        let deja =
            lire::<Reglage>("getoption cursor:invisible").is_ok_and(|r| r.bool || r.int != 0);
        let cache = moniteurs.iter().any(|m| m.pointeur_dessine)
            && !deja
            && evaluer("hl.config({cursor={invisible=true}})").is_ok();
        // Un écran sans carte ne se redessine pas aussitôt : son image garde le pointeur
        // jusqu'à 0,4 s. On ne paie cette attente que si le pointeur y est.
        if cache
            && let Ok([x, y]) = pointeur()
            && moniteurs.iter().any(|m| {
                let [gauche, haut, l, h] = m.cadre;
                m.sans_carte && (gauche..gauche + l).contains(&x) && (haut..haut + h).contains(&y)
            })
        {
            std::thread::sleep(IMAGE_SUIVANTE);
        }
        cache.then_some(SansPointeur(()))
    }
}

impl Drop for SansPointeur {
    fn drop(&mut self) {
        let _ = evaluer("hl.config({cursor={invisible=false}})");
    }
}

// --- Les gestes sur nos fenêtres ------------------------------------------------------------------

fn fenetre_lua(client: &Client) -> String {
    texte_lua(&format!("address:{}", client.adresse))
}

/// Fait faire ces gestes d'un seul tenant : rien ne se dessine entre deux.
fn faire(gestes: &[String]) -> Result<(), String> {
    evaluer(&en_lua(gestes))
}

fn en_lua(gestes: &[String]) -> String {
    let lua: Vec<String> = gestes
        .iter()
        .map(|g| format!("hl.dispatch(hl.dsp.{g})"))
        .collect();
    lua.join(" ")
}

fn deplacement(fenetre: &str, [x, y]: [f64; 2]) -> String {
    format!(
        "window.move({{x={}, y={}, window={fenetre}}})",
        x.round(),
        y.round()
    )
}

/// Le suivi d'une fenêtre que l'application place elle-même : une vignette, une épingle.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Suivi {
    annoncee: bool,
    posee: Option<[f64; 2]>,
    essais: u16,
    taille: Option<[f64; 2]>,
    /// Son coin quand une autre taille lui a été demandée, et quand on l'a retenu.
    coin: Option<([f64; 2], Instant)>,
}

impl Suivi {
    /// Le coin à garder pendant qu'elle change de taille. Hyprland la recentre à chaque taille
    /// qu'elle demande, et un cran de molette en demande une vingtaine : relu à chaque fois, le
    /// coin dériverait. Passé [`CALME`], elle est où on l'a mise.
    fn tenir_le_coin(&mut self, actuel: [f64; 2], maintenant: Instant) -> [f64; 2] {
        match self.coin {
            Some((coin, quand)) if maintenant.duration_since(quand) < CALME => coin,
            _ => {
                self.coin = Some((actuel, maintenant));
                actuel
            }
        }
    }
}

/// Les passes pendant lesquelles on attend qu'une fenêtre annoncée s'ouvre.
const ESSAIS: u16 = 600;
/// Après une taille demandée, le temps que Hyprland la donne.
const CALME: Duration = Duration::from_millis(300);

/// Tient à `place` la fenêtre titrée `titre`, à appeler à chaque passe avant de la montrer.
/// `clavier` : elle le prend en s'ouvrant. Rend vrai s'il faut y revenir.
///
/// Avant son ouverture, c'est une règle qui la place : placée après seulement, elle
/// paraîtrait un instant au milieu de l'écran. Ensuite, un déplacement.
pub fn tenir_a(titre: &str, place: [f64; 2], clavier: bool, suivi: &mut Suivi) -> bool {
    let place = place.map(f64::round);
    if suivi.posee == Some(place) {
        return false;
    }
    let regle = format!("place-{titre}");
    if !suivi.annoncee {
        suivi.annoncee = true;
        if let Some(lua) = moniteurs()
            .ok()
            .and_then(|m| regle_de_place(&regle, titre, place, clavier, &m))
        {
            let _ = poser_la_regle(&regle, lua);
        }
        return true;
    }
    if deplacer(titre, place) {
        suivi.posee = Some(place);
        suivi.essais = 0;
        retirer_la_regle(&regle);
        return false;
    }
    suivi.essais += 1;
    suivi.essais < ESSAIS
}

/// Tient à `taille` la fenêtre titrée `titre`, à appeler à chaque passe, avant [`tenir_a`].
/// Hyprland garde sa taille à une fenêtre flottante qui en demande une autre, et borne ce
/// qu'on lui donne à ce qu'elle accepte : il faut y revenir jusqu'à ce qu'elle l'ait dit.
/// Rend vrai s'il faut y revenir.
pub fn tenir_la_taille(titre: &str, taille: [f64; 2], suivi: &mut Suivi) -> bool {
    let taille = taille.map(f64::round);
    if suivi.taille == Some(taille) {
        return false;
    }
    let Some(client) = la_notre(titre) else {
        return suivi.essais < ESSAIS;
    };
    let [x, y, l, h] = client.cadre;
    let pres = |a: f64, b: f64| (a - b).abs() <= 1.0;
    let prete = pres(l, taille[0]) && pres(h, taille[1]);
    let coin = suivi.tenir_le_coin([x, y], Instant::now());
    let place = a_l_interieur(coin, taille, &moniteurs().unwrap_or_default()).map(f64::round);
    // À l'ouverture, elle est où sa règle l'a mise, fût-ce en partie hors de l'écran.
    if prete && (suivi.taille.is_none() || place == [x, y]) {
        suivi.taille = Some(taille);
        suivi.essais = 0;
        return false;
    }
    let _ = faire(&gestes_pour_la_taille(&client, place, taille));
    // Sa place ne se repose pas : son coin n'a pas bougé, et elle a pu être déplacée à la main.
    suivi.essais += 1;
    suivi.essais < ESSAIS
}

/// La fenêtre titrée `titre` va changer de taille : retient son coin avant qu'egui ne le dise à
/// Hyprland, qui la recentre aussitôt.
pub fn retenir_le_coin(titre: &str, suivi: &mut Suivi) {
    if let Some(client) = la_notre(titre) {
        let ([x, y, ..], maintenant) = (client.cadre, Instant::now());
        let coin = suivi.tenir_le_coin([x, y], maintenant);
        suivi.coin = Some((coin, maintenant));
    }
}

/// Au bord de l'écran, une fenêtre grandit vers l'intérieur : ses commandes en sortiraient.
fn a_l_interieur(coin: [f64; 2], taille: [f64; 2], moniteurs: &[Moniteur]) -> [f64; 2] {
    le_plus_proche(coin, moniteurs).map_or(coin, |m| m.contenir(coin, taille))
}

/// Hyprland redimensionne autour du milieu : le bouton qui réduit une palette s'en irait de
/// dessous le pointeur.
fn gestes_pour_la_taille(client: &Client, place: [f64; 2], [l, h]: [f64; 2]) -> [String; 2] {
    let fenetre = fenetre_lua(client);
    [
        format!("window.resize({{x={l}, y={h}, window={fenetre}}})"),
        deplacement(&fenetre, place),
    ]
}

/// `move` compte depuis le coin de l'écran où la fenêtre s'ouvre, et les places de
/// l'application depuis celui du repère : la règle dit donc l'écran, et la place sur lui.
fn regle_de_place(
    nom: &str,
    titre: &str,
    [x, y]: [f64; 2],
    clavier: bool,
    moniteurs: &[Moniteur],
) -> Option<String> {
    let ecran = le_plus_proche([x, y], moniteurs)?;
    Some(regle(
        nom,
        titre,
        &format!(
            "monitor={}, move={{{}, {}}}, no_initial_focus={}",
            texte_lua(&ecran.nom),
            x - ecran.cadre[0],
            y - ecran.cadre[1],
            !clavier
        ),
    ))
}

/// L'écran où est ce point, ou le plus proche : une vignette entre du bord, et part du dehors.
pub fn le_plus_proche([x, y]: [f64; 2], moniteurs: &[Moniteur]) -> Option<&Moniteur> {
    let distance = |m: &Moniteur| {
        let [x0, y0, l, h] = m.cadre;
        // Le bord droit et le bord bas sont déjà l'écran d'à côté.
        let dehors = |v: f64, debut: f64, cote: f64| {
            if v < debut {
                debut - v
            } else if v >= debut + cote {
                v - (debut + cote) + 1.0
            } else {
                0.0
            }
        };
        dehors(x, x0, l).hypot(dehors(y, y0, h))
    };
    moniteurs
        .iter()
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
}

/// La règle du menu : sa fenêtre couvre la part utile de son écran, et rien ne s'en voit que
/// le menu.
fn regle_du_menu(ecran: &Moniteur) -> String {
    let [x, y, l, h] = ecran.zone_utile;
    regle(
        "menu",
        &Ephemere::Menu.titre(r"\d+"),
        &format!(
            "float=true, pin=true, rounding=0, no_shadow=true, monitor={}, move={{{}, {}}}, \
             size={{{l}, {h}}}, {NUE}",
            texte_lua(&ecran.nom),
            x - ecran.cadre[0],
            y - ecran.cadre[1],
        ),
    )
}

/// À appeler avant d'ouvrir la fenêtre du menu : l'écran où elle s'ouvre.
pub fn preparer_le_menu(ecran: &Moniteur) -> Result<(), String> {
    poser_la_regle("menu", regle_du_menu(ecran))
}

/// Déplace notre fenêtre titrée `titre` de `de` points.
pub fn decaler(titre: &str, de: [f64; 2]) -> bool {
    la_notre(titre).is_some_and(|c| {
        faire(&[format!(
            "window.move({{x={}, y={}, relative=true, window={}}})",
            de[0].round(),
            de[1].round(),
            fenetre_lua(&c)
        )])
        .is_ok()
    })
}

/// Le titre de notre fenêtre sous le pointeur, si c'est bien une des nôtres qui y est la plus
/// en avant.
pub fn la_notre_sous_le_pointeur() -> Option<String> {
    let [x, y] = pointeur().ok()?;
    let (clients, moniteurs) = (clients().ok()?, moniteurs().ok()?);
    let dessus = a_l_ecran(&clients, &moniteurs).into_iter().find(|c| {
        let [x0, y0, l, h] = c.cadre;
        x >= x0 && x < x0 + l && y >= y0 && y < y0 + h
    })?;
    (dessus.pid == i64::from(std::process::id())).then(|| dessus.titre.clone())
}

/// Où est notre fenêtre titrée `titre` sur l'écran.
pub fn cadre_de(titre: &str) -> Option<[f64; 4]> {
    la_notre(titre).map(|c| c.cadre)
}

/// Le rayon des coins que Hyprland donne aux fenêtres : nul sous Omarchy tant que l'utilisateur
/// n'en règle pas un.
pub fn rayon_des_fenetres() -> Option<f32> {
    #[derive(Deserialize)]
    struct Reglage {
        int: i64,
    }
    lire::<Reglage>("getoption decoration:rounding")
        .ok()
        .map(|o| o.int.max(0) as f32)
}

/// Déplace notre fenêtre titrée `titre`. Rend faux tant qu'elle n'existe pas.
pub fn deplacer(titre: &str, place: [f64; 2]) -> bool {
    la_notre(titre).is_some_and(|c| faire(&[deplacement(&fenetre_lua(&c), place)]).is_ok())
}

/// Amène notre fenêtre titrée `titre` là où l'on est, si aucun écran ne la montre, et lui donne
/// le clavier. egui ne peut que le demander, et Hyprland la laisse alors sur son espace.
pub fn amener(titre: &str) -> bool {
    let (Some(client), Ok(moniteurs)) = (la_notre(titre), moniteurs()) else {
        return false;
    };
    faire_sans_le_pointeur(&gestes_pour_amener(&client, &moniteurs));
    true
}

fn gestes_pour_amener(client: &Client, moniteurs: &[Moniteur]) -> Vec<String> {
    let fenetre = fenetre_lua(client);
    let montree = moniteurs
        .iter()
        .any(|m| m.espace == client.espace || m.special.as_ref() == Some(&client.espace));
    let actif = moniteurs.iter().find(|m| m.actif).or(moniteurs.first());
    let mut gestes = Vec::new();
    if let Some(actif) = actif
        && !montree
        && !client.epinglee
    {
        gestes.push(format!(
            "window.move({{workspace={}, follow=false, window={fenetre}}})",
            espace_lua(&actif.espace)
        ));
    }
    gestes.push(format!("focus({{window={fenetre}}})"));
    gestes
}

/// Donne le clavier à notre fenêtre titrée `titre`.
fn focaliser(titre: &str) -> bool {
    la_notre(titre)
        .is_some_and(|c| faire(&[format!("focus({{window={}}})", fenetre_lua(&c))]).is_ok())
}

/// L'accueil n'est pas encore ouvert : il s'ouvrira caché. Au lancement sur un fichier, on le
/// cache avant que sa fenêtre existe : sans cette règle, il s'ouvrirait vide par-dessus
/// l'éditeur, et prendrait ses clics.
pub fn ouvrir_l_accueil_cache() -> bool {
    present() && poser_la_regle("accueil-cache", regle_de_l_accueil_cache()).is_ok()
}

fn regle_de_l_accueil_cache() -> String {
    regle(
        "accueil-cache",
        ACCUEIL,
        &format!(
            "workspace={}, no_initial_focus=true",
            texte_lua(&format!("name:{COULISSES} silent"))
        ),
    )
}

/// L'accueil se montre : s'il n'est pas encore ouvert, il ne s'ouvrira plus caché.
pub fn ne_plus_ouvrir_l_accueil_cache() {
    retirer_la_regle("accueil-cache");
}

/// Cache notre fenêtre titrée `titre` : elle attend dans les [`COULISSES`].
pub fn cacher(titre: &str) -> bool {
    let Some(client) = la_notre(titre) else {
        return false;
    };
    if client.espace == COULISSES {
        return true;
    }
    faire(&gestes_pour_cacher(&client)).is_ok()
}

fn gestes_pour_cacher(client: &Client) -> Vec<String> {
    let fenetre = fenetre_lua(client);
    let mut gestes = Vec::new();
    // Une fenêtre épinglée est sur tous les espaces : elle ne quitte pas l'écran.
    if client.epinglee {
        gestes.push(format!("window.pin({{window={fenetre}}})"));
    }
    gestes.push(format!(
        "window.move({{workspace={}, follow=false, window={fenetre}}})",
        texte_lua(&format!("name:{COULISSES}"))
    ));
    gestes
}

/// Remontre notre fenêtre titrée `titre`, cachée par [`cacher`] : sur l'espace montré par son
/// écran, là où elle était, et `epinglee` si elle l'est d'ordinaire.
pub fn montrer(titre: &str, epinglee: bool) -> bool {
    let (Some(client), Ok(moniteurs)) = (la_notre(titre), moniteurs()) else {
        return false;
    };
    if client.espace != COULISSES {
        // Déjà quelque part, peut-être sur un autre espace : on y va.
        return epinglee || focaliser(titre);
    }
    gestes_pour_montrer(&client, &moniteurs, epinglee).is_some_and(|g| faire(&g).is_ok())
}

/// Une fenêtre épinglée revient sur l'écran où elle était ; l'accueil, sur celui où l'on est.
fn gestes_pour_montrer(
    client: &Client,
    moniteurs: &[Moniteur],
    epinglee: bool,
) -> Option<Vec<String>> {
    let actif = moniteurs.iter().find(|m| m.actif).or(moniteurs.first())?;
    let ecran = if epinglee {
        moniteurs
            .iter()
            .find(|m| m.id == client.moniteur)
            .unwrap_or(actif)
    } else {
        actif
    };
    let fenetre = fenetre_lua(client);
    let mut gestes = vec![format!(
        "window.move({{workspace={}, follow=false, window={fenetre}}})",
        espace_lua(&ecran.espace)
    )];
    if epinglee {
        gestes.push(deplacement(&fenetre, [client.cadre[0], client.cadre[1]]));
        gestes.push(format!("window.pin({{window={fenetre}}})"));
    } else {
        gestes.push(format!("window.center({{window={fenetre}}})"));
        gestes.push(format!("focus({{window={fenetre}}})"));
    }
    Some(gestes)
}

/// Montre notre fenêtre titrée `titre` devant toutes les autres, à côté de `zone`, et rend la
/// place où la tenir : Hyprland n'écoute pas une fenêtre qui demande à rester devant, et celle
/// qu'on vise la couvrirait au premier clic.
pub fn montrer_a_cote(titre: &str, zone: [f64; 4], taille: [f64; 2]) -> Option<[f64; 2]> {
    let place = place_a_cote(zone, taille, &moniteurs().ok()?)?;
    if !montrer(titre, false) {
        return None;
    }
    tenir_devant(titre, true);
    deplacer(titre, place);
    Some(place)
}

/// Tient devant notre fenêtre titrée `titre`, déjà ouverte, ou ne l'y tient plus.
pub fn tenir_devant(titre: &str, oui: bool) {
    if let Some(client) = la_notre(titre) {
        let gestes = geste_du_panneau(&client, oui);
        if !gestes.is_empty() {
            let _ = faire(&gestes);
        }
    }
}

/// Où ouvrir une fenêtre de cette `taille` à côté de `zone`.
pub fn a_cote(zone: [f64; 4], taille: [f64; 2]) -> Option<[f64; 2]> {
    place_a_cote(zone, taille, &moniteurs().ok()?)
}

/// Où poser une fenêtre de cette `taille` pour qu'elle laisse voir `zone` : à droite, à gauche,
/// dessous ou dessus, le premier côté où elle tient, sinon celui où elle en couvre le moins. Plus
/// large que haute, elle commence par dessous et dessus.
fn place_a_cote(zone: [f64; 4], [l, h]: [f64; 2], moniteurs: &[Moniteur]) -> Option<[f64; 2]> {
    let [x, y, zl, zh] = zone;
    let ecran = le_plus_proche([x + zl / 2., y + zh / 2.], moniteurs)?;
    const ECART: f64 = 12.;
    let commun = |v: f64, n: f64, w: f64, m: f64| ((v + n).min(w + m) - v.max(w)).max(0.);
    let couvert = |[p, q]: [f64; 2]| commun(p, l, x, zl) * commun(q, h, y, zh);
    let mut cotes = [
        [x + zl + ECART, y],
        [x - l - ECART, y],
        [x, y + zh + ECART],
        [x, y - h - ECART],
    ];
    if l > h {
        cotes.rotate_left(2);
    }
    cotes
        .map(|place| ecran.contenir(place, [l, h]))
        .into_iter()
        .min_by(|p, q| couvert(*p).total_cmp(&couvert(*q)))
}

// --- Écarter une fenêtre de travail ----------------------------------------------------------------

/// Le nom de la règle d'une fenêtre écartée, et la fin de l'étiquette qui l'y soumet.
const ECARTEE: &str = "ecartee";

/// Le temps que les fenêtres voisines prennent sa place : les animations de Hyprland durent
/// 0,8 seconde si rien ne les règle, et l'image les prendrait en chemin.
const LES_VOISINES_S_ETENDENT: Duration = Duration::from_millis(1000);

/// Les fenêtres écartées, telles qu'elles étaient.
static ECARTEES: Mutex<Vec<Client>> = Mutex::new(Vec::new());

/// Écarte notre fenêtre titrée `titre`, d'où l'on demande une nouvelle prise, et dit combien de
/// temps attendre avant de figer les écrans. Elle va dans les [`COULISSES`] : rangée, elle rend
/// leur place à celles qu'on veut reprendre, qui retrouvent la taille de la première prise.
pub fn ecarter(titre: &str) -> Option<Duration> {
    let client = la_notre(titre)?;
    faire(&gestes_pour_ecarter(&client)).ok()?;
    let rangee = !client.flottante;
    verrou(&ECARTEES).push(client);
    Some(if rangee {
        LES_VOISINES_S_ETENDENT
    } else {
        Duration::ZERO
    })
}

fn gestes_pour_ecarter(client: &Client) -> Vec<String> {
    // L'étiquette d'abord : cachée sans elle, la fenêtre ne se dessinerait plus.
    let mut gestes = vec![etiqueter(client, true)];
    gestes.extend(gestes_pour_cacher(client));
    gestes
}

fn etiqueter(client: &Client, oui: bool) -> String {
    let etiquette = format!("{}{APPLICATION}-{ECARTEE}", if oui { '+' } else { '-' });
    format!(
        "window.tag({{tag={}, window={}}})",
        texte_lua(&etiquette),
        fenetre_lua(client)
    )
}

/// Ramène les fenêtres écartées, chacune à sa place, et leur rend le clavier.
pub fn ramener() {
    for avant in std::mem::take(&mut *verrou(&ECARTEES)) {
        faire_sans_le_pointeur(&gestes_pour_ramener(&avant));
        // Hyprland la range là où il rangerait une nouvelle fenêtre : elle a pu changer de côté.
        if !avant.flottante
            && let Ok(clients) = clients()
            && let Some(geste) = echange(&avant, &clients)
        {
            faire_sans_le_pointeur(&[geste]);
        }
    }
}

fn gestes_pour_ramener(avant: &Client) -> Vec<String> {
    let fenetre = fenetre_lua(avant);
    let mut gestes = vec![format!(
        "window.move({{workspace={}, follow=false, window={fenetre}}})",
        espace_lua(&avant.espace)
    )];
    if avant.flottante && !avant.plein_ecran {
        gestes.push(deplacement(&fenetre, [avant.cadre[0], avant.cadre[1]]));
    }
    if avant.epinglee {
        gestes.push(format!("window.pin({{window={fenetre}}})"));
    }
    gestes.push(etiqueter(avant, false));
    gestes.push(format!("focus({{window={fenetre}}})"));
    gestes
}

/// Rend sa place à une fenêtre rangée : elle l'échange avec celle qui l'a prise.
fn echange(avant: &Client, clients: &[Client]) -> Option<String> {
    let place = |c: &&Client| c.cadre == avant.cadre && c.espace == avant.espace;
    let occupant = clients.iter().filter(|c| !c.flottante).find(place)?;
    (occupant.adresse != avant.adresse).then(|| {
        format!(
            "window.swap({{target={}, window={}}})",
            fenetre_lua(occupant),
            fenetre_lua(avant)
        )
    })
}

/// Un espace, tel que le désigne un geste : son numéro, ou son nom.
fn espace_lua(nom: &str) -> String {
    let designe = if nom.starts_with("special") || nom.parse::<i64>().is_ok() {
        nom.to_owned()
    } else {
        format!("name:{nom}")
    };
    texte_lua(&designe)
}

// --- Les panneaux flottants ------------------------------------------------------------------------

/// Annonce un panneau titré `titre`, à appeler à chaque passe avant de le montrer : il flotte,
/// et `devant`, il reste au-dessus des autres fenêtres, sur tous les espaces.
pub fn tenir_un_panneau(titre: &str, devant: bool) {
    let nom = format!("panneau-{titre}");
    let lua = regle_du_panneau(&nom, titre, devant);
    if verrou(&REGLES).get(&nom) == Some(&lua) || poser_la_regle(&nom, lua).is_err() {
        return;
    }
    // La règle ne vaut qu'à l'ouverture : celui qui est déjà là change par un geste.
    if let Some(client) = la_notre(titre) {
        let _ = faire(&geste_du_panneau(&client, devant));
    }
}

fn regle_du_panneau(nom: &str, titre: &str, devant: bool) -> String {
    let mut motif = String::new();
    for c in titre.chars() {
        if r".+*?()|[]{}^$\".contains(c) {
            motif.push('\\');
        }
        motif.push(c);
    }
    let effets = if devant {
        "float=true, pin=true"
    } else {
        "float=true"
    };
    regle(nom, &motif, effets)
}

fn geste_du_panneau(client: &Client, devant: bool) -> Vec<String> {
    // Le geste bascule.
    (client.epinglee != devant)
        .then(|| format!("window.pin({{window={}}})", fenetre_lua(client)))
        .into_iter()
        .collect()
}

/// Ce que Hyprland dessine d'une fenêtre, en plus de son contenu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parure {
    pub rayon: u32,
    pub ombre: bool,
    pub opacite: f32,
    /// Les clics vont à ce qui est dessous. Une zone d'entrée vide, que winit demande, n'y
    /// suffit pas : Hyprland rend alors la fenêtre elle-même.
    pub traversable: bool,
}

/// Pare notre fenêtre titrée `titre`.
pub fn parer(titre: &str, parure: &Parure) -> bool {
    la_notre(titre).is_some_and(|c| faire(&gestes_de_la_parure(&c, parure)).is_ok())
}

fn gestes_de_la_parure(client: &Client, parure: &Parure) -> Vec<String> {
    let fenetre = fenetre_lua(client);
    let opacite = format!("{:.2}", parure.opacite);
    [
        ("rounding", parure.rayon.to_string()),
        ("no_shadow", u8::from(!parure.ombre).to_string()),
        ("opacity", opacite.clone()),
        ("opacity_inactive", opacite),
        ("no_focus", u8::from(parure.traversable).to_string()),
    ]
    .into_iter()
    .map(|(propriete, valeur)| {
        format!(
            "window.set_prop({{prop={}, value={}, window={fenetre}}})",
            texte_lua(propriete),
            texte_lua(&valeur)
        )
    })
    .collect()
}

// --- Les événements ---------------------------------------------------------------------------------

/// Un événement de Hyprland qui nous concerne.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Evenement {
    /// Sa configuration vient d'être relue : ce qu'on lui avait ajouté n'y est plus.
    Rechargee,
    /// Un de nos raccourcis a été pressé : ce qui suit [`MARQUE`].
    Raccourci(String),
}

/// Le début de nos événements, que porte chaque raccourci qu'on pose.
pub const MARQUE: &str = "capture-craft:";

fn evenement(ligne: &str) -> Option<Evenement> {
    let (nom, donnee) = ligne.split_once(">>")?;
    match nom {
        "configreloaded" => Some(Evenement::Rechargee),
        "custom" => donnee
            .strip_prefix(MARQUE)
            .map(|reste| Evenement::Raccourci(reste.to_owned())),
        _ => None,
    }
}

/// Suit les événements dans un fil à part, et appelle `suite` pour chacun des nôtres. Le fil
/// finit avec Hyprland.
pub fn ecouter(suite: impl Fn(Evenement) + Send + 'static) -> Result<(), String> {
    let echec = |e: std::io::Error| (tr().systeme.hyprland_muet)(&e.to_string());
    let dossier = dossier().ok_or(tr().systeme.sans_hyprland)?;
    let prise = UnixStream::connect(dossier.join(".socket2.sock")).map_err(echec)?;
    std::thread::Builder::new()
        .name("hyprland".into())
        .spawn(move || {
            let mut prise = BufReader::new(prise);
            let mut ligne = Vec::new();
            // Par octets : le titre d'une fenêtre peut ne pas être de l'UTF-8, et une ligne
            // illisible n'arrête pas les suivantes.
            while matches!(prise.read_until(b'\n', &mut ligne), Ok(n) if n > 0) {
                if let Some(e) = evenement(String::from_utf8_lossy(&ligne).trim_end()) {
                    suite(e);
                }
                ligne.clear();
            }
        })
        .map(|_| ())
        .map_err(echec)
}

// --- Les raccourcis ----------------------------------------------------------------------------------

#[derive(Clone, Debug, Deserialize)]
struct LienDit {
    #[serde(default)]
    modmask: u32,
    #[serde(default)]
    key: String,
    #[serde(default)]
    keycode: u32,
    #[serde(default)]
    submap: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    mouse: bool,
}

/// Une touche, telle que Hyprland la désigne : son masque de modificateurs, son code, et les
/// noms qu'une configuration peut lui donner.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Touche {
    pub masque: u32,
    /// Le code xkb : celui d'evdev, plus huit. Il désigne la place de la touche, quelle que
    /// soit la disposition du clavier.
    pub code: u32,
    pub noms: Vec<String>,
}

pub const MAJ: u32 = 1;
pub const CTRL: u32 = 4;
pub const ALT: u32 = 8;

impl Touche {
    /// La touche comme l'écrit `hl.bind`.
    pub fn ecrite(&self) -> String {
        let mut mots = Vec::new();
        for (bit, nom) in [(CTRL, "CTRL"), (ALT, "ALT"), (MAJ, "SHIFT")] {
            if self.masque & bit != 0 {
                mots.push(nom.to_owned());
            }
        }
        mots.push(format!("code:{}", self.code));
        mots.join(" + ")
    }
}

/// Ce qui tient déjà `touche` dans la configuration de l'utilisateur : la description de son
/// raccourci, ou un texte vide s'il n'en a pas. Hyprland déclenche tous les raccourcis d'une
/// touche : poser le nôtre à côté lancerait les deux captures. Un des nôtres ne compte qu'à
/// défaut d'un autre.
fn tenue_par(touche: &Touche, liens: &[LienDit]) -> Option<String> {
    liens
        .iter()
        .filter(|l| {
            !l.mouse
                && l.submap.is_empty()
                && l.modmask == touche.masque
                && (l.keycode == touche.code
                    || touche.noms.iter().any(|n| n.eq_ignore_ascii_case(&l.key)))
        })
        .min_by_key(|l| l.description == DESCRIPTION)
        .map(|l| l.description.clone())
}

/// La description de nos raccourcis : ce qui les distingue de ceux de l'utilisateur.
const DESCRIPTION: &str = "Capture-Craft";

/// Qui pose nos raccourcis, quand l'application est ouverte deux fois.
#[derive(Debug)]
enum Tenant {
    /// Celle-ci, tant que ce fichier reste ouvert.
    Nous(#[allow(dead_code)] std::fs::File),
    /// Une autre, encore ouverte.
    Autre,
    /// Le dossier d'exécution ne prend pas de verrou : on fait comme si l'on était seul.
    Inconnu,
}

/// Le verrou de nos raccourcis. Le noyau le rend à la fin de l'application, même arrêtée net :
/// ce qu'elle a laissé à Hyprland est alors à reprendre.
static TENANT: Mutex<Option<Tenant>> = Mutex::new(None);

fn verrouiller(chemin: &std::path::Path) -> Tenant {
    let ouvrir = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(chemin);
    let Ok(fichier) = ouvrir else {
        return Tenant::Inconnu;
    };
    match fichier.try_lock() {
        Ok(()) => Tenant::Nous(fichier),
        Err(std::fs::TryLockError::WouldBlock) => Tenant::Autre,
        Err(std::fs::TryLockError::Error(_)) => Tenant::Inconnu,
    }
}

/// Vrai si nos raccourcis sont à cette instance. Deux qui posent la même touche se la prennent :
/// Hyprland la retire à toutes les deux quand l'une se ferme.
fn a_nous_les_raccourcis() -> bool {
    let mut tenant = verrou(&TENANT);
    if !matches!(*tenant, Some(Tenant::Nous(_)))
        && let Some(dossier) = dossier()
    {
        *tenant = Some(verrouiller(&dossier.join("capture-craft.verrou")));
    }
    !matches!(*tenant, Some(Tenant::Autre))
}

/// Pourquoi un raccourci ne s'est pas posé.
pub enum Refus {
    /// Une autre instance de l'application tient nos raccourcis.
    DejaOuverte,
    /// La touche sert déjà : la description de son raccourci.
    Tenue(String),
    Echec(String),
}

/// Pose un raccourci : `touche` pressée, l'événement `marque` arrive par [`ecouter`].
pub fn lier(touche: &Touche, marque: &str) -> Result<(), Refus> {
    if !a_nous_les_raccourcis() {
        return Err(Refus::DejaOuverte);
    }
    let liens: Vec<LienDit> = lire("binds").map_err(Refus::Echec)?;
    match tenue_par(touche, &liens) {
        // Le nôtre, laissé par une application arrêtée net : il ne sert plus à personne.
        Some(par) if par == DESCRIPTION => delier(touche),
        Some(par) => return Err(Refus::Tenue(par)),
        None => {}
    }
    evaluer(&format!(
        "hl.bind({}, hl.dsp.event({}), {{description={}}})",
        texte_lua(&touche.ecrite()),
        texte_lua(&format!("{MARQUE}{marque}")),
        texte_lua(DESCRIPTION)
    ))
    .map_err(Refus::Echec)
}

pub fn delier(touche: &Touche) {
    let _ = evaluer(&format!("hl.unbind({})", texte_lua(&touche.ecrite())));
}

#[cfg(test)]
pub use tests::ecrans as ecrans_d_essai;

#[cfg(test)]
mod tests {
    use super::*;

    /// Les réponses de Hyprland 0.57.2, relevées sur le banc, réduites aux champs lus.
    const MONITEURS: &str = r#"[{"id":0,"name":"eDP-1","width":1920,"height":1080,"x":0,"y":0,
        "activeWorkspace":{"id":1,"name":"1"},"specialWorkspace":{"address":"","type":"","name":""},
        "reserved":[0,40,0,0],"scale":1.3333334,"transform":0,"focused":true,"disabled":false},
        {"id":1,"name":"DP-2","width":1280,"height":1024,"x":1440,"y":0,
        "activeWorkspace":{"id":2,"name":"2"},"specialWorkspace":{"name":"special:notes"},
        "reserved":[0,0,0,0],"scale":1,"transform":1,"focused":false,"disabled":false}]"#;

    pub fn ecrans() -> Vec<Moniteur> {
        ranger_les_moniteurs(serde_json::from_str(MONITEURS).unwrap())
    }

    /// Hyprland 0.57 dit « matériel » le pointeur d'un écran sans carte graphique, et le dessine
    /// pourtant dans son image : la capture l'emportait.
    #[test]
    fn un_ecran_sans_carte_dessine_le_pointeur_dans_son_image() {
        let lire = |nom: &str, materiel: bool| {
            let dit: MoniteurDit = serde_json::from_value(serde_json::json!({
                "id": 0, "name": nom, "x": 0, "y": 0, "width": 1920, "height": 1080, "scale": 1.0,
                "transform": 0, "focused": true, "activeWorkspace": {"id": 1, "name": "1"},
                "hardwareCursorsInUse": materiel,
            }))
            .unwrap();
            Moniteur::from(dit).pointeur_dessine
        };
        assert!(!lire("eDP-1", true));
        assert!(lire("eDP-1", false));
        assert!(lire("HEADLESS-2", true));
    }

    #[test]
    fn un_ecran_se_compte_en_points() {
        let ecrans = ecrans();
        assert_eq!(ecrans[0].cadre, [0.0, 0.0, 1440.0, 810.0]);
        // La barre du haut ne reçoit pas les vignettes.
        assert_eq!(ecrans[0].zone_utile, [0.0, 40.0, 1440.0, 770.0]);
        assert_eq!(ecrans[0].special, None);
        assert!(ecrans[0].actif);
        // Tourné d'un quart : sa largeur est la hauteur de la dalle.
        assert_eq!(ecrans[1].cadre, [1440.0, 0.0, 1024.0, 1280.0]);
        assert_eq!(ecrans[1].special.as_deref(), Some("special:notes"));
    }

    fn client(titre: &str, espace: &str, moniteur: i64) -> Client {
        Client {
            adresse: format!("0x{titre}"),
            classe: "foot".into(),
            titre: titre.into(),
            cadre: [10.0, 20.0, 300.0, 200.0],
            espace: espace.into(),
            moniteur,
            pid: 1,
            flottante: false,
            epinglee: false,
            plein_ecran: false,
            par_dessus_le_plein_ecran: false,
            cachee: false,
        }
    }

    fn titres(clients: &[Client]) -> Vec<&str> {
        a_l_ecran(clients, &ecrans())
            .into_iter()
            .map(|c| c.titre.as_str())
            .collect()
    }

    #[test]
    fn une_reponse_de_hyprland_se_lit() {
        let dit = r#"{"address":"0x55","mapped":true,"hidden":false,"at":[420,211],
            "size":[600,388],"workspace":{"id":1,"name":"1"},"floating":true,"monitor":0,
            "class":"capture-craft","title":"Capture-Craft","pid":135722,"pinned":false,
            "fullscreen":0,"allowedOverFullscreen":true}"#;
        let client = Client::from(serde_json::from_str::<FenetreDite>(dit).unwrap());
        assert_eq!(client.cadre, [420.0, 211.0, 600.0, 388.0]);
        assert!(client.flottante && !client.plein_ecran && !client.cachee);
        assert_eq!((client.pid, client.espace.as_str()), (135722, "1"));
    }

    #[test]
    fn les_flottantes_sont_devant_la_derniere_d_abord() {
        let flottante = |titre| Client {
            flottante: true,
            ..client(titre, "1", 0)
        };
        let clients = [
            flottante("bas"),
            client("tuile", "1", 0),
            flottante("haut"),
            Client {
                epinglee: true,
                flottante: true,
                // Épinglée depuis un autre espace : elle paraît sur tous.
                ..client("epinglee", "7", 0)
            },
        ];
        assert_eq!(titres(&clients), ["epinglee", "haut", "bas", "tuile"]);
    }

    #[test]
    fn ce_qui_ne_parait_pas_ne_se_choisit_pas() {
        let clients = [
            client("autre espace", "3", 0),
            Client {
                cachee: true,
                ..client("onglet de derrière", "1", 0)
            },
            client("ici", "1", 0),
            client("dessous", "2", 1),
            client("notes", "special:notes", 1),
        ];
        // D'un écran à l'autre, l'ordre ne dit rien : deux fenêtres ne s'y recouvrent pas.
        let mut vues = titres(&clients);
        assert!(
            vues.iter().position(|t| *t == "notes") < vues.iter().position(|t| *t == "dessous")
        );
        vues.sort_unstable();
        assert_eq!(vues, ["dessous", "ici", "notes"]);
    }

    #[test]
    fn une_fenetre_en_plein_ecran_couvre_les_autres() {
        let clients = [
            client("couverte", "1", 0),
            Client {
                plein_ecran: true,
                ..client("film", "1", 0)
            },
            Client {
                flottante: true,
                ..client("flottante couverte", "1", 0)
            },
            Client {
                flottante: true,
                par_dessus_le_plein_ecran: true,
                ..client("par-dessus", "1", 0)
            },
        ];
        assert_eq!(titres(&clients), ["par-dessus", "film"]);
    }

    #[test]
    fn un_texte_lua_ne_sort_pas_de_ses_guillemets() {
        assert_eq!(texte_lua(r#"a"b\c"#), r#""a\"b\\c""#);
        assert_eq!(texte_lua("a\nb"), r#""a\nb""#);
    }

    /// Les règles visent les titres que composent les fenêtres elles-mêmes, et rien d'autre :
    /// une règle qui ne prend plus laisse l'accueil se ranger en tuile, sans un mot.
    #[test]
    fn les_regles_visent_nos_titres() {
        let regles = regles_permanentes();
        let de = |nom: &str| &regles.iter().find(|(n, _)| *n == nom).unwrap().1;
        assert!(de("accueil").contains(r#"title="^Capture-Craft$""#));
        assert!(de("accueil").contains("render_unfocused=true"));
        assert!(de("vignettes").contains(r#"title="^capture-craft-vignette-\\d+$""#));
        assert!(de("epingles").contains(r#"title="^capture-craft-epingle-\\d+$""#));
        for (_, regle) in &regles {
            assert!(regle.contains(r#"class="^capture-craft$""#), "{regle}");
        }
        let selection = regle_de_selection(1, "DP-2", true);
        assert!(selection.contains(r#"title="^capture-craft-selection-1$""#));
        assert!(selection.contains(r#"monitor="DP-2", fullscreen=true"#));
        assert!(selection.contains("no_initial_focus=false"), "{selection}");
    }

    /// Caché avant d'être ouvert, l'accueil s'ouvre là où [`cacher`] l'aurait mis : c'est là que
    /// [`montrer`] le retrouve.
    #[test]
    fn l_accueil_s_ouvre_cache_dans_les_coulisses() {
        let regle = regle_de_l_accueil_cache();
        assert!(regle.contains(r#"title="^Capture-Craft$""#), "{regle}");
        assert!(
            regle.contains(&format!(r#"workspace="name:{COULISSES} silent""#)),
            "{regle}"
        );
    }

    /// La sélection d'un autre écran que celui du pointeur s'ouvre sans l'activer : il
    /// emmènerait le pointeur, et le clavier avec lui.
    #[test]
    fn seule_la_selection_du_pointeur_prend_le_clavier() {
        let autre = regle_de_selection(1, "DP-2", false);
        assert!(autre.contains(r#"monitor="DP-2 silent""#), "{autre}");
        assert!(autre.contains("no_initial_focus=true"), "{autre}");
    }

    /// 97.2, 100.2 : la fenêtre d'où l'on demande une prise sort de l'écran, puis revient telle
    /// qu'elle était.
    #[test]
    fn une_fenetre_ecartee_revient_a_sa_place() {
        let coulisses = r#"window.move({workspace="name:capture-craft-coulisses", follow=false, window="address:0xa"})"#;
        let rangee = Client {
            adresse: "0xa".into(),
            ..client("a.png — Capture-Craft", "1", 0)
        };
        assert_eq!(
            gestes_pour_ecarter(&rangee),
            [
                r#"window.tag({tag="+capture-craft-ecartee", window="address:0xa"})"#,
                coulisses
            ]
        );
        assert_eq!(
            gestes_pour_ramener(&rangee),
            [
                r#"window.move({workspace="1", follow=false, window="address:0xa"})"#,
                r#"window.tag({tag="-capture-craft-ecartee", window="address:0xa"})"#,
                r#"focus({window="address:0xa"})"#,
            ]
        );
        // Flottante et épinglée, sur un espace nommé.
        let flottante = Client {
            espace: "travail".into(),
            flottante: true,
            epinglee: true,
            ..rangee
        };
        // Une fenêtre épinglée ne quitte pas l'écran.
        let gestes = gestes_pour_ecarter(&flottante);
        assert_eq!(gestes[1], r#"window.pin({window="address:0xa"})"#);
        assert_eq!(gestes[2], coulisses);
        assert_eq!(
            gestes_pour_ramener(&flottante),
            [
                r#"window.move({workspace="name:travail", follow=false, window="address:0xa"})"#,
                r#"window.move({x=10, y=20, window="address:0xa"})"#,
                r#"window.pin({window="address:0xa"})"#,
                r#"window.tag({tag="-capture-craft-ecartee", window="address:0xa"})"#,
                r#"focus({window="address:0xa"})"#,
            ]
        );
    }

    /// Hyprland range une fenêtre qui revient du côté du pointeur : elle a changé de côté.
    #[test]
    fn une_fenetre_rangee_reprend_sa_place_a_celle_qui_l_a_prise() {
        let place = |titre: &str, x: f64| Client {
            cadre: [x, 20.0, 300.0, 200.0],
            ..client(titre, "1", 0)
        };
        let avant = place("a", 10.0);
        assert_eq!(
            echange(&avant, &[place("b", 10.0), place("a", 320.0)]).as_deref(),
            Some(r#"window.swap({target="address:0xb", window="address:0xa"})"#)
        );
        assert_eq!(
            echange(&avant, &[place("a", 10.0), place("b", 320.0)]),
            None
        );
        // Celle d'un autre espace n'a rien pris, et sans personne à sa place, rien à échanger.
        let ailleurs = Client {
            espace: "2".into(),
            ..place("b", 10.0)
        };
        assert_eq!(echange(&avant, &[ailleurs, place("a", 320.0)]), None);
    }

    /// 113.6 : « Suivre le guide » s'ouvrait en grand, rangé, et « Toujours devant » n'y
    /// faisait rien.
    #[test]
    fn un_panneau_flotte_et_reste_devant_si_on_le_demande() {
        let regle = |devant| regle_du_panneau("p", "Suivre (le) guide", devant);
        assert_eq!(
            regle(true),
            r#"hl.window_rule({name="capture-craft-p", match={class="^capture-craft$", title="^Suivre \\(le\\) guide$"}, float=true, pin=true})"#
        );
        assert!(regle(false).ends_with("float=true})"), "{}", regle(false));
        let libre = client("p", "1", 0);
        let bascule = [r#"window.pin({window="address:0xp"})"#];
        assert_eq!(geste_du_panneau(&libre, true), bascule);
        assert!(geste_du_panneau(&libre, false).is_empty());
        let epingle = Client {
            epinglee: true,
            ..libre
        };
        assert_eq!(geste_du_panneau(&epingle, false), bascule);
        assert!(geste_du_panneau(&epingle, true).is_empty());
    }

    /// Une vignette ferme avec le clavier, Hyprland le rend à une fenêtre de l'autre écran, et la
    /// sélection s'ouvre sans lui : `Échap` ne la ferme plus (suivi #303).
    #[test]
    fn la_selection_ouverte_sans_le_clavier_le_reprend() {
        let moniteurs = ecrans();
        let espace = espace_de_selection(1);
        let selection = Client {
            adresse: "0xa".into(),
            ..client(&Ephemere::Selection.titre(1), &espace, moniteurs[1].id)
        };
        let gestes = |active| gestes_pour_le_clavier(active, &selection, &moniteurs);
        let repris = [
            format!(r#"focus({{monitor="{}"}})"#, moniteurs[1].nom),
            r#"focus({window="address:0xa"})"#.to_owned(),
        ];
        assert_eq!(gestes(None), repris);
        assert_eq!(gestes(Some("capture.png — Capture-Craft")), repris);
        // Le pointeur a pu passer sur un autre écran : sa sélection a le clavier, et le garde.
        for rang in 0..2 {
            let titre = Ephemere::Selection.titre(rang);
            assert!(gestes_pour_le_clavier(Some(&titre), &selection, &moniteurs).is_empty());
        }
    }

    /// Hyprland referme l'espace de la sélection en l'ouvrant : elle restait invisible, le
    /// raccourci sans effet (suivi #303).
    #[test]
    fn une_selection_que_son_ecran_ne_montre_pas_se_remontre() {
        let mut moniteurs = ecrans();
        let ouverts: Vec<_> = (moniteurs.iter().enumerate())
            .map(|(rang, m)| (m.nom.clone(), None, espace_de_selection(rang)))
            .collect();
        let nos: Vec<_> = (moniteurs.iter().enumerate())
            .map(|(rang, m)| {
                let titre = Ephemere::Selection.titre(rang);
                client(&titre, &espace_de_selection(rang), m.id)
            })
            .collect();
        for (rang, m) in moniteurs.iter_mut().enumerate() {
            m.special = Some(espace_de_selection(rang));
        }
        assert!(gestes_pour_remontrer(&ouverts, &nos, &moniteurs).is_empty());
        moniteurs[0].special = None;
        assert_eq!(
            gestes_pour_remontrer(&ouverts, &nos, &moniteurs),
            [
                format!(r#"focus({{monitor="{}"}})"#, moniteurs[0].nom),
                r#"workspace.toggle_special("capture-craft-selection-0")"#.to_owned(),
                r#"window.fullscreen({mode="fullscreen", action="set", window="address:0xcapture-craft-selection-0"})"#.to_owned(),
            ]
        );
        // Pas encore ouverte : son espace n'a rien à montrer.
        assert!(gestes_pour_remontrer(&ouverts, &nos[1..], &moniteurs).is_empty());
    }

    /// Rouvrir la capture dès `Échap` arrêtait l'application : la veille remontrait les fenêtres de
    /// la sélection d'avant, encore listées sous les mêmes titres, et leur donnait le plein écran.
    #[test]
    fn une_selection_fermee_ne_passe_pas_pour_la_suivante() {
        let moniteurs = ecrans();
        let espace = espace_de_selection(0);
        let ouverts = [(moniteurs[0].nom.clone(), None, espace.clone())];
        let de_la_selection = |adresse: &str| Client {
            adresse: adresse.into(),
            ..client(&Ephemere::Selection.titre(0), &espace, moniteurs[0].id)
        };
        let accueil = client("Capture-Craft", COULISSES, 0);
        let etrangere = Client {
            pid: 2,
            ..de_la_selection("0xe")
        };
        let listees = [accueil.clone(), etrangere, de_la_selection("0xa")];
        let mut parties = partantes(&listees, 1);
        assert_eq!(parties, ["0xa"]);
        let mut nos = |listees: &[Client]| sans_les_partantes(listees.to_vec(), 1, &mut parties);

        let restent = nos(&listees);
        assert_eq!(restent, [accueil]);
        assert!(gestes_pour_remontrer(&ouverts, &restent, &moniteurs).is_empty());
        // La nouvelle, à côté de l'ancienne, puis seule.
        let nouvelle = [de_la_selection("0xb")];
        assert_eq!(
            nos(&[de_la_selection("0xa"), nouvelle[0].clone()]),
            nouvelle
        );
        assert_eq!(nos(&nouvelle), nouvelle);
        // L'adresse de l'ancienne resservie est celle d'une fenêtre vivante.
        assert_eq!(nos(&[de_la_selection("0xa")]), [de_la_selection("0xa")]);
    }

    /// Une vignette qui s'ouvrirait dans l'espace de la sélection le garderait ouvert : le
    /// bureau resterait assombri, et sans clavier.
    #[test]
    fn la_selection_rend_les_espaces_qu_elle_a_remplaces() {
        let mut moniteurs = ecrans();
        let noms: Vec<_> = moniteurs.iter().map(|m| m.nom.clone()).collect();
        let nos = |rang: usize| format!("special:capture-craft-selection-{rang}");
        for (rang, m) in moniteurs.iter_mut().enumerate() {
            m.special = Some(nos(rang));
            m.actif = rang == 0;
        }
        let remplaces = [
            (noms[0].clone(), Some("special:scratchpad".into()), nos(0)),
            (noms[1].clone(), None, nos(1)),
        ];
        let gestes = gestes_pour_fermer(&remplaces, &moniteurs);
        // L'écran actif en dernier : il le reste.
        assert_eq!(
            gestes,
            [
                format!(r#"focus({{monitor="{}"}})"#, noms[1]),
                r#"workspace.toggle_special("capture-craft-selection-1")"#.to_owned(),
                format!(r#"focus({{monitor="{}"}})"#, noms[0]),
                r#"workspace.toggle_special("scratchpad")"#.to_owned(),
            ]
        );
        // Fermé entre-temps, ou l'écran débranché : il n'y a rien à y faire, et basculer
        // l'espace le rouvrirait.
        moniteurs[1].special = None;
        moniteurs.remove(0);
        assert!(gestes_pour_fermer(&remplaces, &moniteurs).is_empty());
    }

    /// On annote sur un écran : les autres rendent leur bureau, et le sien garde la session.
    #[test]
    fn l_ecran_qu_on_annote_garde_seul_son_espace() {
        let mut moniteurs = ecrans();
        let noms: Vec<_> = moniteurs.iter().map(|m| m.nom.clone()).collect();
        for (rang, m) in moniteurs.iter_mut().enumerate() {
            m.special = Some(espace_de_selection(rang));
            m.actif = rang == 0;
        }
        let remplaces: Vec<_> = noms
            .iter()
            .enumerate()
            .map(|(rang, nom)| (nom.clone(), None, espace_de_selection(rang)))
            .collect();
        let (garde, autres) = autres_que(remplaces, 1);
        assert_eq!(garde, [(noms[1].clone(), None, espace_de_selection(1))]);
        let gestes = gestes_pour_fermer(&autres, &moniteurs);
        assert_eq!(
            gestes,
            [
                format!(r#"focus({{monitor="{}"}})"#, noms[0]),
                r#"workspace.toggle_special("capture-craft-selection-0")"#.to_owned(),
            ]
        );
    }

    #[test]
    fn les_reglages_suspendus_se_rendent() {
        let dite = |name: &str, overridden, speed, style: &str| AnimationDite {
            name: name.into(),
            overridden,
            enabled: true,
            speed,
            bezier: "easeOutQuint".into(),
            style: style.into(),
        };
        let lua = rendre_les_reglages(
            &[
                dite("global", true, 8.0, ""),
                dite("specialWorkspaceIn", true, 3.0, "slide top"),
                dite("specialWorkspaceOut", false, 0.0, ""),
            ],
            0.6,
            false,
        );
        assert!(lua.contains("dim_special=0.6"), "{lua}");
        assert!(
            lua.contains(
                r#"leaf="specialWorkspaceIn", enabled=true, speed=3, bezier="easeOutQuint", style="slide top""#
            ),
            "{lua}"
        );
        // Non réglée, elle suit la plus proche de ses parentes qui l'est.
        assert!(
            lua.contains(
                r#"leaf="specialWorkspaceOut", enabled=true, speed=8, bezier="easeOutQuint"}"#
            ),
            "{lua}"
        );
        assert!(!lua.contains(r#"leaf="global""#), "{lua}");
        // Que la personne l'ait coupé ou non, son pavé tactile ne change pas.
        assert!(!lua.contains("touchpad"), "{lua}");
        assert!(!suspendre_les_reglages(false).contains("touchpad"));
    }

    /// Issue #241 : un pavé tactile qui se coupe pendant la frappe ne bouge plus rien tant
    /// qu'Espace est tenue, et la zone ne se déplace pas.
    #[test]
    fn le_pave_tactile_suit_pendant_qu_espace_est_tenue() {
        let coupure = |oui: bool| format!("input={{touchpad={{disable_while_typing={oui}}}}}");
        let lua = suspendre_les_reglages(true);
        assert!(lua.contains(&coupure(false)), "{lua}");
        let lua = rendre_les_reglages(&[], 0.6, true);
        assert!(lua.contains(&coupure(true)), "{lua}");
    }

    /// Une épingle doit être détachée avant de partir, et rattachée à son retour, à la même
    /// place : épinglée, elle resterait à l'écran, donc dans la capture.
    #[test]
    fn une_epingle_se_cache_et_revient_a_sa_place() {
        let epingle = Client {
            epinglee: true,
            flottante: true,
            ..client("e", "1", 1)
        };
        let cacher = gestes_pour_cacher(&epingle);
        assert!(cacher[0].starts_with("window.pin("), "{cacher:?}");
        assert!(cacher[1].contains(COULISSES));
        // Dans un espace spécial, la fenêtre cachée s'arrêterait dès la sélection ouverte.
        assert!(!cacher[1].contains("special:"), "{}", cacher[1]);
        let partie = Client {
            epinglee: false,
            espace: COULISSES.into(),
            ..epingle
        };
        let montrer = gestes_pour_montrer(&partie, &ecrans(), true).unwrap();
        assert!(montrer[0].contains(r#"workspace="2""#), "{montrer:?}");
        assert!(montrer[1].contains("x=10, y=20"));
        assert!(montrer[2].starts_with("window.pin("));
        // L'accueil, lui, revient où l'on est.
        let accueil = gestes_pour_montrer(&partie, &ecrans(), false).unwrap();
        assert!(accueil[0].contains(r#"workspace="1""#), "{accueil:?}");
        assert!(accueil.iter().any(|g| g.starts_with("focus(")));
    }

    /// Un espace nommé se dit `name:web` : sous son seul nom, le geste échoue, et la fenêtre
    /// reste cachée.
    #[test]
    fn une_fenetre_revient_aussi_sur_un_espace_nomme() {
        let mut ecrans = ecrans();
        ecrans[0].espace = "web".into();
        let cachee = client("a", COULISSES, 0);
        for epinglee in [true, false] {
            let gestes = gestes_pour_montrer(&cachee, &ecrans, epinglee).unwrap();
            assert!(gestes[0].contains(r#"workspace="name:web""#), "{gestes:?}");
        }
    }

    /// Vu sous Hyprland : « Réduire » rétrécissait la palette autour de son milieu, et le bouton
    /// pour la déployer n'était plus sous le pointeur.
    #[test]
    fn une_fenetre_redimensionnee_garde_son_coin() {
        let palette = client("palette", "1", 0);
        let ecrans = ecrans();
        let gestes = |coin, taille| {
            gestes_pour_la_taille(&palette, a_l_interieur(coin, taille, &ecrans), taille)
        };
        let vers = |place| deplacement(&fenetre_lua(&palette), place);
        let reduite = gestes([644., 618.], [400., 54.]);
        assert!(reduite[0].starts_with("window.resize({x=400, y=54, "));
        assert_eq!(reduite[1], vers([644., 618.]));
        // Au bord, elle grandit vers l'intérieur : ses commandes sortiraient de l'écran.
        assert_eq!(gestes([1000., 750.], [635., 145.])[1], vers([805., 665.]));
    }

    /// Vu sous Hyprland : une épingle glissée puis réduite dérivait de quelques points à chaque
    /// cran, et revenait avant cela à l'endroit de son ouverture.
    #[test]
    fn le_coin_tenu_est_celui_d_avant_le_changement_de_taille() {
        let (mut suivi, debut) = (Suivi::default(), Instant::now());
        assert_eq!(suivi.tenir_le_coin([629., 334.], debut), [629., 334.]);
        // Hyprland l'a recentrée entre deux passes.
        let ensuite = debut + CALME / 2;
        assert_eq!(suivi.tenir_le_coin([635., 338.], ensuite), [629., 334.]);
        // Plus tard, elle a été glissée ailleurs : c'est là qu'elle reste.
        let apres = debut + CALME;
        assert_eq!(suivi.tenir_le_coin([700., 400.], apres), [700., 400.]);
    }

    /// 129.1 : au milieu de l'écran, le panneau couvrait la zone, et la prise s'arrêtait.
    #[test]
    fn le_panneau_du_defilement_s_ouvre_a_cote_de_la_zone() {
        const PANNEAU: [f64; 2] = [475., 560.];
        let place = |zone| place_a_cote(zone, PANNEAU, &ecrans()).unwrap();
        // À droite, à gauche, puis où il reste de la place.
        assert_eq!(place([100., 100., 600., 500.]), [712., 100.]);
        assert_eq!(place([700., 300., 600., 400.]), [213., 250.]);
        assert_eq!(place([1500., 40., 900., 500.]), [1500., 552.]);
        assert_eq!(place([1500., 700., 900., 500.]), [1500., 128.]);
        // Nulle part : il reste sur l'écran, et couvre le moins possible de la zone.
        assert_eq!(place([300., 60., 900., 740.]), [0., 60.]);
    }

    /// 237.2 : la palette du direct revenait au milieu, sur la source qu'on venait de choisir.
    /// Plus large que haute, elle va d'abord dessous ou dessus, loin des commandes.
    #[test]
    fn la_palette_du_direct_s_ouvre_sous_la_source() {
        let place = |zone| place_a_cote(zone, [635., 145.], &ecrans()).unwrap();
        assert_eq!(place([700., 200., 600., 300.]), [700., 512.]);
        assert_eq!(place([700., 400., 600., 400.]), [700., 243.]);
    }

    #[test]
    fn seuls_nos_evenements_comptent() {
        assert_eq!(evenement("configreloaded>>"), Some(Evenement::Rechargee));
        assert_eq!(
            evenement("custom>>capture-craft:principal"),
            Some(Evenement::Raccourci("principal".into()))
        );
        assert_eq!(evenement("custom>>autre:principal"), None);
        assert_eq!(evenement("activewindow>>foot,custom>>x"), None);
        assert_eq!(evenement(""), None);
    }

    fn impr() -> Touche {
        Touche {
            masque: 0,
            code: 107,
            noms: vec!["PRINT".into()],
        }
    }

    fn lien(masque: u32, key: &str, keycode: u32) -> LienDit {
        LienDit {
            modmask: masque,
            key: key.into(),
            keycode,
            submap: String::new(),
            description: "Screenshot".into(),
            mouse: false,
        }
    }

    /// Critère 228.1 : le raccourci du direct ouvrait l'atelier sur l'espace où était restée la
    /// bibliothèque, hors de vue.
    #[test]
    fn une_fenetre_restee_ailleurs_vient_ou_l_on_est() {
        let gestes = |espace: &str| gestes_pour_amener(&client("b", espace, 0), &ecrans());
        assert_eq!(
            gestes("4"),
            [
                r#"window.move({workspace="1", follow=false, window="address:0xb"})"#,
                r#"focus({window="address:0xb"})"#
            ]
        );
        // Un écran la montre déjà : elle y reste.
        for montree in ["1", "2", "special:notes"] {
            assert_eq!(
                gestes(montree),
                [r#"focus({window="address:0xb"})"#],
                "{montree}"
            );
        }
        // Un espace nommé se désigne par son nom.
        let mut nomme = ecrans();
        nomme[0].espace = "travail".into();
        assert!(gestes_pour_amener(&client("b", "4", 0), &nomme)[0].contains(r#""name:travail""#));
    }

    /// Critère 228.1 : la seconde instance, en se fermant, retirait les raccourcis de la
    /// première, qui se disait encore prête.
    #[test]
    fn une_seule_instance_tient_les_raccourcis() {
        let chemin = std::env::temp_dir().join(format!("cc-verrou-{}", std::process::id()));
        let premiere = verrouiller(&chemin);
        assert!(matches!(premiere, Tenant::Nous(_)), "{premiere:?}");
        assert!(matches!(verrouiller(&chemin), Tenant::Autre));
        // Finie, même arrêtée net : la suivante les prend.
        drop(premiere);
        assert!(matches!(verrouiller(&chemin), Tenant::Nous(_)));
        // Un dossier qui ne s'écrit pas ne prive personne de ses raccourcis.
        let nulle_part = chemin.join("verrou");
        assert!(matches!(verrouiller(&nulle_part), Tenant::Inconnu));
        std::fs::remove_file(chemin).unwrap();
    }

    /// Omarchy lie Impr. écran à sa propre capture : deux raccourcis sur la même touche
    /// partent tous les deux.
    #[test]
    fn une_touche_deja_tenue_se_voit() {
        let tenue = Some("Screenshot".to_owned());
        assert_eq!(tenue_par(&impr(), &[lien(0, "PRINT", 0)]), tenue);
        assert_eq!(tenue_par(&impr(), &[lien(0, "Print", 0)]), tenue);
        assert_eq!(tenue_par(&impr(), &[lien(0, "", 107)]), tenue);
        // Avec un autre modificateur, ou dans un autre mode, c'est une autre touche.
        assert_eq!(tenue_par(&impr(), &[lien(64, "PRINT", 0)]), None);
        let ailleurs = LienDit {
            submap: "redimensionner".into(),
            ..lien(0, "PRINT", 0)
        };
        assert_eq!(tenue_par(&impr(), &[ailleurs]), None);
    }

    /// Le nôtre, resté d'une application arrêtée net, ne cache pas celui de l'utilisateur.
    #[test]
    fn un_raccourci_de_l_utilisateur_passe_avant_le_notre() {
        let notre = LienDit {
            description: DESCRIPTION.into(),
            ..lien(0, "", 107)
        };
        assert_eq!(
            tenue_par(&impr(), &[notre.clone()]).as_deref(),
            Some(DESCRIPTION)
        );
        assert_eq!(
            tenue_par(&impr(), &[notre, lien(0, "PRINT", 0)]).as_deref(),
            Some("Screenshot")
        );
    }

    /// La place d'une règle se compte depuis le coin de son écran : comptée depuis le premier,
    /// une vignette du deuxième écran s'ouvrirait hors de tout.
    #[test]
    fn une_place_se_dit_sur_son_ecran() {
        let regle = |place| regle_de_place("place", "t", place, true, &ecrans()).unwrap();
        assert!(regle([1500.0, 30.0]).contains(r#"monitor="DP-2", move={60, 30}"#));
        assert!(regle([-280.0, 600.0]).contains(r#"monitor="eDP-1", move={-280, 600}"#));
    }

    #[test]
    fn une_touche_s_ecrit_par_sa_place() {
        let touche = Touche {
            masque: CTRL | MAJ,
            code: 54,
            noms: vec!["C".into()],
        };
        assert_eq!(touche.ecrite(), "CTRL + SHIFT + code:54");
        assert_eq!(impr().ecrite(), "code:107");
    }
}

/// Les couches supérieures, par exemple une notification. Si le format
/// change, la vérification ciblée doit échouer sans prendre d'image.
pub fn superpositions() -> Option<Vec<[f64; 4]>> {
    let etat: serde_json::Value = lire("layers").ok()?;
    let mut cadres = Vec::new();
    for m in etat.as_object()?.values() {
        let niveaux = m.get("levels")?.as_object()?;
        for niveau in ["2", "3"] {
            for f in niveaux.get(niveau)?.as_array()? {
                cadres.push([
                    f.get("x")?.as_f64()?,
                    f.get("y")?.as_f64()?,
                    f.get("w")?.as_f64()?,
                    f.get("h")?.as_f64()?,
                ]);
            }
        }
    }
    Some(cadres)
}

/// Un écran, tel que le reconnaît la disposition de l'éditeur.
#[derive(Clone, Debug, PartialEq)]
pub struct Reperes {
    pub nom: String,
    /// En points, avant toute rotation : comme winit la donne.
    pub taille: [f64; 2],
    pub echelle: f64,
}

/// L'écran où est notre fenêtre titrée `titre`, d'une seule réponse : winit garde la taille d'un
/// écran débranché.
pub fn ecran_de(titre: &str) -> Option<Reperes> {
    let moniteur = la_notre(titre)?.moniteur;
    let dits: Vec<MoniteurDit> = lire("monitors").ok()?;
    let m = dits
        .into_iter()
        .find(|m| m.id == moniteur && !m.disabled && m.scale > 0.0)?;
    Some(Reperes {
        taille: [m.width / m.scale, m.height / m.scale],
        echelle: m.scale,
        nom: m.name,
    })
}

pub fn echelle_de_la_fenetre([x, y, w, h]: [f64; 4]) -> Option<f64> {
    let moniteurs: Vec<MoniteurDit> = lire("monitors").ok()?;
    let mut echelles = moniteurs
        .into_iter()
        .filter(|m| !m.disabled)
        .filter_map(|m| {
            let k = m.scale;
            let [a, b, l, u] = Moniteur::from(m).cadre;
            (x >= a && y >= b && x + w <= a + l && y + h <= b + u).then_some(k)
        });
    let k = echelles.next()?;
    echelles.next().is_none().then_some(k)
}
