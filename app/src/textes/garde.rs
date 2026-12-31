//! La garde des textes : aucune phrase de l'interface ne s'écrit hors des catalogues.
//!
//! Une phrase restée en dur dans le code ne casse rien : elle reste en français dans
//! l'interface anglaise, et personne ne le voit avant qu'un utilisateur la lise. Cet essai
//! relit les sources de l'application, en relève les chaînes littérales — hors commentaires,
//! hors essais, hors messages de panique — et refuse celles qui ressemblent à du texte : des
//! lettres, et un espace, une lettre accentuée ou une majuscule en tête.
//!
//! Ce qui ressemble à du texte sans en être — un nom de police, une clé du registre, un
//! format de nombre — se déclare dans [`PERMISES`], une par une : un choix qui se lit.

use std::path::{Path, PathBuf};

/// Les chaînes qui ressemblent à du texte sans être des phrases de l'interface.
const PERMISES: &[&str] = &[
    // Le nom de l'application, et ce qu'on en fait sans phrase autour : il ne se traduit pas.
    "Capture-Craft",
    "Capture-Craft…",
    "Capture-Craft — {raccourci}",
    // Un nom de menu suivi des points de suspension : `Réglages…`, `Settings…`.
    "{}…",
    // Le nom des langues, chacune dans la sienne : c'est ainsi qu'on la cherche.
    "Français",
    "English",
    // Les guillemets qu'un texte déjà traduit garde avec son mot, sans coupure de ligne.
    "« ",
    r"«\u{a0}",
    // Les noms des capteurs du système : des noms propres d'API.
    "ScreenCaptureKit",
    "Windows Graphics Capture",
    // Linux (ADR 0057) : le nom du capteur, les clés d'un fichier `.desktop`, une méthode de
    // D-Bus, le début du nom des touches, et les commandes de Hyprland — du Lua.
    "Hyprland",
    "[Desktop Entry]",
    "Name=",
    "ShowItems",
    "Key",
    "Digit",
    "PrintScreen",
    "eval {lua}",
    r#"no_anim=true, no_blur=true, no_dim=true, border_size=0, opacity=\"1.0 override 1.0 override 1.0 override\""#,
    "hl.window_rule({{name={}, match={{class={}, {critere}={}}}, {effets}}})",
    "float=true, center=true, no_anim=true, render_unfocused=true",
    "float=true, pin=true, rounding={RAYON_DES_CARTES}, {NUE}",
    "float=true, pin=true, no_initial_focus=true, rounding={RAYON_DES_CARTES}, {NUE}",
    "hl.window_rule({{name={}, enabled=false}})",
    "no_anim=true, render_unfocused=true",
    "window.tag({{tag={}, window={}}})",
    "window.swap({{target={}, window={}}})",
    "float=true, pin=true",
    "workspace={}, monitor={}, fullscreen=true, no_initial_focus={}, rounding=0, no_shadow=true, {NUE}",
    "workspace={}, no_initial_focus=true",
    "name:{COULISSES} silent",
    "window.move({{x={}, y={}, window={fenetre}}})",
    "monitor={}, move={{{}, {}}}, no_initial_focus={}",
    "float=true, pin=true, rounding=0, no_shadow=true, monitor={}, move={{{}, {}}}, size={{{l}, {h}}}, {NUE}",
    "window.move({{x={}, y={}, relative=true, window={}}})",
    "getoption decoration:rounding",
    "window.move({{workspace={}, follow=false, window={fenetre}}})",
    "window.set_prop({{prop={}, value={}, window={fenetre}}})",
    "hl.bind({}, hl.dsp.event({}), {{description={}}})",
    " hl.animation({{leaf={}, enabled={}",
    ", speed={}, bezier={}",
    ", style={}",
    "getoption decoration:dim_special",
    "getoption input:touchpad:disable_while_typing",
    "hl.config({{decoration={{dim_special=0}}}}) {}",
    "hl.animation({{leaf={}, enabled=false}})",
    "local p=hl.get_cursor_pos() {} hl.dispatch(hl.dsp.cursor.move({{x=p.x, y=p.y}}))",
    "getoption cursor:invisible",
    "window.resize({{x={l}, y={h}, window={fenetre}}})",
    // Des fichiers et dossiers sur le disque : leur nom ne change pas avec la langue, sans
    // quoi une configuration mise de côté ou une capture ne se retrouverait plus.
    "configuration illisible.json",
    "configuration illisible {n}.json",
    "AAAA-MM-JJ HH.MM.SS",
    // Le journal des incidents (ADR 0080), qui se lit avec le code et ne se traduit pas, et le
    // script d'une ligne qui montre une alerte de macOS — le texte montré, lui, est traduit.
    "PANIC {infos}",
    "carte graphique perdue ({raison:?}) : {message}",
    "%Y-%m-%d %H:%M:%S",
    "on run argv",
    "display alert (item 1 of argv) message (item 2 of argv)",
    "end run",
    // Polices et dossiers du système.
    "/System/Library/Fonts/SFNS.ttf",
    "SystemRoot",
    "Fonts",
    "SegUIVar.ttf",
    // Classes Objective-C déclarées à l'exécution.
    "CaptureCraftCible",
    "CaptureCraftDelegueDeBarre",
    "CaptureCraftEnregistrement",
    "CaptureCraftContour",
    // Les noms des touches de la norme W3C, que lit `keyboard-types` : des identifiants.
    "Key{c}",
    "Digit{n}",
    // Clés et valeurs des réglages de macOS et du registre de Windows.
    "AppleActionOnDoubleClick",
    "Minimize",
    "None",
    "AppleSymbolicHotKeys",
    r"Control Panel\\Keyboard",
    "PrintScreenKeyForSnippingEnabled",
    r"Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Accent",
    "AccentPalette",
    // Les ressources de version d'un exécutable de Windows.
    r"\\VarFileInfo\\Translation",
    r"\\StringFileInfo\\{:04x}{:04x}\\FileDescription",
    // Un mot que cherche le message d'erreur d'une bibliothèque, en anglais.
    "Border",
    // La mise à jour (ADR 0026) : le paquet macOS que l'archive livre et ce qu'on y lit, le
    // dossier des outils de Windows, la marque de la copie en lecture seule de macOS,
    // l'agent HTTP, et l'exigence de signature — le langage de `codesign`, pas une phrase.
    "Capture-Craft.app",
    "Contents",
    "Info.plist",
    "System32",
    "/AppTranslocation/",
    "Capture-Craft/{}",
    r#"=identifier "{identifiant}" and anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] exists and certificate leaf[field.1.2.840.113635.100.6.1.13] exists and certificate leaf[subject.OU] = "{EQUIPE}""#,
    // Le nom du fichier d'une copie qui n'a pas de nom (ADR 0029) : celui de l'application.
    "Capture-Craft.png",
    // Ce que `capture-craft --version` écrit, que lisent les scripts de publication.
    "capture-craft {}{marque}",
    // Le début des messages du cœur qui nomment une annotation : on l'ôte pour qui la saisit
    // encore. Le cœur, et la ligne de commande, ne sont pas traduits (ADR 0025).
    "annotation n°",
    // Une durée, dont les unités sont les mêmes dans les deux langues.
    "{} min {:02} s",
];

