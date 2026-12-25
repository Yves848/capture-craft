//! Ce que la mise à jour demande au système — ADR 0026 : lire une adresse et télécharger
//! par le `curl` du système, décompresser par `ditto` ou `tar`, vérifier la signature sous
//! macOS par `codesign` et `spctl`, et remplacer l'installation par renommage.
//!
//! Les outils sont pris à leur place dans le système — `/usr/bin` sous macOS, `System32`
//! sous Windows —, jamais dans le dossier de l'application ni le dossier courant, où un
//! `curl.exe` posé là serait pris le premier. Sous Linux, on suit le `PATH`.
//!
//! **L'installation** est ce qui se remplace : le paquet `.app` sous macOS, l'exécutable
//! ailleurs, et `ccraft` s'il est posé à côté d'eux — comme l'archive les livre. Tout se
//! prépare dans un chantier, `.capture-craft-mise-a-jour`, posé dans le même dossier : les
//! renommages restent sur le même volume, donc d'un seul geste. L'ancienne version y est
//! rangée, puis le chantier s'efface ; sous Windows, l'exécutable qui tourne ne s'efface
//! pas, et le prochain lancement finit le travail ([`Installation::nettoyer`]).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use ccraft_coeur::empreinte_sha256;

use super::{Publication, Systeme, Version, empreinte_attendue};
use crate::disque;
use crate::langue::tr;
use crate::textes;

/// Le chantier d'une mise à jour, à côté de l'installation.
const CHANTIER: &str = ".capture-craft-mise-a-jour";

/// L'application, telle que l'archive la livre et telle qu'on l'installe.
#[cfg(target_os = "macos")]
const APPLICATION: &str = "Capture-Craft.app";
#[cfg(target_os = "windows")]
const APPLICATION: &str = "capture-craft.exe";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const APPLICATION: &str = "capture-craft";
const CCRAFT: &str = if cfg!(target_os = "windows") {
    "ccraft.exe"
} else {
    "ccraft"
};

/// L'identifiant de l'application publiée, celui de son `Info.plist`
/// (`scripts/assembler-app-macos.sh`, genre `publication`). Une nouvelle version ne remplace
/// l'installation que signée sous lui. La version d'essai en porte un autre (ADR 0044).
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
const IDENTIFIANT: &str = "com.yg-devworks.capture-craft";

/// L'équipe de l'identité « Developer ID Application » qui signe les versions publiées
/// (ADR 0015), relevée sur la 0.3.0. Elle n'est pas un secret : toute application signée la
/// montre. Une version signée d'une autre équipe ne remplace pas celle-ci.
#[cfg(target_os = "macos")]
const EQUIPE: &str = "P56474C46Z";

/// L'exigence qu'un exécutable publié satisfait : celle que `codesign` écrit pour une
/// identité Developer ID — un certificat d'Apple, intermédiaire et feuille Developer ID —,
/// réduite à cet identifiant et à cette équipe.
#[cfg(target_os = "macos")]
fn exigence(identifiant: &str) -> String {
    format!(
        r#"=identifier "{identifiant}" and anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] exists and certificate leaf[field.1.2.840.113635.100.6.1.13] exists and certificate leaf[subject.OU] = "{EQUIPE}""#
    )
}

/// Un outil du système, à sa place.
fn outil(nom: &str) -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        let dossier = if nom == "spctl" {
            "/usr/sbin"
        } else {
            "/usr/bin"
        };
        Path::new(dossier).join(nom)
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("SystemRoot")
            .map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from)
            .join("System32")
            .join(format!("{nom}.exe"))
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        PathBuf::from(nom)
    }
}

/// Lance un outil et rend ce qu'il écrit ; son échec rend la dernière ligne qu'il a dite.
fn executer(commande: &mut Command, nom: &str) -> Result<Vec<u8>, String> {
    let m = &tr().mise_a_jour;
    commande
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        // CREATE_NO_WINDOW : pas de console qui s'ouvre et se referme sous les yeux.
        commande.creation_flags(0x0800_0000);
    }
    let sortie = commande.output().map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            (m.outil_introuvable)(nom)
        } else {
            (m.outil_en_echec)(nom, &e.to_string())
        }
    })?;
    if sortie.status.success() {
        return Ok(sortie.stdout);
    }
    let erreur = texte_d_un_outil(&sortie.stderr);
    let detail = erreur
        .lines()
        .map(str::trim)
        .rfind(|l| !l.is_empty())
        .map_or_else(|| sortie.status.to_string(), str::to_owned);
    Err((m.outil_en_echec)(nom, &detail))
}

/// Ce qu'un outil du système a écrit, en texte. Sous Windows, `curl.exe` et `tar.exe`
/// écrivent dans la page de code ANSI du système — 1252 en français —, où « révocation »
/// n'est pas de l'UTF-8 : lu comme tel, il devenait « r�vocation » (issue #51). L'UTF-8
/// valide passe d'abord, tel quel : les autres systèmes, et un Windows réglé en UTF-8.
fn texte_d_un_outil(octets: &[u8]) -> String {
    match std::str::from_utf8(octets) {
        Ok(texte) => texte.to_owned(),
        Err(_) => page_ansi(octets).unwrap_or_else(|| String::from_utf8_lossy(octets).into_owned()),
    }
}

