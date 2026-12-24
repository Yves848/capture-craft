//! `ccraft` — la ligne de commande de Capture-Craft.
//!
//! Elle rend ce que promet la spécification (§ 4.1, « Piloter ») : le chemin du fichier
//! produit, une description en JSON sur la sortie standard, et un code de retour. Elle ne
//! capture pas : la capture appartient à l'application (ADR 0010).
//!
//! Un agent la pilote comme un script, par le skill de `skills/capture-craft` (ADR 0027) :
//! elle lui dit elle-même le format qu'elle lit (`aide document`), et lui montre où tombent
//! les coordonnées (`reperer`). Il y trouve aussi les tampons (`tampons`, `tamponner`), et
//! de quoi en faire un d'une capture (`detourer`).
//!
//! Codes de retour : 0 réussi ; 1 refusé — document, image ou fichier ; 2 mal appelée.

mod bibliotheque;
// Les opérations d’archivage et de gestion du cache sont réservées à l’éditeur.
#[allow(dead_code)]
#[path = "../../commun/catalogue.rs"]
mod catalogue;
mod comparer;
mod diffusion;
#[path = "../../commun/disque.rs"]
mod disque;
mod extraire;
mod guide;
mod illustrer;
mod inspecter;
mod maquette;
mod raccourcir;
mod relecture;
mod studio;

use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

use ccraft_coeur::{
    Annotation, Configuration, Cote, Dessin, Detourage, Document, FiligranePret, ImageDeTampon,
    ImageRvba, OPACITE_PLEINE, OrigineChargee, Piece, Rect, RectPx, TEXTE_DU_MODE_OPERATOIRE,
    TOLERANCE_PAR_DEFAUT, aplatir, aplatir_avec, decoder_png, detourer, empreinte_sha256,
    encoder_png, mode_operatoire as texte_du_mode_operatoire, standards,
};
use serde_json::{Value, json};

const AIDE: &str = "\
ccraft — Capture-Craft en ligne de commande

USAGE
    ccraft nouveau IMAGE.png [--sortie DOCUMENT.json] [--ecraser]
        Écrit un document sans annotation pour cette image. Par défaut, le document
        est rangé à côté d'elle, sous le même nom, en .json.

    ccraft rendre DOCUMENT.json --sortie IMAGE.png [--filigrane CONFIGURATION.json]
                  [--ecraser]
        Aplatit le document sur son image d'origine et écrit l'image obtenue. Refuse
        si l'image d'origine n'est plus celle que le document a annotée.
        --filigrane pose sur l'image le filigrane d'un fichier de configuration de
        Capture-Craft, qu'il y soit demandé à l'enregistrement ou non : le demander
        ici suffit.

    ccraft reperer IMAGE.png|DOCUMENT.json --sortie REPERES.png
                   [--zone X,Y,LARGEUR,HAUTEUR] [--ecraser]
        Écrit une image de travail quadrillée : chaque ligne porte sa coordonnée, en
        pixels de l'image. De quoi placer une annotation sans deviner où elle tombe.
        Un document s'y voit rendu — annotations et masques, sans son cadre. Recadré,
        il montre ce qui en reste, gradué en pixels de son image d'origine.
        --zone n'en garde que ce rectangle, agrandi s'il est petit : de quoi vérifier
        de près qu'un masque couvre ce qu'il doit couvrir.
        Ce n'est pas une image à partager : celle d'un IMAGE.png montre tout ce
        qu'elle contient.

    ccraft accoler CAPTURE.json|CAPTURE.png --piece PIECE.json|PIECE.png
                   --cote haut|droite|bas|gauche --sortie ASSEMBLAGE.json [--ecraser]
        Accole la pièce au côté nommé de la capture, centrée sur l'autre axe : deux
        écrans d'une même démarche en une image. Écrit ASSEMBLAGE.json et, à côté,
        sa nouvelle image d'origine, ASSEMBLAGE.png. Les annotations des deux suivent
        leur image, masques compris ; le cadre et la provenance sont ceux de la
        capture. Un document s'y donne avec ses annotations ; une image, telle quelle.
        Recadré, il s'accole tel qu'on le voit : si l'une de ses annotations dépasse
        de ce qui reste, toutes entrent dans l'image et ne se modifient plus.
        Rien des fichiers donnés n'est remplacé, même avec --ecraser.

    ccraft tampons
        Liste les tampons standards : des icônes — coche, croix, attention… — et des
        tampons encreurs — approuve, confidentiel… —, chacun avec ses proportions.

    ccraft tamponner DOCUMENT.json --tampon NOM|IMAGE.png --zone X,Y,LARGEUR[,HAUTEUR]
                     [--opacite POURCENTS] [--rotation DEGRES] [--sortie DOCUMENT.json]
                     [--ecraser]
        Pose un tampon sur le document : un tampon standard, par son nom, ou une image
        PNG, sa transparence comprise. Le document en contient alors le dessin. Sans
        HAUTEUR, le tampon garde ses proportions. --opacite de 1 à 100, 100 par
        défaut ; --rotation en degrés, dans le sens des aiguilles d'une montre.
        Sans --sortie, le document donné est réécrit ; son image d'origine, jamais.

    ccraft detourer IMAGE.png --sortie TAMPON.png [--zone X,Y,LARGEUR,HAUTEUR]
                    [--tolerance POURCENTS] [--partout] [--ecraser]
        Détoure ce que montre la zone — l'image entière sans --zone : le fond, lu sur
        le bord de la zone, devient transparent, et l'image se rogne à ce qui reste.
        De quoi faire un tampon d'une icône ou d'un logo pris à l'écran. --tolerance
        de 0 à 100, 12 par défaut : l'écart de couleur encore pris pour du fond.
        --partout retire aussi le fond enfermé dans le sujet, comme le dedans d'un
        « o ». Un fond chargé — une photographie — ne se détoure pas.

    ccraft mode-operatoire --sortie DOSSIER [--titre TITRE]
                           --etape CAPTURE.json|IMAGE.png [--legende TEXTE]
                           [--etape ... [--legende ...]]... [--filigrane CONFIGURATION.json]
        Exporte un mode opératoire dans un dossier neuf : README.md donne le titre
        puis chaque étape, dans l'ordre des --etape — « Étape 1 », sa légende, son
        image —, et chaque image est posée à côté, aplatie : 01.png, 02.png…
        Une --legende va à l'--etape qui la précède. C'est du texte, pas du
        Markdown : elle paraît telle qu'on l'a tapée, ses sauts de ligne compris.
        Un document se rend, masques compris ; une image se prend telle quelle,
        sauf l'image d'origine d'un document posé à côté d'elle, que ses masques ne
        couvrent pas : celle-là est refusée. --filigrane comme pour « rendre ».
        DOSSIER ne doit pas exister : rien n'est remplacé.

    ccraft bibliotheque inventaire|rechercher|collections|usages|stockage|doublons RACINE
                        [--projet NOM] [--texte MOTS] [--criteres FILTRES.json | --collection NOM]
                        [--id ID] [--debut N] [--limite N] [--chemins]
    ccraft bibliotheque classer RACINE --id ID [--id ID] --modification ACTION.json|--regles
                        [--appliquer PLAN]
        Lecture locale et simulation sans écriture. Seul classer --appliquer écrit.
        Codes 0 complet, 1 refus, 2 arguments, 3 partiel. Voir ccraft aide bibliotheque.

    ccraft diffusion deposer SOURCE DOCUMENT.md --texte DESCRIPTION [--confirmer VISA]
    ccraft diffusion ticket SOURCE DOSSIER --texte DESCRIPTION --cible gitlab|github|jira [--complement]
    ccraft diffusion examiner AVANT APRES DOSSIER [--ocr LANGUE] [--details]
    ccraft diffusion actualiser AVANT APRES DOSSIER --choix NUMEROS [--texte DESCRIPTION] [--confirmer VISA]
    ccraft diffusion historique DOSSIER
    ccraft diffusion annuler DOSSIER LOT [--confirmer VISA]
        Exports locaux et révisions. Voir ccraft aide diffusion.
    ccraft relecture preparer SOURCE... --sortie PROJET.json
    ccraft relecture verifier PROJET.json
    ccraft relecture importer PROJET.json RETOUR.json... --sortie NOUVEAU.json
    ccraft relecture lecteur PROJET.json --confirmer VISA --sortie AVIS.html [--discussions] [--anglais]
    ccraft relecture rapport PROJET.json --confirmer VISA --sortie DOSSIER [--anglais]
        Échanges hors ligne sur des rendus protégés. Voir ccraft aide relecture.

    ccraft raccourcir verifier|exporter SOURCE... (--projet FICHIER [--extrait NOM] | --modele FICHIER)
        [--sortie DOSSIER] [--confirmer EMPREINTE]
        Les modèles exigent une relecture. Voir ccraft aide raccourcir.

    ccraft extraire verifier|exporter SOURCE... [--mode texte|tableau|code|journaux|donnees]
        [--modele MODELE.json] [--langue fr|en] [--format txt|tsv|csv|md|json|xlsx]
        [--sortie FICHIER]
        Lit localement les rendus protégés avec Tesseract. SOURCE est un document,
        un PNG autonome ou un dossier. Seul exporter écrit un fichier neuf.
        Un champ incertain, un doublon ou une source modifiée bloque le lot.

    ccraft studio verifier|exporter STUDIO.json [--page ID] [--format NOM] [--langue CODE]
                      [--sortie DOSSIER] [--partiel]
        Contrôle les visuels sans les approuver. Seul exporter écrit dans le dossier
        demandé. Les images identiques restent en place. Sans --partiel, une seule
        vue à revoir suspend le lot. Codes 0 complet, 1 erreur, 2 syntaxe, 3 à revoir.

    ccraft inspecter REGLES.json --vue macos|windows|linux|? ECHELLE|auto|? DOCUMENT.json
                      [--theme NOM] [--etat NOM] [--decaler DX,DY] [--vue ...] [--rapport DOSSIER]
        Contrôles graphiques locaux sur les prises protégées. ECHELLE vaut par exemple 1.5.
        JSON versionné même en cas d’écart. Codes 0 conforme, 1 incomplet (prioritaire),
        2 syntaxe incorrecte, 3 écart. Le dossier neuf reçoit un schéma par contrôle.

    ccraft maquette rendu|ticket|controle PROJET.json DOCUMENT.json --variante ID
                    --sortie DOSSIER [--nouvelle DOCUMENT.json] [--aligner auto|aucun|DX,DY]
                    [--seuil POURCENT] [--strict X,Y,L,H] [--ignorer X,Y,L,H]
        Exporte localement une variante approuvée. Le contrôle exige une nouvelle
        capture et distingue les écarts des zones non vérifiées. Aucune transmission.

    ccraft illustration DOCUMENT.json… --format png|svg --sortie DOSSIER
        Rend les illustrations approuvées dans un dossier neuf. Le SVG exige
        des formes autonomes, sans cadre. Le code 3 exige une révision du lot.

    ccraft guide analyser GUIDE.json [--etape ID SOURCE]…
    ccraft guide regenerer GUIDE.json --sortie DOSSIER [--langue original|fr|en|de]
        Le choix de langue est obligatoire pour un guide multilingue.
        Analyse locale de la révision et de ses sources. Un candidat est associé
        par identifiant. Seule une version approuvée et intacte peut être écrite
        dans un dossier neuf. Le code 3 indique une révision nécessaire.

    ccraft comparer AVANT APRES [--seuil POURCENT] [--strict X,Y,L,H]
                    [--ignorer X,Y,L,H] [--standard X,Y,L,H] [--aligner auto|aucun|DX,DY]
                    [--reference ESSAI.json] [--rapport RAPPORT.png] [--filigrane CONFIG.json]
        Compare deux documents ou PNG autonomes, hors écran. Seuil par défaut 0 %.
        Les zones sont répétables. Une référence approuvée fournit toutes les règles.
        Un rapport demandé doit porter un nom neuf. Code 3 en cas de régression.

    ccraft aide [document | configuration]
        Sans sujet, cette aide. « document » : le format du document — annotations,
        masques, rognage, cadre — tel que cette version de ccraft le lit. « configuration » :
        celui du fichier de configuration, filigrane compris.

    ccraft aide bibliotheque | comparer | diffusion | extraction | guide | inspecter
                | maquette | raccourcir | relecture | studio
        Le manuel d'une commande : ses fichiers, ses contrôles et ses refus.

    ccraft --version

