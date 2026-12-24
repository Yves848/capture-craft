use super::*;
#[test]
fn trois_presentations_sans_canaux_caches() {
    let i = ImageRvba::new(3, 1, vec![42, 1, 70, 0, 1, 3, 7, 255, 7, 9, 10, 255]).unwrap();
    let simple = presenter(&i, Style::Simple).unwrap();
    assert_eq!(simple.pixel(0, 0), [255; 4]);
    let cadre = presenter(&i, Style::Cadre).unwrap();
    assert_eq!((cadre.largeur(), cadre.hauteur()), (23, 21));
    assert_eq!(cadre.pixel(10, 10), [255; 4]);
    let petit = presenter(&i, Style::Compact).unwrap();
    assert_eq!(petit.largeur(), 2);
    assert_eq!(petit.pixel(0, 0), [128, 129, 131, 255]);
    assert_eq!(petit.pixel(1, 0), [7, 9, 10, 255]);
}
#[test]
fn le_lien_relatif_reste_une_seule_image() {
    let alt = "Titre ](externe) ![privé](a.png) <script> & É";
    let s = lien("Été 2.png", alt).unwrap();
    let images = references(&s).unwrap();
    assert_eq!(images.len(), 1);
    assert_eq!(images[0].url, "%C3%89t%C3%A9%202.png");
    assert_eq!(images[0].alt, alt);
    for f in [
        "../secret.png",
        "AUX.png",
        "Lpt1.png",
        "private/a.png",
        ".png",
        "foo.exe",
    ] {
        assert!(lien(f, "alt").is_err())
    }
    for t in ["  ", "a\nb", "a\u{202e}b"] {
        assert!(lien("f.png", t).is_err())
    }
}
#[test]
fn modifier_une_occurrence_preserve_code_titres_references_et_fins_de_ligne() {
    let s = "`![a](x.png)`\r\n\r\nÉtape 3\r\n\r\n![A][id]\r\n\r\n![B][id]\r\n\r\n[id]: image.png \"info\"\r\n\r\n~~~\r\n![C](x.png)\r\n~~~\r\n";
    let v = references(s).unwrap();
    assert_eq!(v.len(), 2);
    assert_eq!(v[0].ligne, 5);
    assert_eq!(v[0].legende(s), "Étape 3");
    assert_eq!(v[1].legende(s), "");
    let r = modifier(s, &[(&v[0], "nouveau.png", "bouton", "Étape 4")]).unwrap();
    assert_eq!(
        r,
        s.replace("Étape 3", "Étape 4")
            .replace("![A][id]", "![bouton](nouveau.png \"info\")")
    );
    assert!(modifier(s, &[(&v[1], "b.png", "B", "ajout")]).is_err());
}
#[test]
fn les_suggestions_exigent_une_cible_unique_et_un_texte_correspondant() {
    let ligne = |s: &str| LigneLue {
        texte: s.into(),
        cadre: [80., 40., 200., 30.],
        mots: vec![],
    };
    let avant = [ligne("Réserver")];
    let apres = [ligne("Choisir ma place")];
    assert!(suggestion(&avant, &apres, "Clique sur Réserver").is_some());
    assert!(suggestion(&avant, &avant, "Réserver").is_none());
    assert!(suggestion(&avant, &apres, "Autre bouton").is_none());
    assert!(suggestion(&avant, &[ligne("Place"), ligne("Prix")], "Réserver").is_none());
}
#[test]
fn tickets_et_complements_ne_contiennent_que_des_fichiers_relatifs() {
    for c in [Cible::GitHub, Cible::GitLab, Cible::Jira] {
        let r = ticket(c, "action.png", "Choisir une place", true, false).unwrap();
        assert!(
            r.contains("Complément")
                && r.contains(if c == Cible::Jira {
                    "!action.png!"
                } else {
                    "(action.png)"
                })
        );
        assert!(
            ticket(c, "action.png", "Réserver", false, true)
                .unwrap()
                .contains("Evidence")
        );
    }
}
/// La description seule, sans le titre, l'image ni la note.
fn description(c: Cible, alt: &str) -> String {
    let t = ticket(c, "action.png", alt, false, false).unwrap();
    t.split("\n\n").nth(1).unwrap().to_owned()
}
/// Attendus relevés avec le moteur de Jira 9.12 : chacun s'y affiche comme le texte saisi.
#[test]
fn jira_affiche_la_description_telle_que_saisie() {
    for (saisi, attendu) in [
        ("Écran_paiement, mi-juin : 2 * 3 < 7 & #12", None),
        ("Panne {code} ici", Some("Panne &#123;code&#125; ici")),
        (
            "!img.png! puis attention !",
            Some("\\!img.png! puis attention !"),
        ),
        (
            "[bouton] *gras* -barré-",
            Some("\\[bouton] \\*gras* \\-barré-"),
        ),
        ("??cité?? x^2^", Some("\\??cité\\?? x\\^2^")),
        ("h1. Panne", Some("&#104;1. Panne")),
        ("bq. Panne", Some("&#98;q. Panne")),
        ("- Panne", Some("\\- Panne")),
        ("# Panne", Some("\\# Panne")),
        ("|a|b|", Some("\\|a|b|")),
        ("C:\\Temp et C:\\\\x", Some("C:\\Temp et C:&#92;\\x")),
        ("&nbsp; reste", Some("&amp;nbsp; reste")),
        (
            "Fini :) (y) type:Payer",
            Some("Fini &#58;) \\(y) type:Payer"),
        ),
        ("http://a.be/x_y/_z_?a=1&b=2#c", None),
        ("http://a.be/{id}", Some("http://a.be/ &#123;id&#125;")),
    ] {
        assert_eq!(description(Cible::Jira, saisi), attendu.unwrap_or(saisi));
    }
}
/// GitLab et GitHub reconnaissent une adresse nue avant de lever les échappements : une
/// barre oblique y entrerait dans le lien.
#[test]
fn une_adresse_dans_la_description_reste_utilisable() {
    let saisi =
        "Voir _ici_ http://a.be/x_y?a=1&b=2#c_d, *puis* https://b.be/~u|v (https://c.be/A_(b)_c)";
    for c in [Cible::GitLab, Cible::GitHub] {
        assert_eq!(
            description(c, saisi),
            "Voir \\_ici\\_ http://a.be/x_y?a=1&b=2#c_d, \\*puis\\* https://b.be/~u \\|v (https://c.be/A_(b)_c)"
        );
    }
}
#[test]
fn des_espaces_en_tete_ne_deviennent_ni_code_ni_puce() {
    for c in [Cible::GitLab, Cible::Jira] {
        assert_eq!(description(c, "    - Panne  "), "\\- Panne");
    }
}