/// Une chaîne littérale relevée dans une source.
#[derive(Debug)]
pub struct Litteral {
    pub ligne: usize,
    pub texte: String,
}

/// Les chaînes littérales d'une source, hors commentaires et hors blocs `#[cfg(test)]`. Les
/// chaînes brutes (`r"…"`, `r#"…"#`) en sont ; les caractères (`'"'`) et les durées de vie
/// (`'a`) n'en sont pas.
pub fn litteraux(source: &str) -> Vec<Litteral> {
    let c: Vec<char> = source.chars().collect();
    let mut sortie = Vec::new();
    let mut i = 0;
    let mut ligne = 1;
    // Après `#[cfg(test)]`, le prochain bloc est sauté ; `profondeur` compte ses accolades.
    let mut sauter_le_prochain_bloc = false;
    let mut profondeur_sautee: Option<usize> = None;
    let mut profondeur = 0usize;
    let ident = |ch: char| ch.is_alphanumeric() || ch == '_';
    while i < c.len() {
        let ch = c[i];
        if ch == '\n' {
            ligne += 1;
            i += 1;
            continue;
        }
        // Commentaires.
        if ch == '/' && c.get(i + 1) == Some(&'/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
            continue;
        }
        if ch == '/' && c.get(i + 1) == Some(&'*') {
            let mut niveau = 0;
            while i < c.len() {
                if c[i] == '/' && c.get(i + 1) == Some(&'*') {
                    niveau += 1;
                    i += 2;
                } else if c[i] == '*' && c.get(i + 1) == Some(&'/') {
                    niveau -= 1;
                    i += 2;
                    if niveau == 0 {
                        break;
                    }
                } else {
                    if c[i] == '\n' {
                        ligne += 1;
                    }
                    i += 1;
                }
            }
            continue;
        }
        // `#[cfg(test)]`.
        if ch == '#'
            && c[i..].starts_with(&['#', '[', 'c', 'f', 'g', '(', 't', 'e', 's', 't', ')', ']'])
        {
            sauter_le_prochain_bloc = true;
            i += 12;
            continue;
        }
        if ch == '{' {
            profondeur += 1;
            if sauter_le_prochain_bloc && profondeur_sautee.is_none() {
                profondeur_sautee = Some(profondeur);
                sauter_le_prochain_bloc = false;
            }
            i += 1;
            continue;
        }
        if ch == '}' {
            if profondeur_sautee == Some(profondeur) {
                profondeur_sautee = None;
            }
            profondeur = profondeur.saturating_sub(1);
            i += 1;
            continue;
        }
        // Un élément `#[cfg(test)]` sans bloc — `use`, constante — finit au `;`.
        if ch == ';' && profondeur_sautee.is_none() {
            sauter_le_prochain_bloc = false;
        }
        // Caractères et durées de vie.
        if ch == '\'' {
            if c.get(i + 1) == Some(&'\\') {
                i += 2;
                while i < c.len() && c[i] != '\'' {
                    i += 1;
                }
                i += 1;
                continue;
            }
            if c.get(i + 2) == Some(&'\'') {
                i += 3;
                continue;
            }
            i += 1;
            continue;
        }
        // Chaînes brutes : `r"`, `r#"`, `br"`.
        let precedent_ident = i > 0 && ident(c[i - 1]);
        if ch == 'r' && !(precedent_ident && c[i - 1] != 'b') {
            let mut j = i + 1;
            let mut dieses = 0;
            while c.get(j) == Some(&'#') {
                dieses += 1;
                j += 1;
            }
            if c.get(j) == Some(&'"') {
                let debut = ligne;
                let mut texte = String::new();
                j += 1;
                loop {
                    if j >= c.len() {
                        break;
                    }
                    if c[j] == '"' && (0..dieses).all(|k| c.get(j + 1 + k) == Some(&'#')) {
                        j += 1 + dieses;
                        break;
                    }
                    if c[j] == '\n' {
                        ligne += 1;
                    }
                    texte.push(c[j]);
                    j += 1;
                }
                if profondeur_sautee.is_none() {
                    sortie.push(Litteral {
                        ligne: debut,
                        texte,
                    });
                }
                i = j;
                continue;
            }
        }
        if ch == '"' {
            let debut = ligne;
            let mut texte = String::new();
            let mut j = i + 1;
            while j < c.len() && c[j] != '"' {
                if c[j] == '\\' {
                    // Une fin de ligne échappée avale la suite de blancs, comme en Rust.
                    if c.get(j + 1) == Some(&'\n') {
                        ligne += 1;
                        j += 2;
                        while j < c.len() && c[j].is_whitespace() {
                            if c[j] == '\n' {
                                ligne += 1;
                            }
                            j += 1;
                        }
                        continue;
                    }
                    texte.push(c[j]);
                    if let Some(&suivant) = c.get(j + 1) {
                        texte.push(suivant);
                    }
                    j += 2;
                    continue;
                }
                if c[j] == '\n' {
                    ligne += 1;
                }
                texte.push(c[j]);
                j += 1;
            }
            if profondeur_sautee.is_none() && !message_de_developpeur(&c[..i]) {
                sortie.push(Litteral {
                    ligne: debut,
                    texte,
                });
            }
            i = j + 1;
            continue;
        }
        i += 1;
    }
    sortie
}