Sur la sortie standard, une description en JSON de ce qui a été produit ; sur
l'erreur standard, les refus et les avertissements.

CODES DE RETOUR
    0  réussi    1  refusé : document, image ou fichier    2  mal appelée
    3  régression visuelle (comparer) ou révision requise (guide)
";

/// Les formats et les manuels des commandes, tels que cette version les suit : la documentation
/// du dépôt, embarquée à la compilation. Un agent lit ainsi ce que fait le `ccraft` qu'il a sous
/// la main, et non une copie qui serait restée à une autre version (ADR 0027).
const SUJETS: &[(&[&str], &str, &str)] = &[
    (
        &["document"],
        "format-document.md",
        include_str!("../../docs/format-document.md"),
    ),
    (
        &["configuration"],
        "format-configuration.md",
        include_str!("../../docs/format-configuration.md"),
    ),
    (
        &["bibliotheque"],
        "bibliotheque.md",
        include_str!("../../docs/bibliotheque.md"),
    ),
    (
        &["comparer"],
        "comparaison.md",
        include_str!("../../docs/comparaison.md"),
    ),
    (
        &["diffusion"],
        "diffusion.md",
        include_str!("../../docs/diffusion.md"),
    ),
    (
        &["extraction", "extraire"],
        "extraction.md",
        include_str!("../../docs/extraction.md"),
    ),
    (
        &["guide"],
        "guides.md",
        include_str!("../../docs/guides.md"),
    ),
    (
        &["inspecter"],
        "mesures.md",
        include_str!("../../docs/mesures.md"),
    ),
    (
        &["maquette"],
        "maquettes.md",
        include_str!("../../docs/maquettes.md"),
    ),
    (
        &["raccourcir"],
        "raccourcir.md",
        include_str!("../../docs/raccourcir.md"),
    ),
    (
        &["relecture"],
        "relecture.md",
        include_str!("../../docs/relecture.md"),
    ),
    (
        &["studio"],
        "studio.md",
        include_str!("../../docs/studio.md"),
    ),
];

/// Un échec, et le code de retour qui lui correspond.
enum Echec {
    Usage(String),
    Refus(String),
}

impl<E: std::fmt::Display> From<E> for Echec {
    fn from(e: E) -> Self {
        Echec::Refus(e.to_string())
    }
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments.first().is_some_and(|c| c == "bibliotheque") {
        return bibliotheque::lancer(&arguments[1..]);
    }
    if arguments.first().is_some_and(|c| c == "diffusion") {
        return diffusion::lancer(&arguments[1..]);
    }
    if arguments.first().is_some_and(|c| c == "relecture") {
        return relecture::lancer(&arguments[1..]);
    }
    if arguments.first().is_some_and(|c| c == "raccourcir") {
        return raccourcir::lancer(&arguments[1..]);
    }
    if arguments.first().is_some_and(|c| c == "extraire") {
        return extraire::lancer(&arguments[1..]);
    }
    if arguments.first().is_some_and(|c| c == "studio") {
        return studio::lancer(&arguments[1..]);
    }
    if arguments.first().is_some_and(|c| c == "inspecter") {
        return inspecter::lancer(&arguments[1..]);
    }
    if arguments.first().is_some_and(|c| c == "maquette") {
        return maquette::lancer(&arguments[1..]);
    }
    if arguments.first().is_some_and(|c| c == "illustration") {
        return illustrer::lancer(&arguments[1..]);
    }
    if arguments.first().is_some_and(|c| c == "guide") {
        return guide::lancer(&arguments[1..]);
    }
    if arguments.first().is_some_and(|c| c == "comparer") {
        return comparer::lancer(&arguments[1..]);
    }
    match executer(&arguments) {
        Ok(Some(description)) => {
            println!(
                "{}",
                serde_json::to_string_pretty(&description).expect("du JSON s'écrit")
            );
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(Echec::Refus(message)) => {
            eprintln!("ccraft : {message}");
            ExitCode::from(1)
        }
        Err(Echec::Usage(message)) => {
            eprintln!("ccraft : {message}\n\n{AIDE}");
            ExitCode::from(2)
        }
    }
}

/// Les arguments d'une sous-commande : un chemin, et des options.
struct Arguments {
    chemin: PathBuf,
    sortie: Option<PathBuf>,
    filigrane: Option<PathBuf>,
    zone: Option<String>,
    piece: Option<PathBuf>,
    cote: Option<String>,
    tampon: Option<String>,
    opacite: Option<String>,
    rotation: Option<String>,
    tolerance: Option<String>,
    partout: bool,
    ecraser: bool,
}

/// Les options que prend chaque commande. Une option d'une autre commande est refusée :
/// ignorée, elle laisserait croire qu'elle a servi.
fn options_de(commande: &str) -> &'static [&'static str] {
    match commande {
        "nouveau" => &["--sortie", "--ecraser"],
        "rendre" => &["--sortie", "--filigrane", "--ecraser"],
        "reperer" => &["--sortie", "--zone", "--ecraser"],
        "accoler" => &["--piece", "--cote", "--sortie", "--ecraser"],
        "tamponner" => &[
            "--tampon",
            "--zone",
            "--opacite",
            "--rotation",
            "--sortie",
            "--ecraser",
        ],
        "detourer" => &[
            "--sortie",
            "--zone",
            "--tolerance",
            "--partout",
            "--ecraser",
        ],
        _ => &[],
    }
}