/// Des octets dans la page de code ANSI du système, en texte.
#[cfg(target_os = "windows")]
fn page_ansi(octets: &[u8]) -> Option<String> {
    depuis_la_page(windows::Win32::Globalization::CP_ACP, octets)
}

#[cfg(not(target_os = "windows"))]
fn page_ansi(_octets: &[u8]) -> Option<String> {
    None
}

/// Des octets dans la page de code `page`, en texte ; `None` s'ils n'en sont pas.
#[cfg(target_os = "windows")]
fn depuis_la_page(page: u32, octets: &[u8]) -> Option<String> {
    use windows::Win32::Globalization::{MB_ERR_INVALID_CHARS, MultiByteToWideChar};
    // Une première fois pour la place à prévoir, une seconde pour le texte.
    let longueur = unsafe { MultiByteToWideChar(page, MB_ERR_INVALID_CHARS, octets, None) };
    let mut large = vec![0u16; usize::try_from(longueur).ok().filter(|&n| n > 0)?];
    let ecrits =
        unsafe { MultiByteToWideChar(page, MB_ERR_INVALID_CHARS, octets, Some(&mut large)) };
    large.truncate(usize::try_from(ecrits).ok().filter(|&n| n > 0)?);
    String::from_utf16(&large).ok()
}

/// `curl`, réglé pour ne jamais attendre sans fin : une connexion qui ne s'établit pas, un
/// transfert qui se traîne. D'une adresse `https`, il ne suit que des redirections `https`.
///
/// Sous Windows, il vérifie la révocation du certificat du serveur au mieux. Schannel la
/// vérifie, et refuse la connexion entière s'il ne peut pas la lire. Or le certificat du
/// GitLab, de Let's Encrypt, ne la publie que dans une liste en HTTP, qu'un réseau
/// d'entreprise ne laisse pas toujours passer : la mise à jour y échouait à chaque essai,
/// quand le navigateur téléchargeait l'archive sans peine (issue #51). Au mieux, un
/// certificat connu révoqué reste refusé ; seule une liste injoignable est passée.
fn curl(adresse: &str) -> Command {
    let mut commande = Command::new(outil("curl"));
    commande.args([
        "--silent",
        "--show-error",
        "--fail",
        "--location",
        "--connect-timeout",
        "20",
        "--speed-limit",
        "1024",
        "--speed-time",
        "60",
    ]);
    if adresse.starts_with("https://") {
        commande.args(["--proto", "=https", "--proto-redir", "=https"]);
    }
    if cfg!(target_os = "windows") {
        commande.arg("--ssl-revoke-best-effort");
    }
    commande
        .arg("--user-agent")
        .arg(format!("Capture-Craft/{}", env!("CARGO_PKG_VERSION")));
    commande
}

/// Le texte d'une adresse : la release, les empreintes. Un mégaoctet au plus.
pub fn lire(adresse: &str) -> Result<String, String> {
    let octets = executer(
        curl(adresse)
            .args(["--max-time", "60", "--max-filesize", "1048576"])
            .arg(adresse),
        "curl",
    )?;
    String::from_utf8(octets).map_err(|e| (tr().mise_a_jour.release_illisible)(&e.to_string()))
}

/// Télécharge une archive : 256 Mio au plus, une demi-heure au plus.
fn telecharger(adresse: &str, fichier: &Path) -> Result<(), String> {
    executer(
        curl(adresse)
            .args([
                "--max-time",
                "1800",
                "--max-filesize",
                "268435456",
                "--output",
            ])
            .arg(fichier)
            .arg(adresse),
        "curl",
    )
    .map(drop)
}

/// Décompresse l'archive dans un dossier. `ditto` garde les signatures et les attributs du
/// paquet macOS ; le `tar` de Windows 11 lit le zip.
fn extraire(archive: &Path, dans: &Path) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    let resultat = executer(
        Command::new(outil("ditto"))
            .args(["-x", "-k"])
            .arg(archive)
            .arg(dans),
        "ditto",
    );
    #[cfg(not(target_os = "macos"))]
    let resultat = {
        let mut tar = Command::new(outil("tar"));
        tar.arg("-x");
        if archive.extension().is_some_and(|e| e == "gz") {
            tar.arg("-z");
        }
        executer(tar.arg("-f").arg(archive).arg("-C").arg(dans), "tar")
    };
    resultat.map(drop)
}