/// Ce qui précède la chaîne en fait un message pour qui lit le code, pas pour qui se sert de
/// l'application : `expect("…")`, `panic!("…")`, `assert!(…, "…")`…
fn message_de_developpeur(avant: &[char]) -> bool {
    let debut = avant.len().saturating_sub(160);
    let avant: String = avant[debut..].iter().collect();
    // Le dernier appel ouvert avant la chaîne.
    let Some(ouverture) = avant.rfind('(') else {
        return false;
    };
    let appel = avant[..ouverture].trim_end();
    let entre = &avant[ouverture + 1..];
    if entre.contains([';', '{', '}']) {
        return false;
    }
    [
        ".expect",
        "panic!",
        "unreachable!",
        "assert!",
        "assert_eq!",
        "assert_ne!",
        "debug_assert!",
        "debug_assert_eq!",
        "todo!",
        "unimplemented!",
    ]
    .iter()
    .any(|f| appel.ends_with(f))
}

/// Une chaîne qui ressemble à du texte : des lettres, et un espace, une lettre hors de
/// l'ASCII ou une majuscule suivie d'une minuscule. Un mot seul, en minuscules et sans
/// accent — « janvier » — lui échappe : la garde attrape les phrases, pas chaque mot.
pub fn ressemble_a_du_texte(texte: &str) -> bool {
    // Ce qu'un format remplace compte pour un nombre : `{nom}`, `{:.0}`.
    let mut sans = String::new();
    let mut dans = false;
    for c in texte.chars() {
        match c {
            '{' => {
                dans = true;
                sans.push('0');
            }
            '}' if dans => dans = false,
            _ if !dans => sans.push(c),
            _ => {}
        }
    }
    let texte = sans.as_str();
    // Les guillemets et les points de suspension sont ceux d'une langue.
    if texte.contains(['«', '»', '…']) {
        return true;
    }
    let lettres = texte.chars().filter(|c| c.is_alphabetic()).count();
    if lettres < 2 {
        return false;
    }
    let mut c = texte.chars().filter(|c| c.is_alphabetic());
    let majuscule_en_tete =
        matches!((c.next(), c.next()), (Some(a), Some(b)) if a.is_uppercase() && b.is_lowercase());
    // Deux mots, ou un mot à côté d'un nombre : « {n} captures ».
    let morceaux: Vec<&str> = texte.split_whitespace().collect();
    let espace_entre_mots = morceaux.len() >= 2
        && (morceaux
            .iter()
            .filter(|m| m.chars().any(char::is_alphabetic))
            .count()
            >= 2
            || morceaux
                .iter()
                .any(|m| m.chars().filter(|c| c.is_alphabetic()).count() >= 3));
    let accent = texte.chars().any(|c| c.is_alphabetic() && !c.is_ascii());
    majuscule_en_tete || espace_entre_mots || accent
}