fn lire_arguments(commande: &str, suite: &[String]) -> Result<Arguments, Echec> {
    let mut chemin = None;
    let (mut sortie, mut filigrane, mut zone) = (None, None, None);
    let (mut piece, mut cote) = (None, None);
    let (mut tampon, mut opacite, mut rotation, mut tolerance) = (None, None, None, None);
    let (mut ecraser, mut partout) = (false, false);
    let mut suite = suite.iter();
    while let Some(argument) = suite.next() {
        match argument.as_str() {
            option if option.starts_with('-') && !options_de(commande).contains(&option) => {
                return Err(Echec::Usage(format!(
                    "option inconnue pour « {commande} » : {option}"
                )));
            }
            "--ecraser" => ecraser = true,
            "--partout" => partout = true,
            option if option.starts_with('-') => {
                let (place, attendu) = match option {
                    "--sortie" => (&mut sortie, "un chemin"),
                    "--filigrane" => (&mut filigrane, "un chemin"),
                    "--piece" => (&mut piece, "un chemin"),
                    "--cote" => (&mut cote, "haut, droite, bas ou gauche"),
                    "--tampon" => (&mut tampon, "le nom d'un tampon, ou une image PNG"),
                    "--opacite" => (&mut opacite, "un pourcentage, de 1 à 100"),
                    "--rotation" => (&mut rotation, "un angle en degrés"),
                    "--tolerance" => (&mut tolerance, "un pourcentage, de 0 à 100"),
                    "--zone" if commande == "tamponner" => {
                        (&mut zone, "X,Y,LARGEUR ou X,Y,LARGEUR,HAUTEUR")
                    }
                    _ => (&mut zone, "X,Y,LARGEUR,HAUTEUR"),
                };
                let valeur = suite
                    .next()
                    .ok_or_else(|| Echec::Usage(format!("{option} attend {attendu}")))?;
                if place.replace(valeur.clone()).is_some() {
                    return Err(Echec::Usage(format!("{option} donné deux fois")));
                }
            }
            valeur => {
                if chemin.replace(PathBuf::from(valeur)).is_some() {
                    return Err(Echec::Usage(format!(
                        "« {commande} » prend un seul fichier"
                    )));
                }
            }
        }
    }
    let chemin = chemin.ok_or_else(|| Echec::Usage(format!("« {commande} » attend un fichier")))?;
    Ok(Arguments {
        chemin,
        sortie: sortie.map(PathBuf::from),
        filigrane: filigrane.map(PathBuf::from),
        zone,
        piece: piece.map(PathBuf::from),
        cote,
        tampon,
        opacite,
        rotation,
        tolerance,
        partout,
        ecraser,
    })
}

fn executer(arguments: &[String]) -> Result<Option<Value>, Echec> {
    let Some((commande, suite)) = arguments.split_first() else {
        return Err(Echec::Usage("aucune commande".into()));
    };
    match commande.as_str() {
        "-h" | "--aide" | "--help" | "aide" => {
            print!("{}", aide(suite)?);
            Ok(None)
        }
        "-V" | "--version" => {
            println!("ccraft {}", env!("CARGO_PKG_VERSION"));
            Ok(None)
        }
        "nouveau" => nouveau(lire_arguments(commande, suite)?).map(Some),
        "rendre" => rendre(lire_arguments(commande, suite)?).map(Some),
        "reperer" => reperer(lire_arguments(commande, suite)?).map(Some),
        "accoler" => accoler(lire_arguments(commande, suite)?).map(Some),
        "tampons" => match suite {
            [] => Ok(Some(tampons())),
            [premier, ..] => Err(Echec::Usage(format!(
                "« tampons » ne prend rien — reçu « {premier} »"
            ))),
        },
        "tamponner" => tamponner(lire_arguments(commande, suite)?).map(Some),
        "detourer" => detourer_image(lire_arguments(commande, suite)?).map(Some),
        "mode-operatoire" => mode_operatoire(lire_serie(suite)?).map(Some),
        autre => Err(Echec::Usage(format!("commande inconnue : {autre}"))),
    }
}

/// L'aide, ou la référence d'un format. Celle-ci commence par dire de quelle version de
/// `ccraft` elle vient, et où mènent ses liens : écrite pour le dépôt, elle désigne les ADR
/// par des chemins relatifs à son dossier `docs/`.
fn aide(suite: &[String]) -> Result<String, Echec> {
    if suite.is_empty() {
        return Ok(AIDE.to_owned());
    }
    let manuel = SUJETS
        .iter()
        .find(|(noms, ..)| matches!(suite, [sujet] if noms.contains(&sujet.as_str())));
    let Some((_, fichier, texte)) = manuel else {
        let noms: Vec<_> = SUJETS.iter().map(|(noms, ..)| noms[0]).collect();
        return Err(Echec::Usage(format!(
            "l'aide prend un sujet parmi {} — reçu : {}",
            noms.join(", "),
            suite.join(" ")
        )));
    };
    Ok(format!(
        "<!-- ccraft {} : docs/{fichier}, tel que cette version le lit. Ses liens relatifs \
         partent de {}/-/tree/main/docs/ -->\n\n{texte}",
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_REPOSITORY")
    ))
}

fn lire(chemin: &Path) -> Result<Vec<u8>, Echec> {
    fs::read(chemin).map_err(|e| Echec::Refus(format!("{} : {e}", chemin.display())))
}

fn absolu(chemin: &Path) -> Result<PathBuf, Echec> {
    fs::canonicalize(chemin).map_err(|e| Echec::Refus(format!("{} : {e}", chemin.display())))
}

/// Le chemin absolu d'un fichier qui n'existe peut-être pas encore : son dossier, lui,
/// doit exister.
fn absolu_a_venir(chemin: &Path) -> Result<PathBuf, Echec> {
    let nom = chemin
        .file_name()
        .ok_or_else(|| Echec::Usage(format!("{} ne nomme pas un fichier", chemin.display())))?;
    let dossier = match chemin.parent() {
        Some(d) if !d.as_os_str().is_empty() => d,
        _ => Path::new("."),
    };
    Ok(absolu(dossier)?.join(nom))
}

/// Deux chemins désignent-ils le même fichier ? Comparer les chemins ne suffit pas : sous
/// macOS et sous Windows, le système de fichiers ignore la casse par défaut, et
/// `Capture.PNG` y est `capture.png`. On compare donc aussi l'identité des fichiers, quand
/// les deux existent.
fn meme_fichier(a: &Path, b: &Path) -> bool {
    a == b || same_file::is_same_file(a, b).unwrap_or(false)
}

/// Un chemin tel qu'il s'écrit dans le JSON. Refusé s'il n'est pas de l'UTF-8 : écrit
/// approximativement, il désignerait un autre fichier — et ce refus vient avant toute
/// écriture, pas après.
fn en_texte(chemin: &Path) -> Result<String, Echec> {
    chemin.to_str().map(str::to_owned).ok_or_else(|| {
        Echec::Refus(format!(
            "{} : chemin qui n'est pas de l'UTF-8",
            chemin.to_string_lossy()
        ))
    })
}

/// Écrit un fichier en entier ou pas du tout : dans un fichier voisin, renommé une fois
/// complet. Un fichier tronqué par une écriture interrompue serait une image ou un document
/// plausible et faux.
fn ecrire(chemin: &Path, octets: &[u8], ecraser: bool) -> Result<(), Echec> {
    if !ecraser && chemin.exists() {
        return Err(Echec::Refus(format!(
            "{} existe déjà : --ecraser pour le remplacer",
            chemin.display()
        )));
    }
    let nom = chemin
        .file_name()
        .expect("un chemin absolu à venir a un nom")
        .to_string_lossy();
    let provisoire = chemin.with_file_name(format!(".{nom}.ccraft-{}", std::process::id()));
    disque::poser(&provisoire, chemin, octets)
        .map_err(|e| Echec::Refus(format!("{} : {e}", chemin.display())))
}

/// Le chemin de `cible` vu depuis le dossier `depuis`, séparé par des `/` — la forme que
/// le document exige, la même sur tous les systèmes.
fn chemin_relatif(cible: &Path, depuis: &Path) -> Result<String, Echec> {
    let cible: Vec<Component> = cible.components().collect();
    let depuis: Vec<Component> = depuis.components().collect();
    if cible.first() != depuis.first() {
        return Err(Echec::Refus(
            "l'image et le document ne sont pas sur le même volume : le document ne peut pas \
             désigner l'image par un chemin relatif"
                .into(),
        ));
    }
    let commun = cible
        .iter()
        .zip(&depuis)
        .take_while(|(a, b)| a == b)
        .count();
    let mut parties: Vec<String> = vec!["..".into(); depuis.len() - commun];
    for partie in &cible[commun..] {
        let texte = partie.as_os_str().to_str().ok_or_else(|| {
            Echec::Refus(format!(
                "le nom « {} » n'est pas de l'UTF-8",
                partie.as_os_str().to_string_lossy()
            ))
        })?;
        parties.push(texte.to_owned());
    }
    Ok(parties.join("/"))
}