/// Sous macOS, la nouvelle version n'entre que signée par l'équipe d'Yves, acceptée par
/// Gatekeeper, de la version annoncée, et pour ce système. Ailleurs, rien ne prouve
/// l'auteur : l'empreinte a été vérifiée, c'est tout ce qu'on sait faire (ADR 0026).
#[cfg(target_os = "macos")]
fn verifier(application: &Path, ccraft: Option<&Path>, version: Version) -> Result<(), String> {
    let m = &tr().mise_a_jour;
    let signature = |chemin: &Path, identifiant: &str| {
        executer(
            Command::new(outil("codesign"))
                .args(["--verify", "--deep", "--strict", "-R"])
                .arg(exigence(identifiant))
                .arg(chemin),
            "codesign",
        )
        .map_err(|e| (m.signature_refusee)(&e))
    };
    signature(application, IDENTIFIANT)?;
    if let Some(ccraft) = ccraft {
        signature(ccraft, "com.yg-devworks.ccraft")?;
    }
    executer(
        Command::new(outil("spctl"))
            .args(["--assess", "--type", "execute"])
            .arg(application),
        "spctl",
    )
    .map_err(|e| (m.gatekeeper_refuse)(&e))?;

    let liste = application.join("Contents").join("Info.plist");
    let cle = |cle: &str| -> Result<String, String> {
        executer(
            Command::new(outil("plutil"))
                .args(["-extract", cle, "raw", "-o", "-"])
                .arg(&liste),
            "plutil",
        )
        .map(|o| String::from_utf8_lossy(&o).trim().to_owned())
    };
    let lue = cle("CFBundleShortVersionString")?;
    if Version::lire(&lue) != Some(version) {
        return Err((m.version_inattendue)(&lue, &version.to_string()));
    }
    let minimum = cle("LSMinimumSystemVersion")?;
    let systeme = executer(
        Command::new(outil("sw_vers")).arg("-productVersion"),
        "sw_vers",
    )
    .map(|o| String::from_utf8_lossy(&o).trim().to_owned())?;
    if plus_recente(&minimum, &systeme) {
        return Err((m.systeme_trop_ancien)(
            &version.to_string(),
            &minimum,
            &systeme,
        ));
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn verifier(_application: &Path, _ccraft: Option<&Path>, _version: Version) -> Result<(), String> {
    Ok(())
}

/// `a` est-elle une version de macOS plus récente que `b` ? `14.0` et `14` se valent. Une
/// version illisible ne bloque rien : la vérification ne doit pas inventer un refus.
#[cfg_attr(not(any(target_os = "macos", test)), allow(dead_code))]
fn plus_recente(a: &str, b: &str) -> bool {
    let lire = |v: &str| -> Option<Vec<u32>> { v.split('.').map(|p| p.parse().ok()).collect() };
    match (lire(a), lire(b)) {
        (Some(mut a), Some(mut b)) => {
            let n = a.len().max(b.len());
            a.resize(n, 0);
            b.resize(n, 0);
            a > b
        }
        _ => false,
    }
}

/// Remplace chaque cible par sa nouvelle version, en rangeant l'ancienne dans `cote`. Tout
/// ou rien : un renommage qui échoue remet en place ce qui avait été remplacé avant lui.
fn remplacer(paires: &[(PathBuf, PathBuf)], cote: &Path) -> Result<(), String> {
    let m = &tr().mise_a_jour;
    fs::create_dir_all(cote).map_err(|e| textes::deux_points(cote.display(), e))?;
    let mut faites: Vec<(&Path, PathBuf)> = Vec::new();
    for (rang, (cible, nouvelle)) in paires.iter().enumerate() {
        let ancienne = cote.join(format!("ancienne-{rang}"));
        let resultat = disque::renommer(cible, &ancienne).and_then(|()| {
            disque::renommer(nouvelle, cible).inspect_err(|_| {
                let _ = disque::renommer(&ancienne, cible);
            })
        });
        if let Err(e) = resultat {
            for (rang, (cible, ancienne)) in faites.iter().enumerate().rev() {
                let _ = disque::renommer(cible, &cote.join(format!("refusee-{rang}")));
                let _ = disque::renommer(ancienne, cible);
            }
            return Err((m.pas_remplacee)(
                &cible.display().to_string(),
                &e.to_string(),
            ));
        }
        faites.push((cible, ancienne));
    }
    Ok(())
}

/// Ce qui se remplace, et où.
#[derive(Clone, Debug)]
pub struct Installation {
    /// Le paquet `.app` sous macOS, l'exécutable ailleurs.
    application: PathBuf,
    /// Le dossier qui le contient : celui du chantier, et de `ccraft`.
    dossier: PathBuf,
}

impl Installation {
    /// L'installation de ce processus.
    pub fn du_processus() -> Result<Installation, String> {
        let m = &tr().mise_a_jour;
        let executable =
            std::env::current_exe().map_err(|e| (m.emplacement_inconnu)(&e.to_string()))?;
        // Sous Windows, la forme canonique serait `\\?\C:\…`, qu'on ne montre pas.
        #[cfg(target_os = "macos")]
        let executable = executable
            .canonicalize()
            .map_err(|e| (m.emplacement_inconnu)(&e.to_string()))?;
        Installation::de_l_executable(&executable)
    }

    fn de_l_executable(executable: &Path) -> Result<Installation, String> {
        let m = &tr().mise_a_jour;
        #[cfg(target_os = "macos")]
        let application = {
            // Une application jamais déplacée depuis son téléchargement tourne d'une copie en
            // lecture seule : la remplacer ne remplacerait rien de ce qui se relance.
            if executable.to_string_lossy().contains("/AppTranslocation/") {
                return Err(m.translocation.into());
            }
            executable
                .ancestors()
                .skip(1)
                .find(|p| p.extension().is_some_and(|e| e == "app"))
                .ok_or_else(|| m.hors_paquet.to_owned())?
                .to_path_buf()
        };
        #[cfg(not(target_os = "macos"))]
        let application = executable.to_path_buf();
        let dossier = application
            .parent()
            .ok_or_else(|| (m.emplacement_inconnu)(&application.display().to_string()))?
            .to_path_buf();
        Ok(Installation {
            application,
            dossier,
        })
    }

    /// Efface le chantier qu'une mise à jour a laissé : sous Windows, l'ancienne version, qui
    /// tournait encore ; ailleurs, une mise à jour interrompue.
    pub fn nettoyer(&self) {
        let _ = fs::remove_dir_all(self.dossier.join(CHANTIER));
    }

    /// Télécharge, vérifie et installe cette version. Le chantier s'efface ensuite, qu'elle
    /// ait réussi ou non : un échec laisse l'installation telle qu'elle était.
    pub fn installer(&self, publication: &Publication) -> Result<(), String> {
        let m = &tr().mise_a_jour;
        let chantier = self.dossier.join(CHANTIER);
        self.nettoyer();
        // Avant de rien télécharger : un dossier où l'on n'écrit pas se dit tout de suite.
        fs::create_dir(&chantier)
            .map_err(|e| (m.dossier_ferme)(&self.dossier.display().to_string(), &e.to_string()))?;
        let resultat = self.installer_dans(publication, &chantier);
        self.nettoyer();
        resultat
    }

    fn installer_dans(&self, publication: &Publication, chantier: &Path) -> Result<(), String> {
        let m = &tr().mise_a_jour;
        let archive = chantier.join(&publication.nom);
        telecharger(&publication.archive, &archive)?;
        let attendue = empreinte_attendue(&lire(&publication.empreintes)?, &publication.nom)?;
        let octets = fs::read(&archive).map_err(|e| textes::deux_points(archive.display(), e))?;
        if empreinte_sha256(&octets) != attendue {
            return Err((m.empreinte_fausse)(&publication.nom));
        }
        drop(octets);

        let deballee = chantier.join("nouvelle");
        fs::create_dir(&deballee).map_err(|e| textes::deux_points(deballee.display(), e))?;
        extraire(&archive, &deballee)?;
        let racine = deballee.join(&publication.dossier);
        let present = |nom: &str| -> Result<PathBuf, String> {
            let chemin = racine.join(nom);
            chemin
                .exists()
                .then_some(chemin)
                .ok_or_else(|| (m.archive_incomplete)(&format!("{}/{nom}", publication.dossier)))
        };
        let application = present(APPLICATION)?;
        let mut paires = vec![(self.application.clone(), application.clone())];
        // `ccraft` suit l'application quand il est posé à côté d'elle, comme l'archive les
        // livre ; ailleurs, on ne sait pas qu'il existe.
        let ccraft = self.dossier.join(CCRAFT);
        let nouveau_ccraft = if ccraft.is_file() {
            let nouveau = present(CCRAFT)?;
            paires.push((ccraft, nouveau.clone()));
            Some(nouveau)
        } else {
            None
        };
        verifier(&application, nouveau_ccraft.as_deref(), publication.version)?;
        remplacer(&paires, &chantier.join("ancienne"))
    }

    /// Lance la nouvelle version, en lui disant d'attendre que celle-ci ait fini : le
    /// raccourci global et l'icône ne se prennent qu'une fois rendus.
    pub fn relancer(&self) -> Result<(), String> {
        let m = &tr().mise_a_jour;
        let mut commande = self.commande_de_relance();
        #[cfg(target_os = "macos")]
        let lancee = executer(&mut commande, "open").map(drop);
        #[cfg(not(target_os = "macos"))]
        let lancee = commande.spawn().map(drop).map_err(|e| e.to_string());
        lancee.map_err(|e| (m.pas_relancee)(&e))
    }

    fn commande_de_relance(&self) -> Command {
        let attendre = std::process::id().to_string();
        #[allow(unused_mut)]
        let mut commande = commande_de_relance(
            &self.application,
            &[(super::VARIABLE_ATTENDRE, &attendre)],
            &[],
        );
        // La version simulée d'un essai ne passe pas à la version relancée : elle se
        // croirait encore ancienne, et reprendrait celle qu'elle vient d'installer.
        #[cfg(not(target_os = "macos"))]
        commande.env_remove(super::VARIABLE_VERSION);
        commande
    }
}

/// Ce qui se relance de ce processus : le paquet `.app` qui le contient sous macOS, ou
/// l'exécutable. À la différence d'une mise à jour, une copie en lecture seule convient.
pub fn application_a_relancer() -> std::io::Result<PathBuf> {
    let executable = std::env::current_exe()?;
    #[cfg(target_os = "macos")]
    if let Some(paquet) = executable
        .ancestors()
        .skip(1)
        .find(|p| p.extension().is_some_and(|e| e == "app"))
    {
        return Ok(paquet.to_path_buf());
    }
    Ok(executable)
}

/// Une nouvelle instance de l'application, avec ces variables et ces arguments.
pub fn commande_de_relance(
    application: &Path,
    variables: &[(&str, &str)],
    arguments: &[&str],
) -> Command {
    #[cfg(target_os = "macos")]
    if application.extension().is_some_and(|e| e == "app") {
        // `open -n` : une nouvelle instance, et pas l'activation de celle qui tourne.
        // L'application ouverte ne reçoit que l'environnement donné par `--env`.
        let mut commande = Command::new(outil("open"));
        commande.arg("-n");
        for (nom, valeur) in variables {
            commande.arg("--env").arg(format!("{nom}={valeur}"));
        }
        commande.arg(application);
        if !arguments.is_empty() {
            commande.arg("--args").args(arguments);
        }
        return commande;
    }
    let mut commande = Command::new(application);
    commande
        .envs(variables.iter().copied())
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    commande
}

/// Le système réel.
pub struct Reel {
    pub installation: Result<Installation, String>,
}

impl Systeme for Reel {
    fn lire(&self, adresse: &str) -> Result<String, String> {
        lire(adresse)
    }

    fn installer(&self, publication: &Publication) -> Result<(), String> {
        self.installation
            .as_ref()
            .map_err(Clone::clone)?
            .installer(publication)
    }
}

/// Attend la fin du processus `pid` — la version qui vient de relancer celle-ci —, vingt
/// secondes au plus.
pub fn attendre_la_fin(pid: u32) {
    const DELAI: Duration = Duration::from_secs(20);
    #[cfg(unix)]
    {
        let limite = Instant::now() + DELAI;
        let Ok(pid) = libc::pid_t::try_from(pid) else {
            return;
        };
        // SAFETY: le signal 0 n'envoie rien ; il dit seulement si le processus existe.
        while Instant::now() < limite && unsafe { libc::kill(pid, 0) } == 0 {
            std::thread::sleep(Duration::from_millis(100));
        }
    }
    #[cfg(windows)]
    {
        use windows::Win32::Foundation::CloseHandle;
        use windows::Win32::System::Threading::{
            OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject,
        };
        // SAFETY: le descripteur ouvert ici est fermé ici.
        unsafe {
            if let Ok(processus) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
                let _ = WaitForSingleObject(processus, DELAI.as_millis() as u32);
                let _ = CloseHandle(processus);
            }
        }
        let _ = Instant::now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dossier(nom: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "capture-craft-mise-a-jour-{}-{nom}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// L'`Info.plist` que `scripts/assembler-app-macos.sh` écrit pour ce genre.
    #[cfg(unix)]
    fn info_plist(genre: &str) -> String {
        let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let d = dossier(&format!("assembler-{genre}"));
        let executable = d.join("capture-craft");
        fs::write(&executable, b"").unwrap();
        let app = d.join("Capture-Craft.app");
        let sortie = Command::new("sh")
            .arg(racine.join("scripts/assembler-app-macos.sh"))
            .args([executable.as_path(), app.as_path()])
            .args(["1.2.3", "abc1234", genre])
            .output()
            .unwrap();
        assert!(
            sortie.status.success(),
            "{genre} : {}",
            String::from_utf8_lossy(&sortie.stderr)
        );
        let plist = fs::read_to_string(app.join("Contents/Info.plist")).unwrap();
        let _ = fs::remove_dir_all(&d);
        plist
    }

    fn cle<'a>(plist: &'a str, nom: &str) -> &'a str {
        let ouverture = format!("<key>{nom}</key><string>");
        let debut = plist
            .find(&ouverture)
            .unwrap_or_else(|| panic!("{nom} absent"))
            + ouverture.len();
        &plist[debut..debut + plist[debut..].find("</string>").unwrap()]
    }

    /// La garde d'ADR 0044. La version publiée porte l'identifiant sous lequel la mise à jour
    /// accepte de remplacer une installation : changé, plus aucune installation ne se
    /// mettrait à jour. La version d'essai en porte un autre, et son nom : sous le même
    /// identifiant que l'application installée sur le même Mac, macOS ne garderait qu'une
    /// autorisation d'enregistrer l'écran pour les deux, et l'accorder à l'une la retirerait
    /// à l'autre. Un genre inconnu est refusé.
    #[cfg(unix)]
    #[test]
    fn la_version_d_essai_n_a_pas_l_identifiant_publie() {
        let publiee = info_plist("publication");
        assert_eq!(cle(&publiee, "CFBundleIdentifier"), IDENTIFIANT);
        assert_eq!(cle(&publiee, "CFBundleName"), "Capture-Craft");
        let essai = info_plist("essai");
        for app in [&publiee, &essai] {
            assert_eq!(
                cle(app, "NSHumanReadableCopyright"),
                concat!("© 2026 ", env!("CARGO_PKG_AUTHORS"))
            );
        }
        assert_eq!(
            cle(&essai, "CFBundleIdentifier"),
            "com.yg-devworks.capture-craft.essai"
        );
        assert_eq!(cle(&essai, "CFBundleName"), "Capture-Craft essai");
        assert_eq!(cle(&essai, "CFBundleDisplayName"), "Capture-Craft essai");
        assert_eq!(cle(&essai, "CFBundleVersion"), "abc1234");

        // Tout est là pour assembler, sauf un genre connu : seul lui peut faire refuser.
        let d = dossier("assembler-inconnu");
        fs::write(d.join("x"), b"").unwrap();
        let refus = Command::new("sh")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("../scripts/assembler-app-macos.sh"))
            .args([d.join("x").as_path(), d.join("X.app").as_path()])
            .args(["1.2.3", "abc1234", "beta"])
            .output()
            .unwrap();
        assert!(!refus.status.success(), "le genre « beta » est accepté");
        assert!(String::from_utf8_lossy(&refus.stderr).contains("genre inconnu"));
        assert!(!d.join("X.app").exists());
        let _ = fs::remove_dir_all(&d);
    }

    /// L'UTF-8 valide se lit tel quel, avant toute page de code : lu en 1252, « révocation »
    /// deviendrait « rÃ©vocation ».
    #[test]
    fn texte_d_un_outil_lit_l_utf8_tel_quel() {
        let texte = "La fonction de révocation n’a pas pu vérifier";
        assert_eq!(texte_d_un_outil(texte.as_bytes()), texte);
    }

    /// Le message de `curl.exe` d'un Windows français, en 1252 (issue #51). Dans une page
    /// ANSI d'un seul octet, celle des Windows européens, il se lit sans caractère perdu.
    #[cfg(target_os = "windows")]
    #[test]
    fn texte_d_un_outil_lit_la_page_ansi_de_windows() {
        let octets = b"La fonction de r\xe9vocation n\x92a pas pu v\xe9rifier la r\xe9vocation";
        assert_eq!(
            depuis_la_page(1252, octets).as_deref(),
            Some("La fonction de révocation n’a pas pu vérifier la révocation")
        );
        assert!(!texte_d_un_outil(octets).contains('\u{FFFD}'));
    }

    #[test]
    fn plus_recente_compare_des_versions_de_macos() {
        assert!(plus_recente("15.0", "14.6.1"));
        assert!(!plus_recente("14.0", "27.0.1"));
        assert!(!plus_recente("14.0", "14"));
        assert!(plus_recente("14.0.1", "14"));
        assert!(!plus_recente("illisible", "14.0"));
    }

    /// Les deux remplacés, ou aucun : le second qui échoue remet le premier en place.
    #[test]
    fn remplacer_est_tout_ou_rien() {
        let d = dossier("remplacer");
        let (app, ccraft) = (d.join("app"), d.join("ccraft"));
        fs::write(&app, "ancienne application").unwrap();
        fs::write(&ccraft, "ancien ccraft").unwrap();
        let nouvelle = d.join("nouvelle");
        fs::create_dir(&nouvelle).unwrap();
        fs::write(nouvelle.join("app"), "nouvelle application").unwrap();
        // Le nouveau ccraft manque : son renommage échouera.
        let paires = [
            (app.clone(), nouvelle.join("app")),
            (ccraft.clone(), nouvelle.join("ccraft")),
        ];
        let erreur = remplacer(&paires, &d.join("cote")).unwrap_err();
        assert!(erreur.contains("ccraft"), "{erreur}");
        assert_eq!(fs::read_to_string(&app).unwrap(), "ancienne application");
        assert_eq!(fs::read_to_string(&ccraft).unwrap(), "ancien ccraft");

        // La nouvelle application, remise en place puis écartée, est rangée de côté.
        assert_eq!(
            fs::read_to_string(d.join("cote").join("refusee-0")).unwrap(),
            "nouvelle application"
        );

        fs::write(nouvelle.join("app"), "nouvelle application").unwrap();
        fs::write(nouvelle.join("ccraft"), "nouveau ccraft").unwrap();
        remplacer(&paires, &d.join("cote-2")).unwrap();
        assert_eq!(fs::read_to_string(&app).unwrap(), "nouvelle application");
        assert_eq!(fs::read_to_string(&ccraft).unwrap(), "nouveau ccraft");
        assert_eq!(
            fs::read_to_string(d.join("cote-2").join("ancienne-0")).unwrap(),
            "ancienne application"
        );
        let _ = fs::remove_dir_all(&d);
    }

    /// La version relancée sait quel processus attendre — celui-ci —, et ne garde pas la
    /// version simulée d'un essai.
    #[test]
    fn la_version_relancee_attend_celle_ci() {
        // Sous macOS, une installation est toujours un paquet.
        let application = if cfg!(target_os = "macos") {
            "/essai/Capture-Craft.app"
        } else {
            "/essai/capture-craft"
        };
        let installation = Installation {
            application: PathBuf::from(application),
            dossier: PathBuf::from("/essai"),
        };
        let commande = installation.commande_de_relance();
        let pid = std::process::id().to_string();
        if cfg!(target_os = "macos") {
            let arguments: Vec<_> = commande.get_args().collect();
            let attendue = format!("{}={pid}", super::super::VARIABLE_ATTENDRE);
            assert_eq!(arguments, ["-n", "--env", attendue.as_str(), application]);
        } else {
            assert_eq!(commande.get_program(), application);
            let environnement: Vec<_> = commande.get_envs().collect();
            assert!(environnement.contains(&(
                std::ffi::OsStr::new(super::super::VARIABLE_ATTENDRE),
                Some(std::ffi::OsStr::new(&pid))
            )));
            assert!(
                environnement
                    .contains(&(std::ffi::OsStr::new(super::super::VARIABLE_VERSION), None))
            );
        }
    }

    /// La version relancée attend la fin de l'ancienne, et pas plus.
    #[cfg(unix)]
    #[test]
    fn attendre_la_fin_attend_la_fin() {
        let mut enfant = Command::new("sleep").arg("1").spawn().unwrap();
        let pid = enfant.id();
        // Le processus fini est relevé aussitôt : sinon, zombie, il paraîtrait vivre encore.
        let releve = std::thread::spawn(move || enfant.wait());
        let debut = Instant::now();
        attendre_la_fin(pid);
        let attendu = debut.elapsed();
        releve.join().unwrap().unwrap();
        assert!(attendu >= Duration::from_millis(800), "{attendu:?}");
        assert!(attendu < Duration::from_secs(10), "{attendu:?}");
    }

    /// Le paquet `.app` qui contient l'exécutable, et pas une copie en lecture seule.
    #[cfg(target_os = "macos")]
    #[test]
    fn sous_macos_l_installation_est_le_paquet() {
        let i = Installation::de_l_executable(Path::new(
            "/Applications/Capture-Craft.app/Contents/MacOS/capture-craft",
        ))
        .unwrap();
        assert_eq!(i.application, Path::new("/Applications/Capture-Craft.app"));
        assert_eq!(i.dossier, Path::new("/Applications"));
        assert!(
            Installation::de_l_executable(Path::new(
                "/private/var/folders/x/T/AppTranslocation/1234/d/Capture-Craft.app/Contents/MacOS/capture-craft"
            ))
            .is_err()
        );
        assert!(
            Installation::de_l_executable(Path::new("/Users/yves/target/debug/capture-craft"))
                .is_err()
        );
    }

    /// Sur un Mac, la dernière release publiée : sa vraie archive, la vraie exigence de
    /// signature, le vrai Gatekeeper. Demande le réseau, d'où `ignore` :
    /// `cargo test -p ccraft-app -- --ignored release_publiee`.
    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "réseau : la dernière release publiée"]
    fn sous_macos_la_release_publiee_s_installe_et_un_paquet_retouche_est_refuse() {
        use super::super::{ARCHIVE, RELEASE, lire_la_release};
        let d = dossier("release_publiee");
        let applications = d.join("Applications");
        let paquet = applications.join(APPLICATION);
        fs::create_dir_all(paquet.join("Contents")).unwrap();
        fs::write(paquet.join("Contents").join("ancienne"), "").unwrap();
        fs::write(applications.join(CCRAFT), "ancien ccraft").unwrap();
        let installation =
            Installation::de_l_executable(&paquet.join("Contents/MacOS/capture-craft")).unwrap();
        let publication =
            lire_la_release(&lire(RELEASE).unwrap(), RELEASE, ARCHIVE.unwrap()).unwrap();

        installation.installer(&publication).unwrap();
        assert!(!paquet.join("Contents").join("ancienne").exists());
        assert_ne!(
            fs::read(applications.join(CCRAFT)).unwrap(),
            b"ancien ccraft"
        );
        assert!(!applications.join(CHANTIER).exists());
        verifier(
            &paquet,
            Some(&applications.join(CCRAFT)),
            publication.version,
        )
        .unwrap();

        // Une autre version que celle annoncée : refusée.
        let Version(a, b, c) = publication.version;
        let erreur = verifier(&paquet, None, Version(a, b, c + 1)).unwrap_err();
        assert!(
            erreur.contains(&publication.version.to_string()),
            "{erreur}"
        );
        // Un paquet retouché : sa signature ne tient plus.
        fs::write(
            paquet.join("Contents/Resources/capture-craft.icns"),
            b"retouche",
        )
        .unwrap();
        let erreur = verifier(&paquet, None, publication.version).unwrap_err();
        assert!(erreur.contains("codesign"), "{erreur}");
        // Un ccraft qui n'est pas celui de l'équipe : refusé aussi.
        let erreur = verifier(&paquet, Some(Path::new("/bin/ls")), publication.version);
        assert!(erreur.is_err());
        let _ = fs::remove_dir_all(&d);
    }

    /// Le parcours entier, sous Linux, avec le `curl` et le `tar` du système et un serveur
    /// d'essai : la release, l'archive, ses empreintes, et l'installation remplacée — ou
    /// laissée telle quelle quand l'archive ne correspond pas à son empreinte.
    #[cfg(target_os = "linux")]
    mod parcours {
        use super::super::super::{ARCHIVE, Version, lire_la_release};
        use super::*;
        use std::io::{BufRead, BufReader, Write};
        use std::net::TcpListener;

        /// Sert ces fichiers, chacun à son chemin, jusqu'à la fin de l'essai.
        fn servir(ecoute: TcpListener, fichiers: Vec<(String, Vec<u8>)>) {
            std::thread::spawn(move || {
                for flux in ecoute.incoming() {
                    let Ok(mut flux) = flux else { continue };
                    let mut lecteur = BufReader::new(flux.try_clone().unwrap());
                    let mut ligne = String::new();
                    if lecteur.read_line(&mut ligne).is_err() {
                        continue;
                    }
                    // Les en-têtes, jusqu'à la ligne vide.
                    loop {
                        let mut entete = String::new();
                        if lecteur.read_line(&mut entete).unwrap_or(0) <= 2 {
                            break;
                        }
                    }
                    let chemin = ligne.split_whitespace().nth(1).unwrap_or("").to_owned();
                    let corps = fichiers.iter().find(|(c, _)| *c == chemin).map(|(_, c)| c);
                    let _ = match corps {
                        Some(corps) => write!(
                            flux,
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            corps.len()
                        )
                        .and_then(|()| flux.write_all(corps)),
                        None => flux.write_all(
                            b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                        ),
                    };
                }
            });
        }

        /// Une installation de la 0.4.0, l'archive d'une 0.5.0, et le serveur qui la publie.
        /// `fausse` donne à l'archive l'empreinte d'autre chose. Rend l'installation,
        /// l'adresse de la release et le dossier installé.
        fn preparer(nom: &str, fausse: bool) -> (Installation, String, PathBuf) {
            let d = dossier(nom);
            let installee = d.join("installee");
            fs::create_dir(&installee).unwrap();
            fs::write(installee.join(APPLICATION), "application 0.4.0").unwrap();
            fs::write(installee.join(CCRAFT), "ccraft 0.4.0").unwrap();

            let (systeme, extension) = ARCHIVE.unwrap();
            let paquet = format!("capture-craft-0.5.0-{systeme}");
            let contenu = d.join("paquet").join(&paquet);
            fs::create_dir_all(&contenu).unwrap();
            fs::write(contenu.join(APPLICATION), "application 0.5.0").unwrap();
            fs::write(contenu.join(CCRAFT), "ccraft 0.5.0").unwrap();
            let nom_archive = format!("{paquet}.{extension}");
            let archive = d.join(&nom_archive);
            let fait = Command::new("tar")
                .arg("-czf")
                .arg(&archive)
                .arg("-C")
                .arg(d.join("paquet"))
                .arg(&paquet)
                .status()
                .unwrap();
            assert!(fait.success());
            let octets = fs::read(&archive).unwrap();
            let empreinte = empreinte_sha256(if fausse { b"autre chose" } else { &octets });
            let sommes = format!("{empreinte}  {nom_archive}\n");

            let ecoute = TcpListener::bind("127.0.0.1:0").unwrap();
            let base = format!("http://{}", ecoute.local_addr().unwrap());
            let release = serde_json::json!({
                "tag_name": "v0.5.0",
                "assets": { "links": [
                    { "url": format!("{base}/paquets/0.5.0/{nom_archive}") },
                    { "url": format!("{base}/paquets/0.5.0/SHA256SUMS") },
                ]},
            })
            .to_string();
            servir(
                ecoute,
                vec![
                    ("/release".into(), release.into_bytes()),
                    (format!("/paquets/0.5.0/{nom_archive}"), octets),
                    ("/paquets/0.5.0/SHA256SUMS".into(), sommes.into_bytes()),
                ],
            );
            let installation = Installation {
                application: installee.join(APPLICATION),
                dossier: installee.clone(),
            };
            (installation, format!("{base}/release"), installee)
        }

        #[test]
        fn une_version_publiee_remplace_l_installation_et_ccraft() {
            let (installation, adresse, installee) = preparer("parcours", false);
            let json = lire(&adresse).unwrap();
            let publication = lire_la_release(&json, &adresse, ARCHIVE.unwrap()).unwrap();
            assert_eq!(publication.version, Version(0, 5, 0));
            installation.installer(&publication).unwrap();
            assert_eq!(
                fs::read_to_string(installee.join(APPLICATION)).unwrap(),
                "application 0.5.0"
            );
            assert_eq!(
                fs::read_to_string(installee.join(CCRAFT)).unwrap(),
                "ccraft 0.5.0"
            );
            assert!(!installee.join(CHANTIER).exists(), "le chantier s'efface");
        }

        #[test]
        fn une_archive_qui_ne_correspond_pas_a_son_empreinte_n_installe_rien() {
            let (installation, adresse, installee) = preparer("empreinte", true);
            let publication =
                lire_la_release(&lire(&adresse).unwrap(), &adresse, ARCHIVE.unwrap()).unwrap();
            let erreur = installation.installer(&publication).unwrap_err();
            assert!(erreur.contains(&publication.nom), "{erreur}");
            assert_eq!(
                fs::read_to_string(installee.join(APPLICATION)).unwrap(),
                "application 0.4.0"
            );
            assert_eq!(
                fs::read_to_string(installee.join(CCRAFT)).unwrap(),
                "ccraft 0.4.0"
            );
            assert!(!installee.join(CHANTIER).exists());
        }

        /// Un serveur qui ne répond pas : l'échec de `curl`, dit tel quel.
        #[test]
        fn un_serveur_muet_est_un_echec_dit() {
            let ecoute = TcpListener::bind("127.0.0.1:0").unwrap();
            let adresse = format!("http://{}/release", ecoute.local_addr().unwrap());
            drop(ecoute);
            let erreur = lire(&adresse).unwrap_err();
            assert!(erreur.starts_with("curl"), "{erreur}");
        }
    }
}