fn sources(dossier: &Path, toutes: &mut Vec<PathBuf>) {
    let mut entrees: Vec<_> = std::fs::read_dir(dossier)
        .expect("le dossier des sources se lit")
        .map(|e| e.expect("une entrée se lit").path())
        .collect();
    entrees.sort();
    for chemin in entrees {
        if chemin.is_dir() {
            // Les catalogues, et cette garde, sont la place des textes.
            if chemin.file_name().is_some_and(|n| n == "textes") {
                continue;
            }
            sources(&chemin, toutes);
        } else if chemin.extension().is_some_and(|e| e == "rs")
            // Une garde parle à qui lit le code, comme un message de panique.
            && chemin.file_name().is_some_and(|n| n != "garde.rs")
        {
            toutes.push(chemin);
        }
    }
}

#[test]
fn aucune_phrase_de_l_interface_hors_des_catalogues() {
    let racine = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut fichiers = Vec::new();
    sources(&racine, &mut fichiers);
    assert!(
        fichiers.len() > 10,
        "les sources de l'application se trouvent"
    );
    let mut fautes = Vec::new();
    for fichier in &fichiers {
        let source = std::fs::read_to_string(fichier).expect("une source se lit");
        // Un fichier entier d'essais : rien n'en paraît à l'écran.
        if source.lines().any(|l| l == "#![cfg(test)]") {
            continue;
        }
        for l in litteraux(&source) {
            if ressemble_a_du_texte(&l.texte) && !PERMISES.contains(&l.texte.as_str()) {
                fautes.push(format!(
                    "{}:{} : {:?}",
                    fichier.strip_prefix(&racine).unwrap_or(fichier).display(),
                    l.ligne,
                    l.texte
                ));
            }
        }
    }
    assert!(
        fautes.is_empty(),
        "{} chaîne(s) qui ressemblent à du texte hors des catalogues (app/src/textes) — à \
         traduire, ou à déclarer dans PERMISES si ce n'en est pas :\n{}",
        fautes.len(),
        fautes.join("\n")
    );
}

#[test]
fn le_releve_voit_les_chaines_et_ignore_le_reste() {
    let source = r##"
        // "dans un commentaire"
        /* "dans un bloc /* imbriqué */ encore" */
        fn f() {
            let a = "Une phrase";
            let b = 'x';
            let c = '"';
            let d = r#"brute "avec" guillemets"#;
            let e = "sur deux \
                     lignes";
            let f: &'static str = "après une durée de vie";
            x.expect("un message de développeur");
            assert!(vrai, "un autre");
            let g = format!("{a} : {b}");
        }
        #[cfg(test)]
        mod tests {
            fn g() { let h = "dans un essai"; }
        }
        fn apres() { let i = "après les essais"; }
    "##;
    let textes: Vec<String> = litteraux(source).into_iter().map(|l| l.texte).collect();
    assert_eq!(
        textes,
        [
            "Une phrase",
            "brute \"avec\" guillemets",
            "sur deux lignes",
            "après une durée de vie",
            "{a} : {b}",
            "après les essais",
        ]
    );
}

#[test]
fn ce_qui_ressemble_a_du_texte() {
    for oui in [
        "Copier",
        "colle-la où tu veux",
        "Échap",
        "« {} »",
        "deux mots",
        "Lecture…",
        "{n} captures",
        "1 annotation",
        "{} Kio",
    ] {
        assert!(ressemble_a_du_texte(oui), "{oui:?}");
    }
    for non in [
        "",
        "{} × {}",
        "{} × {} px",
        "tiroir",
        "copier-editeur",
        "{nom} : {e}",
        "png",
        "%",
        "a",
        "{echelle}\u{202f}%",
    ] {
        assert!(!ressemble_a_du_texte(non), "{non:?}");
    }
}