fn nouveau(arguments: Arguments) -> Result<Value, Echec> {
    let image = absolu(&arguments.chemin)?;
    let document = match &arguments.sortie {
        Some(sortie) => absolu_a_venir(sortie)?,
        None => image.with_extension("json"),
    };
    if meme_fichier(&document, &image) {
        return Err(Echec::Refus(format!(
            "{} : le document remplacerait l'image",
            image.display()
        )));
    }
    let fichier = en_texte(&document)?;
    let dossier = document.parent().expect("un chemin absolu a un dossier");
    let octets = lire(&image)?;
    let (contenu, avertissements) = Document::nouveau(&chemin_relatif(&image, dossier)?, &octets)?;
    ecrire(&document, contenu.ecrire().as_bytes(), arguments.ecraser)?;
    let avertissements = signaler(&avertissements);
    Ok(json!({
        "commande": "nouveau",
        "fichier": fichier,
        "origine": contenu.origine,
        "avertissements": avertissements,
    }))
}

fn exiger_illustration_validee(d: &Document) -> Result<(), Echec> {
    if d.illustration.as_ref().is_some_and(|i| !i.validee(d)) {
        return Err(Echec::Refus("illustration à relire dans l’éditeur".into()));
    }
    Ok(())
}

fn rendre(arguments: Arguments) -> Result<Value, Echec> {
    let sortie = arguments
        .sortie
        .as_deref()
        .ok_or_else(|| Echec::Usage("« rendre » attend --sortie IMAGE.png".into()))?;
    let chemin_document = absolu(&arguments.chemin)?;
    let texte = fs::read_to_string(&chemin_document)
        .map_err(|e| Echec::Refus(format!("{} : {e}", chemin_document.display())))?;
    let document = Document::lire(&texte)
        .map_err(|e| Echec::Refus(format!("{} : {e}", chemin_document.display())))?;

    exiger_illustration_validee(&document)?;
    let dossier = chemin_document
        .parent()
        .expect("un chemin absolu a un dossier");
    let origine = absolu(&dossier.join(&document.origine.fichier))?;
    let sortie = absolu_a_venir(sortie)?;
    // Même avec --ecraser : l'image d'origine est ce que les masques recouvrent, et le
    // document ne se rendrait plus jamais ; le document lui-même serait perdu.
    let sur_l_origine = meme_fichier(&sortie, &origine);
    if sur_l_origine || meme_fichier(&sortie, &chemin_document) {
        return Err(Echec::Refus(format!(
            "{} : l'image aplatie remplacerait {}",
            sortie.display(),
            if sur_l_origine {
                "l'image d'origine du document"
            } else {
                "le document"
            }
        )));
    }

    // Le filigrane se lit et se vérifie avant tout rendu : un filigrane qui ne se dessine
    // pas refuse le rendu, plutôt que de rendre une image sans lui.
    let filigrane = lire_filigrane(arguments.filigrane.as_deref())?;

    let (fichier, fichier_document) = (en_texte(&sortie)?, en_texte(&chemin_document)?);
    // Le filigrane se pose sur la capture, sous le cadre (ADR 0020).
    let aplatie = aplatir_avec(
        &document,
        &lire(&origine)?,
        filigrane.as_ref().map(|(_, pret)| pret),
    )?;
    let image = aplatie.image;
    let png = encoder_png(&image)?;
    ecrire(&sortie, &png, arguments.ecraser)?;
    let avertissements = signaler(&aplatie.avertissements);
    Ok(json!({
        "commande": "rendre",
        "fichier": fichier,
        "largeur": image.largeur(),
        "hauteur": image.hauteur(),
        "sha256": empreinte_sha256(&png),
        "document": fichier_document,
        "filigrane": filigrane.as_ref().map(|(chemin, _)| chemin),
        "annotations": document.annotations.len(),
        "masques": document.annotations.iter().filter(|a| a.est_un_masque()).count(),
        "avertissements": avertissements,
    }))
}

/// Le filigrane d'un fichier de configuration de Capture-Craft, prêt à poser, et le chemin
/// absolu de ce fichier. Refusé s'il n'a rien à poser : `--filigrane` demande un filigrane,
/// une image qui sortirait sans lui serait plausible et fausse.
fn lire_filigrane(chemin: Option<&Path>) -> Result<Option<(String, FiligranePret)>, Echec> {
    let Some(chemin) = chemin else {
        return Ok(None);
    };
    let chemin = absolu(chemin)?;
    let texte = fs::read_to_string(&chemin)
        .map_err(|e| Echec::Refus(format!("{} : {e}", chemin.display())))?;
    let configuration = Configuration::lire(&texte)
        .map_err(|e| Echec::Refus(format!("{} : {e}", chemin.display())))?;
    let dessin = &configuration.filigrane.dessin;
    if dessin.est_vide() {
        return Err(Echec::Refus(format!(
            "{} : le filigrane n'a ni texte ni logo, il n'y a rien à poser",
            chemin.display()
        )));
    }
    Ok(Some((en_texte(&chemin)?, dessin.preparer()?)))
}

/// Une zone de l'image, en pixels entiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Zone {
    x: u32,
    y: u32,
    largeur: u32,
    hauteur: u32,
}

fn lire_zone(texte: &str) -> Result<Zone, Echec> {
    let mal_ecrite = || {
        Echec::Usage(format!(
            "--zone attend X,Y,LARGEUR,HAUTEUR, quatre entiers positifs — reçu « {texte} »"
        ))
    };
    let nombres = texte
        .split(',')
        .map(|n| n.trim().parse::<u32>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| mal_ecrite())?;
    let [x, y, largeur, hauteur] = nombres[..] else {
        return Err(mal_ecrite());
    };
    if largeur == 0 || hauteur == 0 {
        return Err(Echec::Usage(format!(
            "--zone : une largeur et une hauteur d'au moins un pixel — reçu « {texte} »"
        )));
    }
    Ok(Zone {
        x,
        y,
        largeur,
        hauteur,
    })
}

/// Une petite zone s'agrandit, pixel pour pixel, jusqu'à environ ce côté : vue en entier,
/// une ligne de texte de 40 pixels de haut ne laisse pas voir si un masque la couvre.
const COTE_AGRANDI: u32 = 800;
const AGRANDISSEMENT_MAX: u32 = 8;

/// Les couleurs de la grille : un magenta, que les interfaces n'emploient presque jamais.
const COULEUR_LIGNE: &str = "#ff00ffb0";
const COULEUR_CHIFFRES: &str = "#b000b0";

/// L'image de travail de `reperer` : la zone, agrandie si elle est petite, et deux bandeaux
/// blancs — en haut les abscisses, à gauche les ordonnées. Les chiffres vivent dans les
/// bandeaux : posés sur l'image, ils cacheraient ce qu'on vient y vérifier. Seuls les traits
/// de la grille, fins et translucides, la traversent.
struct Planche {
    zone: Zone,
    echelle: u32,
    /// La taille des chiffres et l'épaisseur des traits, en pixels de la planche.
    taille: f32,
    epaisseur: f32,
    /// L'écart entre deux lignes, en pixels de l'image : en largeur, puis en hauteur.
    pas: (u32, u32),
    haut: u32,
    gauche: u32,
}

/// La largeur d'un chiffre d'Inter en gras, en cadratins, arrondie au-dessus : de quoi
/// réserver la place d'un nombre sans le mesurer.
const CHASSE_CHIFFRE: f32 = 0.66;

impl Planche {
    fn new(zone: Zone) -> Planche {
        let echelle = (COTE_AGRANDI / zone.largeur.max(zone.hauteur)).clamp(1, AGRANDISSEMENT_MAX);
        let cote = (zone.largeur.max(zone.hauteur) * echelle) as f32;
        // Les chiffres et le trait suivent la taille de l'image : vue réduite pour tenir dans
        // un écran, ou dans ce que lit un modèle, elle les garde lisibles.
        let taille = (cote / 90.0).max(12.0).round();
        let epaisseur = (cote / 1200.0).max(1.0);
        // Une quinzaine de lignes au plus sur le grand côté, et au moins trois sur le petit :
        // une bande large et basse sans ligne dans sa hauteur ne situerait rien. Le seul
        // plancher est la place d'un nombre entre deux lignes — plus large qu'il n'est haut.
        let (largeur, hauteur) = (
            (zone.largeur * echelle) as f32,
            (zone.hauteur * echelle) as f32,
        );
        let pas = |cote_de_l_axe: f32, place: f32| {
            pas_rond((cote / 14.0).min(cote_de_l_axe / 3.0).max(place) / echelle as f32)
        };
        let pas = (pas(largeur, taille * 3.5), pas(hauteur, taille * 1.6));
        let chiffres = (zone.y + zone.hauteur).to_string().len() as f32;
        Planche {
            zone,
            echelle,
            taille,
            epaisseur,
            pas,
            haut: (taille * 1.6).ceil() as u32,
            gauche: (taille * (CHASSE_CHIFFRE * chiffres + 0.6)).ceil() as u32,
        }
    }

