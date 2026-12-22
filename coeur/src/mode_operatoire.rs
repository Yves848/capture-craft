//! Le mode opératoire exporté — issue #67, ADR 0051 : un dossier, le texte en Markdown et, à
//! côté de lui, l'image aplatie de chaque étape. Ce module écrit le texte et nomme les
//! images ; qui l'appelle rend les images et écrit les fichiers (ADR 0004).
//!
//! ```text
//! Créer un jeton d'accès/
//!   README.md     le titre, puis chaque étape : son intitulé, sa légende, son image
//!   01.png        l'image de la première étape
//!   02.png
//! ```
//!
//! Deux pannes silencieuses sont gardées ici :
//!
//! - **une légende qui change de sens.** Elle est du texte, pas du Markdown : collée telle
//!   quelle, « 1. Ouvre » deviendrait une liste, « <nom> » une balise que le lecteur efface,
//!   et trois accents graves avaleraient dans un bloc de code toutes les étapes qui suivent.
//!   Chaque caractère que Markdown lirait autrement est échappé : la légende paraît comme on
//!   l'a tapée, ses sauts de ligne compris ;
//! - **une image qui n'est pas à son étape.** Elles se nomment par leur rang dans l'ordre
//!   choisi, complété de zéros : le Finder et l'Explorateur les trient dans l'ordre des
//!   étapes.

use crate::bibliotheque::nom_d_application;

/// Le texte du mode opératoire, dans son dossier : celui que GitLab et GitHub montrent
/// d'office sous la liste des fichiers.
pub const TEXTE_DU_MODE_OPERATOIRE: &str = "README.md";

/// Un mode opératoire prêt à écrire : son texte, et le nom de l'image de chaque étape, dans
/// l'ordre des étapes. Les images se rangent à côté du texte, dans le même dossier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModeOperatoire {
    pub texte: String,
    pub images: Vec<String>,
}

/// Le mode opératoire `titre`, une étape par légende, dans leur ordre. `etape` est le mot qui
/// intitule chaque étape dans la langue du lecteur — `Étape`, `Step` — : la deuxième s'intitule
/// `Étape 2`. Une légende vide ne laisse que l'intitulé et l'image ; un titre vide, pas de
/// titre.
pub fn mode_operatoire<S: AsRef<str>>(titre: &str, etape: &str, legendes: &[S]) -> ModeOperatoire {
    let chiffres = legendes.len().to_string().len().max(2);
    let images: Vec<String> = (1..=legendes.len())
        .map(|n| format!("{n:0chiffres$}.png"))
        .collect();
    let mut texte = String::new();
    let titre = sur_une_ligne(titre);
    if !titre.is_empty() {
        texte.push_str(&format!("# {}\n", echapper(&titre, true)));
    }
    let etape = echapper(&sur_une_ligne(etape), true);
    for (rang, (legende, image)) in legendes.iter().zip(&images).enumerate() {
        let intitule = format!("{etape} {}", rang + 1);
        if !texte.is_empty() {
            texte.push('\n');
        }
        texte.push_str(&format!("## {intitule}\n\n"));
        let legende = en_paragraphes(legende.as_ref());
        if !legende.is_empty() {
            texte.push_str(&legende);
            texte.push_str("\n\n");
        }
        texte.push_str(&format!("![{intitule}]({image})\n"));
    }
    ModeOperatoire { texte, images }
}

/// Le nom du dossier d'un mode opératoire, tiré de son titre : ce qui entre dans un nom de
/// fichier sur les trois systèmes, comme le nom d'une application dans celui d'une capture.
/// `None` s'il n'en reste rien.
pub fn nom_du_dossier(titre: &str) -> Option<String> {
    nom_d_application(titre)
}