    fn largeur(&self) -> u32 {
        self.gauche + self.zone.largeur * self.echelle
    }

    fn hauteur(&self) -> u32 {
        self.haut + self.zone.hauteur * self.echelle
    }

    /// La zone de `image`, chaque pixel répété `echelle` fois dans chaque sens — sans
    /// lissage : agrandi, un pixel reste celui qu'a l'image —, sous et à droite des bandeaux.
    fn poser(&self, image: &ImageRvba) -> Result<ImageRvba, Echec> {
        let (largeur, hauteur) = (self.largeur() as usize, self.hauteur() as usize);
        let mut octets = vec![255u8; largeur * hauteur * 4];
        let rangee = image.largeur() as usize * 4;
        let (debut, fin) = (
            self.zone.x as usize * 4,
            (self.zone.x + self.zone.largeur) as usize * 4,
        );
        for y in 0..self.zone.hauteur * self.echelle {
            let source = (self.zone.y + y / self.echelle) as usize * rangee;
            let pixels = &image.octets()[source + debut..source + fin];
            let mut i = ((self.haut + y) as usize * largeur + self.gauche as usize) * 4;
            for pixel in pixels.as_chunks::<4>().0 {
                for _ in 0..self.echelle {
                    octets[i..i + 4].copy_from_slice(pixel);
                    i += 4;
                }
            }
        }
        Ok(ImageRvba::new(largeur as u32, hauteur as u32, octets)?)
    }

    /// La grille, en annotations : le dessin du cœur, le même que celui de toute capture
    /// (ADR 0004). Les lignes tombent sur les multiples du pas, en coordonnées de l'image
    /// entière, et sur la frontière des pixels — là où tombe le bord d'un masque de la même
    /// coordonnée.
    fn grille(&self) -> Result<Vec<Annotation>, Echec> {
        let taille = self.taille;
        let (largeur, hauteur) = (self.largeur() as f32, self.hauteur() as f32);
        let (haut, gauche) = (self.haut as f32, self.gauche as f32);
        let ligne = |de: [f32; 2], vers: [f32; 2]| {
            json!({ "type": "ligne", "de": de, "vers": vers,
                    "trace": { "couleur": COULEUR_LIGNE, "epaisseur": self.epaisseur } })
        };
        let chiffres = |position: [f32; 2], valeur: u32| {
            json!({ "type": "texte", "position": position, "texte": valeur.to_string(),
                    "taille": taille, "couleur": COULEUR_CHIFFRES, "graisse": "grasse" })
        };
        let multiples = |debut: u32, longueur: u32, pas: u32| {
            let premier = debut.div_ceil(pas) * pas;
            (premier..debut + longueur).step_by(pas as usize)
        };
        // Le trait déborde un peu dans le bandeau, sous le nombre qu'il porte : un repère.
        let repere = taille * 0.35;

        let mut annotations = Vec::new();
        for x in multiples(self.zone.x, self.zone.largeur, self.pas.0) {
            let xs = gauche + ((x - self.zone.x) * self.echelle) as f32;
            annotations.push(ligne([xs, haut - repere], [xs, hauteur]));
            let chasse = CHASSE_CHIFFRE * taille * x.to_string().len() as f32;
            let centre = (xs - chasse / 2.0).clamp(0.0, (largeur - chasse).max(0.0));
            annotations.push(chiffres([centre, taille * 0.1], x));
        }
        for y in multiples(self.zone.y, self.zone.hauteur, self.pas.1) {
            let ys = haut + ((y - self.zone.y) * self.echelle) as f32;
            annotations.push(ligne([gauche - repere, ys], [largeur, ys]));
            // Le nombre centré sur sa ligne : l'encre d'un chiffre va de 0,24 à 0,97
            // cadratin sous sa position.
            let centre = (ys - taille * 0.6).min(hauteur - taille);
            annotations.push(chiffres([taille * 0.2, centre], y));
        }
        annotations
            .into_iter()
            .map(serde_json::from_value)
            .collect::<Result<Vec<Annotation>, _>>()
            .map_err(|e| Echec::Refus(format!("la grille ne s'écrit pas : {e}")))
    }
}

/// Le pas de la grille : le premier nombre rond — 1, 2, 2,5 ou 5 fois une puissance de dix
/// — d'au moins `minimum` pixels de l'image. Rond, pour qu'une coordonnée se lise entre deux
/// lignes sans calcul.
fn pas_rond(minimum: f32) -> u32 {
    let mut base: u64 = 1;
    loop {
        for pas in [base, base * 2, base * 5 / 2, base * 5] {
            if pas as f32 >= minimum {
                return u32::try_from(pas).unwrap_or(u32::MAX).max(1);
            }
        }
        base *= 10;
    }
}

fn reperer(arguments: Arguments) -> Result<Value, Echec> {
    let sortie = arguments
        .sortie
        .as_deref()
        .ok_or_else(|| Echec::Usage("« reperer » attend --sortie REPERES.png".into()))?;
    let demandee = arguments.zone.as_deref().map(lire_zone).transpose()?;
    let source = absolu(&arguments.chemin)?;
    let sortie = absolu_a_venir(sortie)?;
    let est_un_document = source
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"));

    // Un document se voit rendu : ses annotations, et ses masques, posés. Sans son cadre :
    // ses coordonnées sont alors celles de l'image aplatie, et le cadre ne recouvre rien de
    // ce qu'on y vérifie — il se pose après les masques, sans lire l'image (ADR 0018). Sans
    // son rognage non plus, qui décalerait toutes les coordonnées sans le dire : ce qui reste
    // d'une capture recadrée est la zone montrée, si l'on n'en demande pas une autre
    // (ADR 0059).
    let (image, reste, avertissements) = if est_un_document {
        let texte = fs::read_to_string(&source)
            .map_err(|e| Echec::Refus(format!("{} : {e}", source.display())))?;
        let mut document = Document::lire(&texte)
            .map_err(|e| Echec::Refus(format!("{} : {e}", source.display())))?;
        let dossier = source.parent().expect("un chemin absolu a un dossier");
        let origine = absolu(&dossier.join(&document.origine.fichier))?;
        if meme_fichier(&sortie, &origine) || meme_fichier(&sortie, &source) {
            return Err(Echec::Refus(format!(
                "{} : l'image de travail remplacerait le document ou son image d'origine",
                sortie.display()
            )));
        }
        document.cadre = None;
        let reste = document.rognage.take();
        let aplatie = aplatir(&document, &lire(&origine)?)?;
        (aplatie.image, reste, aplatie.avertissements)
    } else {
        if meme_fichier(&sortie, &source) {
            return Err(Echec::Refus(format!(
                "{} : l'image de travail remplacerait l'image",
                sortie.display()
            )));
        }
        let lue = decoder_png(&lire(&source)?)?;
        (lue.image, None, lue.avertissements)
    };
    let mut avertissements = avertissements
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<String>>();

    let (largeur, hauteur) = (image.largeur(), image.hauteur());
    let zone = match demandee {
        None => match reste {
            Some(r) => Zone {
                x: r.x,
                y: r.y,
                largeur: r.largeur,
                hauteur: r.hauteur,
            },
            None => Zone {
                x: 0,
                y: 0,
                largeur,
                hauteur,
            },
        },
        Some(z) => {
            if z.x >= largeur || z.y >= hauteur {
                return Err(Echec::Refus(format!(
                    "la zone {},{},{},{} est hors de l'image, qui fait {largeur} × {hauteur}",
                    z.x, z.y, z.largeur, z.hauteur
                )));
            }
            let gardee = Zone {
                largeur: z.largeur.min(largeur - z.x),
                hauteur: z.hauteur.min(hauteur - z.y),
                ..z
            };
            // Ramenée sans le dire, elle laisserait croire qu'on a vu ce qui en sort.
            if gardee != z {
                avertissements.push(format!(
                    "la zone dépasse l'image, qui fait {largeur} × {hauteur} : seule sa partie \
                     dans l'image est montrée, {},{},{},{}",
                    gardee.x, gardee.y, gardee.largeur, gardee.hauteur
                ));
            }
            gardee
        }
    };
    let planche = Planche::new(zone);
    let posee = encoder_png(&planche.poser(&image)?)?;
    let (mut travail, _) = Document::nouveau("reperes.png", &posee)?;
    travail.annotations = planche.grille()?;
    let quadrillee = aplatir(&travail, &posee)?.image;

    let (fichier, fichier_source) = (en_texte(&sortie)?, en_texte(&source)?);
    ecrire(&sortie, &encoder_png(&quadrillee)?, arguments.ecraser)?;
    let avertissements = signaler(&avertissements);
    Ok(json!({
        "commande": "reperer",
        "fichier": fichier,
        "source": fichier_source,
        "image": { "largeur": largeur, "hauteur": hauteur },
        "zone": { "x": zone.x, "y": zone.y, "largeur": zone.largeur, "hauteur": zone.hauteur },
        "echelle": planche.echelle,
        "pas": { "x": planche.pas.0, "y": planche.pas.1 },
        "decalage": [planche.gauche, planche.haut],
        "largeur": quadrillee.largeur(),
        "hauteur": quadrillee.hauteur(),
        "avertissements": avertissements,
    }))
}

/// Une capture donnée à `accoler` : son document — lu, ou fait pour une image —, son image
/// d'origine chargée, et les fichiers qu'elle occupe, que rien n'écrit.
struct Donnee {
    document: Document,
    origine: OrigineChargee,
    fichiers: Vec<PathBuf>,
    avertissements: Vec<String>,
}

fn donnee(chemin: &Path) -> Result<Donnee, Echec> {
    let chemin = absolu(chemin)?;
    let refus = |e: &dyn std::fmt::Display| Echec::Refus(format!("{} : {e}", chemin.display()));
    if chemin
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
    {
        let texte = fs::read_to_string(&chemin).map_err(|e| refus(&e))?;
        let document = Document::lire(&texte).map_err(|e| refus(&e))?;
        let dossier = chemin.parent().expect("un chemin absolu a un dossier");
        let image = absolu(&dossier.join(&document.origine.fichier))?;
        let origine =
            OrigineChargee::charger(&document.origine, &lire(&image)?).map_err(|e| refus(&e))?;
        let avertissements = origine
            .avertissements()
            .iter()
            .map(ToString::to_string)
            .collect();
        Ok(Donnee {
            document,
            origine,
            fichiers: vec![chemin, image],
            avertissements,
        })
    } else {
        let octets = lire(&chemin)?;
        let (document, avertissements) =
            Document::nouveau("image.png", &octets).map_err(|e| refus(&e))?;
        let origine = OrigineChargee::charger(&document.origine, &octets).map_err(|e| refus(&e))?;
        Ok(Donnee {
            document,
            origine,
            fichiers: vec![chemin],
            avertissements: avertissements.iter().map(ToString::to_string).collect(),
        })
    }
}

fn accoler(arguments: Arguments) -> Result<Value, Echec> {
    let usage = |m: &str| Echec::Usage(format!("« accoler » attend {m}"));
    let sortie = arguments
        .sortie
        .as_deref()
        .ok_or_else(|| usage("--sortie ASSEMBLAGE.json"))?;
    let chemin_piece = arguments.piece.as_deref().ok_or_else(|| usage("--piece"))?;
    let cote = match arguments.cote.as_deref() {
        Some(nom) => Cote::TOUS
            .into_iter()
            .find(|c| c.nom() == nom)
            .ok_or_else(|| {
                Echec::Usage(format!(
                    "--cote {nom} : attendu haut, droite, bas ou gauche"
                ))
            })?,
        None => return Err(usage("--cote haut|droite|bas|gauche")),
    };
    let document = absolu_a_venir(sortie)?;
    if !document
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
    {
        return Err(Echec::Usage(format!(
            "--sortie {} : le document assemblé s'écrit en .json, son image à côté en .png",
            document.display()
        )));
    }
    let image = document.with_extension("png");
    let base = donnee(&arguments.chemin)?;
    let piece = donnee(chemin_piece)?;
    // Même avec --ecraser : une image d'origine remplacée, et le document qui la désigne ne
    // se rendrait plus ; un document donné remplacé serait perdu.
    for ecrit in [&document, &image] {
        if let Some(donne) = base
            .fichiers
            .iter()
            .chain(&piece.fichiers)
            .find(|f| meme_fichier(ecrit, f))
        {
            return Err(Echec::Refus(format!(
                "{} : l'assemblage remplacerait {}, l'un des fichiers donnés",
                ecrit.display(),
                donne.display()
            )));
        }
    }
    let assemblage = base.document.accoler(
        &base.origine,
        Piece::document(&piece.document, &piece.origine)?,
        cote,
    )?;
    let mut assemble = assemblage.document;
    assemble.origine.fichier = image
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| {
            Echec::Refus(format!(
                "{} : nom qui n'est pas de l'UTF-8",
                image.display()
            ))
        })?
        .to_owned();
    assemble.valider()?;
    let (fichier, fichier_image) = (en_texte(&document)?, en_texte(&image)?);
    // Les deux refus avant toute écriture : une image écrite, puis un document refusé,
    // laisserait une image d'origine que rien ne désigne.
    if !arguments.ecraser
        && let Some(existe) = [&image, &document].into_iter().find(|f| f.exists())
    {
        return Err(Echec::Refus(format!(
            "{} existe déjà : --ecraser pour le remplacer",
            existe.display()
        )));
    }
    // L'image d'abord : un document écrit sans elle désignerait un fichier absent.
    ecrire(&image, &assemblage.png, arguments.ecraser)?;
    ecrire(&document, assemble.ecrire().as_bytes(), arguments.ecraser)?;
    let mut avertissements = base.avertissements;
    avertissements.extend(piece.avertissements);
    if assemblage.cadre_ecarte {
        avertissements.push(
            "la pièce avait un cadre, que l'assemblage ne reprend pas : il garde celui de la \
             capture"
                .into(),
        );
    }
    if assemblage.densites_differentes {
        avertissements.push(
            "la pièce et la capture ne disent pas la même densité : la pièce garde ses \
             pixels, et paraîtra plus grande ou plus petite que la capture"
                .into(),
        );
    }
    if assemblage.voile_change {
        avertissements.push(
            "le projecteur de la pièce n'avait pas le voile de celui de la capture : un \
             document n'en a qu'un, il prend celui de la capture"
                .into(),
        );
    }
    if assemblage.annotations_aplaties {
        avertissements.push(
            "une capture recadrée avait une annotation qui dépasse de ce qui en reste : toutes \
             les siennes sont entrées dans l'image, et ne se modifient plus"
                .into(),
        );
    }
    let avertissements = signaler(&avertissements);
    Ok(json!({
        "commande": "accoler",
        "fichier": fichier,
        "image": fichier_image,
        "origine": assemble.origine,
        "cote": cote.nom(),
        "capture": [assemblage.base.x, assemblage.base.y],
        "piece": [assemblage.piece.x, assemblage.piece.y],
        "annotations": assemble.annotations.len(),
        "masques": assemble.annotations.iter().filter(|a| a.est_un_masque()).count(),
        "avertissements": avertissements,
    }))
}

fn tampons() -> Value {
    let tampons: Vec<Value> = standards()
        .iter()
        .map(|t| {
            let (largeur, hauteur) = t.dessin.dimensions().expect("un tampon standard se mesure");
            json!({
                "nom": t.nom,
                "proportions": (largeur / hauteur * 100.0).round() / 100.0,
            })
        })
        .collect();
    json!({ "commande": "tampons", "tampons": tampons })
}

/// Le dessin que nomme `--tampon` : un tampon standard, ou une image PNG. Une image se
/// réencode : le document n'en garde que les pixels et la densité, rien de ce que le fichier
/// portait d'autre — date, logiciel, commentaire.
fn dessin_du_tampon(nom: &str) -> Result<(Dessin, String), Echec> {
    if let Some(tampon) = standards().into_iter().find(|t| t.nom == nom) {
        return Ok((tampon.dessin, tampon.nom));
    }
    let chemin = Path::new(nom);
    if !chemin
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("png"))
    {
        return Err(Echec::Usage(format!(
            "--tampon {nom} : ni un tampon standard — « ccraft tampons » les liste —, ni une \
             image .png"
        )));
    }
    let chemin = absolu(chemin)?;
    let refus = |e: &dyn std::fmt::Display| Echec::Refus(format!("{} : {e}", chemin.display()));
    let lue = decoder_png(&lire(&chemin)?).map_err(|e| refus(&e))?;
    let image = ImageDeTampon::depuis_image(&lue.image).map_err(|e| refus(&e))?;
    Ok((Dessin::Image(image), en_texte(&chemin)?))
}

/// Une zone de tampon : `X,Y,LARGEUR,HAUTEUR`, ou `X,Y,LARGEUR` et la hauteur que donnent
/// les proportions du dessin.
fn zone_du_tampon(texte: &str, dessin: &Dessin) -> Result<Rect, Echec> {
    let mal_ecrite = || {
        Echec::Usage(format!(
            "--zone attend X,Y,LARGEUR ou X,Y,LARGEUR,HAUTEUR — reçu « {texte} »"
        ))
    };
    let nombres = texte
        .split(',')
        .map(|n| n.trim().parse::<f32>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| mal_ecrite())?;
    let (x, y, largeur, hauteur) = match nombres[..] {
        [x, y, largeur, hauteur] => (x, y, largeur, hauteur),
        [x, y, largeur] => {
            let (l, h) = dessin.dimensions()?;
            (x, y, largeur, (largeur * h / l * 100.0).round() / 100.0)
        }
        _ => return Err(mal_ecrite()),
    };
    if !(largeur > 0.0 && hauteur > 0.0) || !x.is_finite() || !y.is_finite() {
        return Err(Echec::Usage(format!(
            "--zone : une largeur et une hauteur positives — reçu « {texte} »"
        )));
    }
    Ok(Rect {
        x,
        y,
        largeur,
        hauteur,
    })
}