/// Le texte sur une ligne : ses blancs, sauts de ligne compris, réduits à une espace.
fn sur_une_ligne(texte: &str) -> String {
    texte.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Une légende en Markdown : des paragraphes séparés par une ligne vide, comme ceux qu'on a
/// tapés ; dans chacun, un saut de ligne forcé — une barre oblique inverse en fin de ligne,
/// que les éditeurs n'effacent pas comme deux espaces — à chaque saut de ligne tapé. Les
/// blancs en tête et en fin de ligne tombent : Markdown les ignore, ou en fait un bloc de
/// code.
fn en_paragraphes(legende: &str) -> String {
    let legende = legende.replace("\r\n", "\n").replace('\r', "\n");
    let mut paragraphes: Vec<Vec<String>> = Vec::new();
    let mut courant: Vec<String> = Vec::new();
    for ligne in legende.split('\n').map(str::trim) {
        if ligne.is_empty() {
            if !courant.is_empty() {
                paragraphes.push(std::mem::take(&mut courant));
            }
        } else {
            courant.push(echapper(ligne, false));
        }
    }
    if !courant.is_empty() {
        paragraphes.push(courant);
    }
    paragraphes
        .iter()
        .map(|lignes| lignes.join("\\\n"))
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Une ligne de texte, déjà sans blanc aux bouts, échappée pour que Markdown — CommonMark, et
/// ce qu'y ajoutent GitLab et GitHub : tableaux, texte barré, formules — la rende telle
/// quelle. `titre` : la ligne d'un intitulé, où un `#` final serait effacé.
pub(crate) fn echapper(ligne: &str, titre: bool) -> String {
    let caracteres: Vec<char> = ligne.chars().collect();
    // `1.` ou `12)` en tête : une liste numérotée. Le point ou la parenthèse s'échappe.
    let chiffres = caracteres.iter().take_while(|c| c.is_ascii_digit()).count();
    let fin_de_numero = ((1..=9).contains(&chiffres)
        && matches!(caracteres.get(chiffres), Some('.' | ')')))
    .then_some(chiffres);
    let mut echappee = String::with_capacity(ligne.len() + 8);
    for (i, &c) in caracteres.iter().enumerate() {
        let actif = match c {
            // Partout : l'échappement lui-même, le code, l'emphase, les liens et les images,
            // les balises et les liens automatiques, les tableaux, le texte barré, les
            // formules.
            '\\' | '`' | '*' | '_' | '[' | ']' | '<' | '>' | '|' | '~' | '$' => true,
            // Une entité : `&amp;` deviendrait `&`.
            '&' => caracteres
                .get(i + 1)
                .is_some_and(|s| s.is_ascii_alphanumeric() || *s == '#'),
            // Un intitulé, en tête de ligne ; dans un intitulé, partout.
            '#' => titre || i == 0,
            // En tête de ligne : une puce, le soulignement qui fait de la ligne d'avant un
            // intitulé, ou la définition d'un terme.
            '-' | '+' | '=' | ':' => i == 0,
            '.' | ')' => fin_de_numero == Some(i),
            _ => false,
        };
        if actif {
            echappee.push('\\');
        }
        echappee.push(c);
    }
    echappee
}

#[cfg(test)]
mod tests {
    use super::*;
    use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

    /// Ce que montre un lecteur Markdown d'un mode opératoire : le titre, puis chaque étape —
    /// son intitulé, ses paragraphes, son image et le texte de remplacement de celle-ci. Ce
    /// qui n'est pas de cette forme fait échouer la lecture, en le nommant.
    #[derive(Debug, PartialEq)]
    struct Lu {
        titre: Option<String>,
        etapes: Vec<EtapeLue>,
    }

    #[derive(Debug, PartialEq)]
    struct EtapeLue {
        intitule: String,
        paragraphes: Vec<String>,
        image: String,
        remplacement: String,
    }

    /// Les extensions de GitLab et de GitHub que `pulldown-cmark` connaît : ce qu'une
    /// légende ne doit pas déclencher là-bas.
    fn options() -> Options {
        Options::ENABLE_TABLES
            | Options::ENABLE_FOOTNOTES
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_TASKLISTS
            | Options::ENABLE_MATH
            | Options::ENABLE_GFM
            | Options::ENABLE_DEFINITION_LIST
    }

    /// Le texte d'un bloc, jusqu'à sa fin : du texte et des sauts de ligne forcés, rien
    /// d'autre.
    fn texte_du_bloc<'a>(
        evenements: &mut impl Iterator<Item = Event<'a>>,
        fin: TagEnd,
        ou: &str,
    ) -> String {
        let mut texte = String::new();
        for evenement in evenements.by_ref() {
            match evenement {
                Event::End(f) if f == fin => return texte,
                Event::Text(t) => texte.push_str(&t),
                Event::HardBreak => texte.push('\n'),
                autre => panic!("{ou} : {autre:?} n'est pas du texte"),
            }
        }
        panic!("{ou} : bloc sans fin")
    }

    fn lire(texte: &str) -> Lu {
        let mut evenements = Parser::new_ext(texte, options()).peekable();
        let mut lu = Lu {
            titre: None,
            etapes: Vec::new(),
        };
        while let Some(evenement) = evenements.next() {
            match evenement {
                Event::Start(Tag::Heading {
                    level: HeadingLevel::H1,
                    ..
                }) if lu.titre.is_none() && lu.etapes.is_empty() => {
                    let titre =
                        texte_du_bloc(&mut evenements, TagEnd::Heading(HeadingLevel::H1), "titre");
                    lu.titre = Some(titre);
                }
                Event::Start(Tag::Heading {
                    level: HeadingLevel::H2,
                    ..
                }) => {
                    let intitule = texte_du_bloc(
                        &mut evenements,
                        TagEnd::Heading(HeadingLevel::H2),
                        "intitulé",
                    );
                    lu.etapes.push(EtapeLue {
                        intitule,
                        paragraphes: Vec::new(),
                        image: String::new(),
                        remplacement: String::new(),
                    });
                }
                Event::Start(Tag::Paragraph) => {
                    let etape = lu
                        .etapes
                        .last_mut()
                        .unwrap_or_else(|| panic!("un paragraphe avant la première étape"));
                    assert!(
                        etape.image.is_empty(),
                        "{} : un paragraphe après l'image",
                        etape.intitule
                    );
                    if let Some(Event::Start(Tag::Image { dest_url, .. })) = evenements.peek() {
                        etape.image = dest_url.to_string();
                        evenements.next();
                        etape.remplacement =
                            texte_du_bloc(&mut evenements, TagEnd::Image, "remplacement");
                        assert_eq!(
                            evenements.next(),
                            Some(Event::End(TagEnd::Paragraph)),
                            "{} : l'image n'est pas seule dans son paragraphe",
                            etape.intitule
                        );
                    } else {
                        let ou = format!("{} : légende", etape.intitule);
                        let paragraphe = texte_du_bloc(&mut evenements, TagEnd::Paragraph, &ou);
                        etape.paragraphes.push(paragraphe);
                    }
                }
                autre => panic!("hors de la forme d'un mode opératoire : {autre:?}"),
            }
        }
        lu
    }

    /// Ce qu'on a tapé, tel qu'on s'attend à le lire : des paragraphes, chacun ses lignes,
    /// sans blanc aux bouts.
    fn tape(legende: &str) -> Vec<String> {
        legende
            .split("\n\n")
            .map(|p| {
                p.lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .filter(|p| !p.is_empty())
            .collect()
    }

    /// Des légendes que Markdown lirait autrement qu'on les a tapées, une construction par
    /// légende.
    const PIEGES: &[&str] = &[
        "1. Ouvre les réglages",
        "2) Clique sur Valider",
        "# Pas un titre",
        "- pas une puce\n+ ni celle-ci\n* ni celle-là",
        "> pas une citation",
        "```\nun bloc de code jamais fermé",
        "~~~ non plus",
        "<!-- un commentaire jamais fermé",
        "<div>une balise</div>",
        "Remplace <nom> par le tien, <https://exemple.com> aussi",
        "Tape *.png, **gras**, _souligné_, __aussi__ et ~~barré~~ ou ~ceci~",
        "Le chemin C:\\dossier\\",
        "un \\* déjà échappé, et \\\\ deux",
        "[un lien](https://exemple.com) et ![une image](x.png)",
        "[ref]: https://exemple.com",
        "Une note[^1]\n\n[^1]: la note",
        "| a | b |\n|---|---|\n| 1 | 2 |",
        "Souligné\n====",
        "Souligné aussi\n----",
        "***",
        "___",
        "- [ ] une tâche",
        "AT&T, &amp;, &#35; et &copy;",
        "    quatre espaces en tête",
        "\tune tabulation en tête",
        "Coûte 5 $, ou $x$, ou $$y$$",
        "`du code`",
        "Terme\n: définition",
        "Ligne un\nLigne deux\n\nSecond paragraphe\n\n\n\nTroisième",
        "Fin de ligne forcée  \nsuite",
        "#42, et C# ou F#",
        "100 % ! Attention.",
    ];

    /// La garde : chaque légende piégée paraît, au lecteur Markdown, exactement comme on l'a
    /// tapée — rien n'y devient une liste, un lien, un bloc de code, une balise — et aucune
    /// n'emporte l'étape suivante : chacune garde son intitulé et son image.
    #[test]
    fn une_legende_parait_comme_on_l_a_tapee() {
        let mode = mode_operatoire("Créer un jeton", "Étape", PIEGES);
        let lu = lire(&mode.texte);
        assert_eq!(lu.titre.as_deref(), Some("Créer un jeton"));
        assert_eq!(lu.etapes.len(), PIEGES.len(), "{}", mode.texte);
        for (rang, (etape, legende)) in lu.etapes.iter().zip(PIEGES).enumerate() {
            assert_eq!(etape.intitule, format!("Étape {}", rang + 1));
            assert_eq!(etape.paragraphes, tape(legende), "légende {legende:?}");
            assert_eq!(etape.image, mode.images[rang]);
            assert_eq!(etape.remplacement, etape.intitule);
        }
    }

    /// Une légende venue de Windows — ses fins de ligne en `\r\n` — se lit comme une autre.
    #[test]
    fn les_fins_de_ligne_de_windows_se_lisent() {
        let mode = mode_operatoire("", "Step", &["Un\r\ndeux\r\n\r\ntrois\rquatre"]);
        let lu = lire(&mode.texte);
        assert_eq!(lu.titre, None);
        assert_eq!(lu.etapes[0].paragraphes, ["Un\ndeux", "trois\nquatre"]);
        assert_eq!(lu.etapes[0].intitule, "Step 1");
    }

    /// Un titre ou un intitulé ne perd rien : un `#` final s'y effacerait, et un saut de
    /// ligne le couperait.
    #[test]
    fn le_titre_parait_comme_on_l_a_tape() {
        let mode = mode_operatoire("  *Mode* opératoire\n  #  ", "Étape #", &["", "deux"]);
        let lu = lire(&mode.texte);
        assert_eq!(lu.titre.as_deref(), Some("*Mode* opératoire #"));
        assert_eq!(lu.etapes[0].intitule, "Étape # 1");
        assert!(lu.etapes[0].paragraphes.is_empty());
        assert_eq!(lu.etapes[1].paragraphes, ["deux"]);
    }

    /// Les images se nomment par leur rang, complété de zéros : triées par nom, elles sont
    /// dans l'ordre des étapes, au-delà de neuf comme de quatre-vingt-dix-neuf.
    #[test]
    fn les_images_se_trient_dans_l_ordre_des_etapes() {
        let mode = mode_operatoire("t", "Étape", &["a", "b", "c"]);
        assert_eq!(mode.images, ["01.png", "02.png", "03.png"]);
        for nombre in [9, 12, 100, 1000] {
            let legendes = vec![""; nombre];
            let images = mode_operatoire("t", "Étape", &legendes).images;
            let mut triees = images.clone();
            triees.sort();
            assert_eq!(triees, images, "{nombre} étapes");
            assert_eq!(images.len(), nombre);
        }
        assert_eq!(
            mode_operatoire("t", "Étape", &vec![""; 100]).images[0],
            "001.png"
        );
        assert!(mode_operatoire::<&str>("t", "Étape", &[]).images.is_empty());
    }

    #[test]
    fn le_dossier_prend_le_nom_du_titre() {
        assert_eq!(
            nom_du_dossier("Créer un jeton : GitLab").as_deref(),
            Some("Créer un jeton GitLab")
        );
        assert_eq!(nom_du_dossier("../.."), None);
        assert_eq!(nom_du_dossier(" a/b "), Some("a b".into()));
    }
}