fn tamponner(arguments: Arguments) -> Result<Value, Echec> {
    let usage = |m: &str| Echec::Usage(format!("« tamponner » attend {m}"));
    let nom = arguments
        .tampon
        .as_deref()
        .ok_or_else(|| usage("--tampon NOM|IMAGE.png"))?;
    let zone = arguments
        .zone
        .as_deref()
        .ok_or_else(|| usage("--zone X,Y,LARGEUR[,HAUTEUR]"))?;
    let opacite = match arguments.opacite.as_deref() {
        Some(texte) => texte
            .trim()
            .trim_end_matches('%')
            .parse::<u8>()
            .ok()
            .filter(|o| (1..=100).contains(o))
            .ok_or_else(|| {
                Echec::Usage(format!(
                    "--opacite attend un entier de 1 à 100 — reçu « {texte} »"
                ))
            })?,
        None => OPACITE_PLEINE,
    };
    let rotation = match arguments.rotation.as_deref() {
        Some(texte) => texte
            .trim()
            .parse::<f32>()
            .ok()
            .filter(|r| r.is_finite())
            .ok_or_else(|| {
                Echec::Usage(format!(
                    "--rotation attend un angle en degrés — reçu « {texte} »"
                ))
            })?,
        None => 0.0,
    };
    // Le tampon et sa zone d'abord : un appel mal écrit se dit avant de lire un fichier.
    let (dessin, source) = dessin_du_tampon(nom)?;
    let zone = zone_du_tampon(zone, &dessin)?;
    let chemin_document = absolu(&arguments.chemin)?;
    let texte = fs::read_to_string(&chemin_document)
        .map_err(|e| Echec::Refus(format!("{} : {e}", chemin_document.display())))?;
    let mut document = Document::lire(&texte)
        .map_err(|e| Echec::Refus(format!("{} : {e}", chemin_document.display())))?;
    let dossier = chemin_document
        .parent()
        .expect("un chemin absolu a un dossier");

    // Sans --sortie, le document se réécrit : c'est ce qu'on demande. Ailleurs, rien ne
    // s'écrase sans --ecraser ; l'image d'origine, jamais.
    let (sortie, ecraser) = match &arguments.sortie {
        Some(sortie) => (absolu_a_venir(sortie)?, arguments.ecraser),
        None => (chemin_document.clone(), true),
    };
    if let Ok(origine) = absolu(&dossier.join(&document.origine.fichier))
        && meme_fichier(&sortie, &origine)
    {
        return Err(Echec::Refus(format!(
            "{} : le document remplacerait son image d'origine",
            sortie.display()
        )));
    }
    if sortie.parent() != Some(dossier) {
        return Err(Echec::Refus(format!(
            "{} : le document tamponné s'écrit dans le dossier du document donné, {} — il y \
             désigne son image d'origine par le même chemin",
            sortie.display(),
            dossier.display()
        )));
    }
    let tampon = Annotation::Tampon {
        zone,
        dessin,
        opacite,
        rotation,
        ombre: false,
    };
    // Le format admet un tampon qui sort de l'image, comme un rectangle : seule sa partie
    // dans l'image se voit. Des coordonnées fausses ne se voient pas plus ; elles se disent.
    // D'une capture recadrée, on ne voit que ce qui en reste.
    let visible = document.zone_gardee();
    let (l, h) = (visible.largeur, visible.hauteur);
    let (gauche, haut) = (visible.x as f32, visible.y as f32);
    let (droite_visible, bas_visible) = (gauche + l as f32, haut + h as f32);
    let quoi = match document.rognage {
        Some(_) => format!(
            "de ce qui reste de l'image, {},{},{l},{h}",
            visible.x, visible.y
        ),
        None => format!("de l'image, qui fait {l} × {h}"),
    };
    let mut avertissements = Vec::new();
    if let Some(boite) = tampon.boite() {
        let (droite, bas) = (boite.x + boite.largeur, boite.y + boite.hauteur);
        if droite <= gauche || bas <= haut || boite.x >= droite_visible || boite.y >= bas_visible {
            avertissements.push(format!("le tampon tombe hors {quoi} : il ne se verra pas"));
        } else if boite.x < gauche || boite.y < haut || droite > droite_visible || bas > bas_visible
        {
            avertissements.push(format!(
                "le tampon dépasse {quoi} : sa partie dehors ne se verra pas"
            ));
        }
    }
    document.annotations.push(tampon);
    document.valider()?;
    let ecrit = document.ecrire();
    let version = serde_json::from_str::<Value>(&ecrit)?["version"].clone();
    let fichier = en_texte(&sortie)?;
    ecrire(&sortie, ecrit.as_bytes(), ecraser)?;
    let avertissements = signaler(&avertissements);
    Ok(json!({
        "commande": "tamponner",
        "fichier": fichier,
        "tampon": source,
        "zone": { "x": zone.x, "y": zone.y, "largeur": zone.largeur, "hauteur": zone.hauteur },
        "opacite": opacite,
        "rotation": rotation,
        "annotations": document.annotations.len(),
        "version": version,
        "avertissements": avertissements,
    }))
}

fn detourer_image(arguments: Arguments) -> Result<Value, Echec> {
    let sortie = arguments
        .sortie
        .as_deref()
        .ok_or_else(|| Echec::Usage("« detourer » attend --sortie TAMPON.png".into()))?;
    let tolerance = match arguments.tolerance.as_deref() {
        Some(texte) => texte
            .trim()
            .trim_end_matches('%')
            .parse::<u8>()
            .ok()
            .filter(|t| *t <= 100)
            .ok_or_else(|| {
                Echec::Usage(format!(
                    "--tolerance attend un entier de 0 à 100 — reçu « {texte} »"
                ))
            })?,
        None => TOLERANCE_PAR_DEFAUT,
    };
    let zone = arguments.zone.as_deref().map(lire_zone).transpose()?;
    let source = absolu(&arguments.chemin)?;
    let sortie = absolu_a_venir(sortie)?;
    if meme_fichier(&sortie, &source) {
        return Err(Echec::Refus(format!(
            "{} : le tampon remplacerait l'image",
            sortie.display()
        )));
    }
    let lue = decoder_png(&lire(&source)?)
        .map_err(|e| Echec::Refus(format!("{} : {e}", source.display())))?;
    let reglage = Detourage {
        tolerance,
        partout: arguments.partout,
    };
    let zone = zone.map(|z| RectPx {
        x: z.x,
        y: z.y,
        largeur: z.largeur,
        hauteur: z.hauteur,
    });
    let tampon = detourer(&lue.image, zone, reglage)?;
    let png = encoder_png(&tampon)?;
    let (fichier, fichier_source) = (en_texte(&sortie)?, en_texte(&source)?);
    ecrire(&sortie, &png, arguments.ecraser)?;
    let avertissements = signaler(&lue.avertissements);
    Ok(json!({
        "commande": "detourer",
        "fichier": fichier,
        "source": fichier_source,
        "largeur": tampon.largeur(),
        "hauteur": tampon.hauteur(),
        "tolerance": tolerance,
        "partout": arguments.partout,
        "avertissements": avertissements,
    }))
}

/// Les arguments de `mode-operatoire` : chaque `--etape` avec la `--legende` qui la suit.
struct Serie {
    sortie: Option<PathBuf>,
    titre: Option<String>,
    filigrane: Option<PathBuf>,
    etapes: Vec<(PathBuf, Option<String>)>,
}

fn lire_serie(suite: &[String]) -> Result<Serie, Echec> {
    let mut serie = Serie {
        sortie: None,
        titre: None,
        filigrane: None,
        etapes: Vec::new(),
    };
    let mut suite = suite.iter();
    while let Some(argument) = suite.next() {
        let option = argument.as_str();
        let attendu = match option {
            "--sortie" => "un dossier",
            "--titre" => "un titre",
            "--filigrane" => "un chemin",
            "--etape" => "une capture : un document ou une image PNG",
            "--legende" => "un texte",
            option if option.starts_with('-') => {
                return Err(Echec::Usage(format!(
                    "option inconnue pour « mode-operatoire » : {option}"
                )));
            }
            valeur => {
                return Err(Echec::Usage(format!(
                    "« mode-operatoire » prend chaque capture par --etape — reçu « {valeur} »"
                )));
            }
        };
        let valeur = suite
            .next()
            .ok_or_else(|| Echec::Usage(format!("{option} attend {attendu}")))?
            .clone();
        let deux_fois = || Echec::Usage(format!("{option} donné deux fois"));
        match option {
            "--sortie" => {
                if serie.sortie.replace(PathBuf::from(valeur)).is_some() {
                    return Err(deux_fois());
                }
            }
            "--titre" => {
                if serie.titre.replace(valeur).is_some() {
                    return Err(deux_fois());
                }
            }
            "--filigrane" => {
                if serie.filigrane.replace(PathBuf::from(valeur)).is_some() {
                    return Err(deux_fois());
                }
            }
            "--etape" => serie.etapes.push((PathBuf::from(valeur), None)),
            _ => {
                // Une légende sans étape, ou deux pour la même, se donnerait à une autre
                // étape que celle qu'on croit : le décalage ne se verrait qu'à la lecture.
                let Some((etape, legende)) = serie.etapes.last_mut() else {
                    return Err(Echec::Usage(
                        "--legende va à l'--etape qui la précède : il n'y en a pas".into(),
                    ));
                };
                if legende.replace(valeur).is_some() {
                    return Err(Echec::Usage(format!(
                        "deux --legende pour l'étape {}",
                        etape.display()
                    )));
                }
            }
        }
    }
    Ok(serie)
}

/// L'image aplatie d'une étape : son PNG, ses dimensions, et ce qu'en dit le JSON.
struct ImageDEtape {
    png: Vec<u8>,
    largeur: u32,
    hauteur: u32,
    masques: usize,
    avertissements: Vec<String>,
}

/// Rend une étape : un document, aplati sur son image d'origine ; une image, telle quelle.
/// Le filigrane se pose sur l'une comme sur l'autre.
fn image_d_etape(source: &Path, filigrane: Option<&FiligranePret>) -> Result<ImageDEtape, Echec> {
    let refus = |e: &dyn std::fmt::Display| Echec::Refus(format!("{} : {e}", source.display()));
    let dossier = source.parent().expect("un chemin absolu a un dossier");
    if source
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
    {
        let texte = fs::read_to_string(source).map_err(|e| refus(&e))?;
        let document = Document::lire(&texte).map_err(|e| refus(&e))?;
        exiger_illustration_validee(&document)?;
        let origine = absolu(&dossier.join(&document.origine.fichier))?;
        let aplatie =
            aplatir_avec(&document, &lire(&origine)?, filigrane).map_err(|e| refus(&e))?;
        let png = encoder_png(&aplatie.image)?;
        return Ok(ImageDEtape {
            png,
            largeur: aplatie.image.largeur(),
            hauteur: aplatie.image.hauteur(),
            masques: document
                .annotations
                .iter()
                .filter(|a| a.est_un_masque())
                .count(),
            avertissements: aplatie
                .avertissements
                .iter()
                .map(ToString::to_string)
                .collect(),
        });
    }
    // L'image d'origine d'un document est ce que ses masques recouvrent : partie telle
    // quelle, elle montrerait tout ce qu'ils cachent. C'est le document qui se donne.
    let voisin = source.with_extension("json");
    if let Some(document) = fs::read_to_string(&voisin)
        .ok()
        .and_then(|texte| Document::lire(&texte).ok())
        && meme_fichier(&dossier.join(&document.origine.fichier), source)
    {
        return Err(Echec::Refus(format!(
            "{} est l'image d'origine de {}, sous ses annotations et ses masques : donne \
             le document",
            source.display(),
            voisin.display()
        )));
    }
    let octets = lire(source)?;
    let lue = decoder_png(&octets).map_err(|e| refus(&e))?;
    let avertissements = lue.avertissements.iter().map(ToString::to_string).collect();
    let (png, image) = match filigrane {
        Some(pret) => {
            let posee = pret.poser(&lue.image).map_err(|e| refus(&e))?;
            (encoder_png(&posee)?, posee)
        }
        None => (octets, lue.image),
    };
    Ok(ImageDEtape {
        png,
        largeur: image.largeur(),
        hauteur: image.hauteur(),
        masques: 0,
        avertissements,
    })
}

/// Écrit le mode opératoire dans le dossier `dossier`, qui ne doit pas exister : chaque
/// fichier dans un dossier voisin, renommé une fois complet. Un dossier interrompu en route
/// aurait toutes les apparences d'un mode opératoire, une étape en moins.
fn ecrire_le_dossier(dossier: &Path, fichiers: &[(&str, &[u8])]) -> Result<(), Echec> {
    if dossier.exists() {
        return Err(Echec::Refus(format!(
            "{} existe déjà : un mode opératoire s'écrit dans un dossier neuf",
            dossier.display()
        )));
    }
    let nom = dossier
        .file_name()
        .expect("un chemin absolu à venir a un nom")
        .to_string_lossy();
    let provisoire = dossier.with_file_name(format!(".{nom}.ccraft-{}", std::process::id()));
    fs::create_dir(&provisoire).map_err(|e| Echec::Refus(e.to_string()))?;
    let resultat = (|| {
        for (nom, octets) in fichiers {
            disque::ecrire(&provisoire.join(nom), octets)?;
        }
        disque::renommer(&provisoire, dossier)
    })();
    if let Err(e) = resultat {
        let _ = fs::remove_dir_all(&provisoire);
        return Err(Echec::Refus(format!("{} : {e}", dossier.display())));
    }
    Ok(())
}

fn mode_operatoire(serie: Serie) -> Result<Value, Echec> {
    let usage = |m: &str| Echec::Usage(format!("« mode-operatoire » attend {m}"));
    let sortie = serie
        .sortie
        .as_deref()
        .ok_or_else(|| usage("--sortie DOSSIER"))?;
    if serie.etapes.is_empty() {
        return Err(usage("au moins une --etape"));
    }
    let dossier = absolu_a_venir(sortie)?;
    let fichier_dossier = en_texte(&dossier)?;
    if dossier.exists() {
        return Err(Echec::Refus(format!(
            "{} existe déjà : un mode opératoire s'écrit dans un dossier neuf",
            dossier.display()
        )));
    }
    let filigrane = lire_filigrane(serie.filigrane.as_deref())?;

    // Toutes les images se rendent avant d'écrire quoi que ce soit : une étape refusée ne
    // laisse pas un dossier à moitié fait.
    let mut sources = Vec::new();
    let mut images = Vec::new();
    for (etape, _) in &serie.etapes {
        let source = absolu(etape)?;
        images.push(image_d_etape(&source, filigrane.as_ref().map(|(_, p)| p))?);
        sources.push(en_texte(&source)?);
    }
    let legendes: Vec<&str> = serie
        .etapes
        .iter()
        .map(|(_, legende)| legende.as_deref().unwrap_or(""))
        .collect();
    let plan = texte_du_mode_operatoire(serie.titre.as_deref().unwrap_or(""), "Étape", &legendes);
    let mut fichiers: Vec<(&str, &[u8])> = vec![(TEXTE_DU_MODE_OPERATOIRE, plan.texte.as_bytes())];
    fichiers.extend(
        plan.images
            .iter()
            .map(String::as_str)
            .zip(images.iter().map(|i| i.png.as_slice())),
    );
    ecrire_le_dossier(&dossier, &fichiers)?;

    let mut avertissements = Vec::new();
    let etapes: Vec<Value> = images
        .iter()
        .zip(&plan.images)
        .zip(&sources)
        .zip(&legendes)
        .map(|(((image, nom), source), legende)| {
            for a in &image.avertissements {
                avertissements.push(format!("{source} : {a}"));
            }
            json!({
                "image": en_texte(&dossier.join(nom)).unwrap_or_default(),
                "source": source,
                "legende": legende,
                "largeur": image.largeur,
                "hauteur": image.hauteur,
                "sha256": empreinte_sha256(&image.png),
                "masques": image.masques,
            })
        })
        .collect();
    let avertissements = signaler(&avertissements);
    Ok(json!({
        "commande": "mode-operatoire",
        "dossier": fichier_dossier,
        "texte": en_texte(&dossier.join(TEXTE_DU_MODE_OPERATOIRE))?,
        "titre": serie.titre,
        "filigrane": filigrane.as_ref().map(|(chemin, _)| chemin),
        "etapes": etapes,
        "avertissements": avertissements,
    }))
}

/// Un avertissement se dit deux fois : dans le JSON, pour un script, et sur l'erreur
/// standard, pour qui regarde.
fn signaler<A: std::fmt::Display>(avertissements: &[A]) -> Vec<String> {
    avertissements
        .iter()
        .map(|a| {
            eprintln!("ccraft : avertissement : {a}");
            a.to_string()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relatif(cible: &str, depuis: &str) -> String {
        chemin_relatif(Path::new(cible), Path::new(depuis))
            .ok()
            .unwrap()
    }

    #[test]
    fn le_chemin_relatif_descend_et_remonte() {
        assert_eq!(relatif("/a/b/image.png", "/a/b"), "image.png");
        assert_eq!(relatif("/a/b/c/image.png", "/a/b"), "c/image.png");
        assert_eq!(relatif("/a/image.png", "/a/b/c"), "../../image.png");
        assert_eq!(relatif("/a/x/image.png", "/a/b"), "../x/image.png");
        assert_eq!(relatif("/image.png", "/"), "image.png");
    }
}
