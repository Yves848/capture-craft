//! Fusion à trois voies. N'associe pas une étape sur sa position : le
//! numéro de l'image vient de la version de base et suit l'identifiant.
//! Une structure retouchée au-delà de ce que l'on reconnaît impose un choix.
use super::{renvois::Numerotation, *};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fusion {
    pub fichier: PathBuf,
    pub empreinte: String,
    pub proposition: String,
    pub blocs: Vec<Bloc>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Bloc {
    pub etape: Option<String>,
    pub base: String,
    pub manuel: String,
    pub propose: String,
    pub texte: String,
    pub resolu: bool,
    pub conflit: bool,
    /// Les renvois de l'auteur vers une étape dont le numéro a changé. Ils ne s'écrivent
    /// pas dans le guide : `conflit` y garde seul qu'il en reste à vérifier.
    #[serde(skip)]
    pub renvois: Vec<Renvoi>,
}

/// Un renvoi écrit par l'auteur, et ce qu'il faut y lire dans la nouvelle version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Renvoi {
    pub ecrit: String,
    /// `None` : l'étape visée n'est plus dans le guide.
    pub devient: Option<String>,
    /// Déjà remplacé dans le texte de l'auteur, sa cible étant certaine.
    pub suivi: bool,
}

fn changement<'a>(base: &str, texte: &'a str) -> (usize, usize, &'a str) {
    let debut: usize = base
        .chars()
        .zip(texte.chars())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    let fin: usize = base[debut..]
        .chars()
        .rev()
        .zip(texte[debut..].chars().rev())
        .take_while(|(a, b)| a == b)
        .map(|(a, _)| a.len_utf8())
        .sum();
    (debut, base.len() - fin, &texte[debut..texte.len() - fin])
}

/// Deux changements disjoints, même sur une ligne, sont compatibles.
/// Une intersection, dont deux ajouts au même endroit, exige une décision.
pub fn rapprocher(base: &str, manuel: &str, propose: &str) -> Option<String> {
    if manuel == base || manuel == propose {
        return Some(propose.into());
    }
    if propose == base {
        return Some(manuel.into());
    }
    let mut a = changement(base, manuel);
    let mut b = changement(base, propose);
    if b.0 < a.0 {
        std::mem::swap(&mut a, &mut b);
    }
    if a.0 == b.0 || a.1 > b.0 {
        return None;
    }
    let mut texte = base.to_string();
    texte.replace_range(b.0..b.1, b.2);
    texte.replace_range(a.0..a.1, a.2);
    Some(texte)
}

impl Bloc {
    fn nouveau(id: Option<String>, base: &str, manuel: &str, propose: &str, ambigu: bool) -> Self {
        let fusion = (!ambigu)
            .then(|| rapprocher(base, manuel, propose))
            .flatten();
        let conflit = fusion.is_none();
        Self {
            etape: id,
            base: base.into(),
            manuel: manuel.into(),
            propose: propose.into(),
            texte: fusion.unwrap_or_else(|| propose.into()),
            resolu: !conflit && (manuel == base || manuel == propose),
            conflit,
            renvois: vec![],
        }
    }

    /// Un renvoi sans cible certaine attend l'auteur, même si les textes se rapprochent.
    fn renvoyer(mut self, renvois: Vec<Renvoi>) -> Self {
        if renvois.iter().any(|r| !r.suivi) {
            self.conflit = true;
            self.resolu = false;
        }
        self.renvois = renvois;
        self
    }
}

fn decouper<'a>(guide: &Guide, texte: &'a str) -> Option<Vec<&'a str>> {
    let plan = guide.plan_brut();
    let mut debuts = Vec::new();
    for i in 0..plan.images.len() {
        let titre = format!("## {} {}\n", guide.terme, i + 1);
        let mut candidats = texte
            .match_indices(&titre)
            .filter(|(pos, _)| *pos == 0 || texte.as_bytes()[pos - 1] == b'\n');
        let (debut, _) = candidats.next()?;
        if candidats.next().is_some() || debuts.last().is_some_and(|p| *p >= debut) {
            return None;
        }
        debuts.push(debut);
    }
    // Une étape manuelle ou un bloc de code contenant un titre peut rendre
    // le rapprochement ambigu. Dans ce cas, présenter tout le texte.
    if texte.lines().filter(|l| l.starts_with("## ")).count() != debuts.len() {
        return None;
    }
    debuts.push(texte.len());
    let mut parties = vec![&texte[..debuts[0]]];
    for (i, limites) in debuts.windows(2).enumerate() {
        let bloc = &texte[limites[0]..limites[1]];
        // Une seule fois dans son étape. Ailleurs, l'auteur a pu remontrer l'image.
        let illustration = format!("![{} {}]({})", guide.terme, i + 1, plan.images[i]);
        if bloc.matches(&illustration).count() != 1 {
            return None;
        }
        parties.push(bloc);
    }
    Some(parties)
}

impl Fusion {
    pub fn nouvelle(fichier: PathBuf, contenu: &str, base: &Guide, suite: &Guide) -> Self {
        // La base est le texte de l'application seule, des deux côtés. Prise avec les
        // ajouts déjà acceptés, elle égalait le fichier de l'auteur : la révision semblait
        // les retirer, et rien ne le disait.
        let a = base.plan_brut();
        let b = suite.plan_brut();
        let manuel = contenu.replace("\r\n", "\n");
        let mut fusion = Self {
            fichier,
            empreinte: empreinte_sha256(contenu.as_bytes()),
            proposition: empreinte_sha256(b.texte.as_bytes()),
            blocs: vec![],
        };
        let numeros = Numerotation::nouvelle(base, &a.images, suite, &b.images);
        // La version de départ aux nouveaux rangs. Un parcours cite des étapes : son image du
        // résultat, la suite de chaque choix. Ces numéros-là sont à l'application.
        let mut rejouee = suite.clone();
        for e in &mut rejouee.etapes {
            if let Some(ancienne) = base.etapes.iter().find(|a| a.id == e.id) {
                *e = ancienne.clone();
            }
        }
        let c = rejouee.plan_brut();
        let assembler = || -> Option<Vec<Bloc>> {
            let avant = decouper(base, &a.texte)?;
            let auteur = decouper(base, &manuel)?;
            let apres = decouper(suite, &b.texte)?;
            let rejoue = decouper(&rejouee, &c.texte)?;
            let mut renvois = vec![];
            let tete = numeros.suivre(auteur[0], avant[0], avant[0], &mut renvois);
            let mut blocs =
                vec![Bloc::nouveau(None, avant[0], &tete, apres[0], false).renvoyer(renvois)];
            for (i, e) in base.etapes.iter().enumerate() {
                if avant[i + 1] != auteur[i + 1] && !suite.etapes.iter().any(|a| e.id == a.id) {
                    return None;
                }
            }
            for (rang, e) in suite.etapes.iter().enumerate() {
                let id = Some(e.id.clone());
                let nouveau = apres[rang + 1];
                let Some(i) = base.etapes.iter().position(|a| a.id == e.id) else {
                    blocs.push(Bloc::nouveau(id, "", "", nouveau, false));
                    continue;
                };
                // Le titre et l'illustration de l'étape sont à l'application, qui les
                // renumérote. Le reste est à l'auteur : ses renvois visent les étapes de
                // la version de départ.
                let titre = |terme, n| format!("## {terme} {n}\n");
                let image = |terme, n, image: &str| format!("![{terme} {n}]({image})");
                let (terme, n) = (&suite.terme, rang + 1);
                let ici = (
                    titre(&base.terme, i + 1),
                    image(&base.terme, i + 1, &a.images[i]),
                );
                let la = (titre(terme, n), image(terme, n, &b.images[rang]));
                let ouvrir = |bloc, (titre, image): &(String, String)| {
                    str::strip_prefix(bloc, titre)?.split_once(image.as_str())
                };
                let ancien = rejoue[rang + 1];
                let (legende, reste) = ouvrir(avant[i + 1], &ici)?;
                let (legende_la, reste_la) = ouvrir(ancien, &la)?;
                let (texte, suite_du_texte) = ouvrir(auteur[i + 1], &ici)?;
                let mut renvois = vec![];
                let texte = numeros.suivre(texte, legende, legende_la, &mut renvois);
                let fin = numeros.suivre(suite_du_texte, reste, reste_la, &mut renvois);
                // Une ligne vide sépare deux étapes, et rien ne suit la dernière.
                let edite = format!(
                    "{}{}",
                    format!("{}{texte}{}{fin}", la.0, la.1).trim_end_matches('\n'),
                    if n == suite.etapes.len() {
                        "\n"
                    } else {
                        "\n\n"
                    }
                );
                blocs.push(Bloc::nouveau(id, ancien, &edite, nouveau, false).renvoyer(renvois));
            }
            Some(blocs)
        };
        fusion.blocs = assembler().unwrap_or_else(|| {
            vec![
                Bloc::nouveau(None, &a.texte, &manuel, &b.texte, true)
                    .renvoyer(numeros.mouvements()),
            ]
        });
        fusion
    }
    pub fn texte(&self) -> String {
        self.blocs.iter().map(|b| b.texte.as_str()).collect()
    }
    pub fn prete(&self, proposition: &ModeOperatoire) -> bool {
        !self.blocs.is_empty()
            && self.blocs.iter().all(|b| b.resolu)
            && empreinte_sha256(proposition.texte.as_bytes()) == self.proposition
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn guide(legendes: &[&str]) -> Guide {
        let etapes = legendes
            .iter()
            .enumerate()
            .map(|(i, l)| Etape {
                id: format!("e{}", i + 1),
                nom: String::new(),
                legende: (*l).into(),
                source: INTERNE.into(),
                capture: Capture::nouvelle(None, b"png", format!("rendu {i}").as_bytes()),
                etat: Etat::ARevoir,
                approbation: None,
                masque_verifie: None,
                conflit: false,
                ajout: None,
                zone: None,
                parcours: Default::default(),
            })
            .collect();
        let mut g = Guide {
            format: FORMAT.into(),
            version: VERSION,
            id: "g".into(),
            revision: "r1".into(),
            parent: None,
            date: String::new(),
            titre: "Exporter".into(),
            titres: Default::default(),
            terme: "Étape".into(),
            fusion: None,
            etapes,
            approbation: None,
        };
        approuver(&mut g);
        g
    }

    fn approuver(g: &mut Guide) {
        for e in &mut g.etapes {
            assert!(e.valider());
        }
        assert!(g.approuver());
    }

    /// Ce que fait l'auteur : rouvrir la version, retoucher, rapprocher le README
    /// qu'il a sous la main, garder chaque bloc proposé, approuver.
    fn reviser(base: &Guide, readme: &str, retouche: impl Fn(&mut Guide)) -> (Guide, usize) {
        let mut g = Guide::lire(&base.ecrire().unwrap()).unwrap();
        g.parent = Some(g.revision.clone());
        g.revision.push('x');
        g.fusion = None;
        retouche(&mut g);
        let mut f = Fusion::nouvelle("README.md".into(), readme, base, &g);
        let a_decider = f.blocs.iter().filter(|b| !b.resolu).count();
        for b in &mut f.blocs {
            b.resolu = true;
        }
        g.fusion = Some(f);
        approuver(&mut g);
        (g, a_decider)
    }

    /// 105.4 : une ligne de l'auteur, une fois acceptée, reste à lui dans toutes les
    /// révisions qui suivent, et chaque révision la lui remontre.
    #[test]
    fn un_ajout_accepte_reste_dans_les_revisions_suivantes() {
        let ajout = "Le séparateur est `;`.";
        let r1 = guide(&["Ouvrir le rapport.", "Choisis CSV.", "Enregistrer."]);
        let retouche = r1
            .plan()
            .texte
            .replace("Choisis CSV.\n", &format!("Choisis CSV.\n\n{ajout}\n"));
        let (r2, _) = reviser(&r1, &retouche, |g| {
            g.etapes[1].legende = "Choisis CSV dans Format.".into()
        });
        assert!(r2.plan().texte.contains(ajout));
        // L'auteur ne touche plus à son README : une autre étape change, puis la même,
        // puis l'ordre.
        let (r3, vus) = reviser(&r2, &r2.plan().texte, |g| {
            g.etapes[0].legende = "Lire le rapport.".into()
        });
        assert!(r3.plan().texte.contains(ajout), "{}", r3.plan().texte);
        assert!(vus > 0, "l'ajout n'est pas remontré");
        let (r4, _) = reviser(&r3, &r3.plan().texte, |g| {
            g.etapes[1].legende = "Clique sur CSV.".into()
        });
        assert!(r4.plan().texte.contains(ajout), "{}", r4.plan().texte);
        assert!(r4.plan().texte.contains("Clique sur CSV."));
        let (r5, _) = reviser(&r4, &r4.plan().texte, |g| g.etapes.reverse());
        assert!(r5.plan().texte.contains(ajout), "{}", r5.plan().texte);
        // Retirée par l'auteur dans son fichier, elle ne revient pas.
        let sans = r5.plan().texte.replace(&format!("{ajout}\n\n"), "");
        let (r6, _) = reviser(&r5, &sans, |g| g.etapes[0].legende = "Terminer.".into());
        assert!(!r6.plan().texte.contains(ajout));
    }

    /// Une décision contre la légende de l'application se perdait de la même façon.
    #[test]
    fn un_texte_prefere_a_la_legende_reste_celui_de_l_auteur() {
        let r1 = guide(&["Ouvrir.", "Clique sur Exporter."]);
        let retouche = r1.plan().texte.replace("Clique sur", "Appuie sur");
        let (r2, _) = reviser(&r1, &retouche, |_| {});
        assert!(r2.plan().texte.contains("Appuie sur Exporter."));
        let (r3, _) = reviser(&r2, &r2.plan().texte, |g| {
            g.etapes[0].legende = "Lire.".into()
        });
        assert!(r3.plan().texte.contains("Appuie sur Exporter."));
        // Sur la même légende, l'application ne tranche pas seule.
        let f = {
            let mut g = r3.clone();
            g.fusion = None;
            g.etapes[1].legende = "Choisis Exporter.".into();
            Fusion::nouvelle("README.md".into(), &r3.plan().texte, &r3, &g)
        };
        assert!(f.blocs[2].conflit && !f.blocs[2].resolu);
    }

    /// 105.5 : l'auteur écrit ses renvois dans la version qu'il a sous les yeux. Après
    /// un réordonnancement, le numéro 2 est une autre étape.
    #[test]
    fn les_renvois_de_l_auteur_suivent_leur_etape() {
        let r1 = guide(&["Ouvrir.", "Choisis CSV.", "Enregistrer."]);
        let retouche = r1.plan().texte.replace(
            "Ouvrir.\n",
            "Ouvrir.\n\nPuis l’[étape 2](#étape-2), comme sur\n![Étape 2](02.png) et <a href=\"#%C3%A9tape-3\">la fin</a>.\n\n\
             [exemple]: ./03.png\n",
        );
        let mut g = r1.clone();
        g.etapes.swap(1, 2);
        let f = Fusion::nouvelle("README.md".into(), &retouche, &r1, &g);
        assert_eq!(f.blocs.len(), 4, "le texte entier est à refaire à la main");
        let b = &f.blocs[1];
        assert!(
            b.texte
                .contains("l’[étape 3](#étape-3), comme sur\n![Étape 3](03.png)")
                && b.texte.contains("href=\"#%C3%A9tape-2\"")
                && b.texte.contains("[exemple]: ./02.png"),
            "{}",
            b.texte
        );
        assert!(b.texte.contains("![Étape 1](01.png)"));
        assert!(!b.conflit && !b.resolu);
        // Les deux libellés, leurs deux cibles, la balise et la définition.
        assert!(b.renvois.iter().all(|r| r.suivi) && b.renvois.len() == 6);
        // L'image d'une autre étape, recopiée telle quelle avant celle de l'étape : c'est
        // la sienne que l'application renumérote.
        let croise = r1.plan().texte.replace(
            "Choisis CSV.\n",
            "Choisis CSV.\n\nAvant :\n![Étape 3](03.png)\n",
        );
        let f2 = Fusion::nouvelle("README.md".into(), &croise, &r1, &g);
        assert!(
            f2.texte()
                .contains("Avant :\n![Étape 2](02.png)\n\n![Étape 3](03.png)\n"),
            "{}",
            f2.texte()
        );
        // Sans changement d'ordre, rien n'est touché ni signalé.
        let f = Fusion::nouvelle("README.md".into(), &retouche, &r1, &r1);
        assert!(f.texte().contains("![Étape 2](02.png) et"));
        assert!(f.blocs.iter().all(|b| b.renvois.is_empty()));
    }

    /// Les renvois que l'application écrit elle-même, vers l'image du résultat ou la suite
    /// d'un choix, gardent leur étape quand l'auteur choisit son texte.
    #[test]
    fn les_renvois_de_l_application_suivent_aussi_dans_le_texte_de_l_auteur() {
        use super::super::parcours::{Choix, Observation, Reference};
        let mut r1 = guide(&["Exporter.", "Choisis CSV.", "Demande un droit."]);
        let refus = Reference::de(&r1.etapes[2]);
        let choix = |libelle: &str, i: usize| Choix {
            libelle: libelle.into(),
            vers: Some(r1.etapes[i].id.clone()),
            image: None,
        };
        let suites = vec![choix("Refus", 2), choix("Suite", 1)];
        let p = &mut r1.etapes[0].parcours;
        p.observation = Observation::Erreur;
        p.image = Some(refus);
        p.choix = suites;
        approuver(&mut r1);
        let avant = r1.plan().texte;
        assert!(avant.contains("(Étape 3)") && avant.contains("Refus → Étape 3"));
        let retouche = avant.replace("Exporter.\n", "Exporter une fois, voir étape 3.\n");
        let mut g = r1.clone();
        g.etapes.swap(1, 2);
        // Sans conflit, puis sur une légende que l'application a changée aussi.
        for legende in ["Exporter.", "Clique."] {
            g.etapes[0].legende = legende.into();
            let f = Fusion::nouvelle("README.md".into(), &retouche, &r1, &g);
            let b = &f.blocs[1];
            for juste in ["(Étape 2)", "Refus → Étape 2", "Suite → Étape 3"] {
                assert!(b.manuel.contains(juste), "{juste} : {}", b.manuel);
                assert!(b.base.contains(juste), "{juste} : {}", b.base);
            }
            assert!(b.manuel.contains("Exporter une fois, voir étape 3."));
            // Seul le numéro écrit par l'auteur dans sa phrase reste à vérifier.
            let vus: Vec<_> = b.renvois.iter().map(|r| r.ecrit.as_str()).collect();
            assert_eq!(vus, ["étape 3"]);
        }
    }

    /// Une étape retirée, ou un numéro cité dans une phrase : l'application ne devine
    /// pas. Elle le montre, et le bloc attend une décision.
    #[test]
    fn un_renvoi_incertain_se_signale_sans_etre_devine() {
        let r1 = guide(&[
            "Ouvrir.",
            "Choisis CSV.",
            "Enregistrer.",
            "Fermer (étape 4).",
        ]);
        let retouche = r1.plan().texte.replace(
            "Ouvrir.\n",
            "Ouvrir.\n\nVoir [plus loin](#étape-2) et l’étape 3, pas l’étape 12 ni img/02.png.\n",
        );
        let mut g = r1.clone();
        g.etapes.remove(1);
        let f = Fusion::nouvelle("README.md".into(), &retouche, &r1, &g);
        let b = &f.blocs[1];
        assert!(b.texte.contains("[plus loin](#étape-2) et l’étape 3"));
        assert!(b.conflit && !b.resolu);
        let vus: Vec<_> = b
            .renvois
            .iter()
            .map(|r| (r.ecrit.as_str(), r.devient.as_deref(), r.suivi))
            .collect();
        assert_eq!(
            vus,
            [
                ("#étape-2", None, false),
                ("étape 3", Some("étape 2"), false)
            ]
        );
        // Une légende de l'application n'est pas un renvoi de l'auteur.
        assert!(f.blocs[2..].iter().all(|b| b.renvois.is_empty()));
        // Le guide se garde et se relit : le signal reste, sans changer le format.
        let mut g2 = g.clone();
        g2.fusion = Some(f);
        let lu = Guide::lire(&g2.ecrire().unwrap()).unwrap();
        assert!(lu.fusion.unwrap().blocs[1].conflit);
    }

    /// Le texte que l'on ne sait plus découper garde ses anciens numéros : la liste de ce
    /// qui a bougé l'accompagne.
    #[test]
    fn un_texte_a_refaire_a_la_main_dit_quelles_etapes_ont_bouge() {
        let r1 = guide(&["Ouvrir.", "Choisis CSV.", "Enregistrer."]);
        let retouche = r1.plan().texte + "\n## Annexe\n\nVoir [CSV](#étape-2).\n";
        let mut g = r1.clone();
        g.etapes.swap(1, 2);
        let f = Fusion::nouvelle("README.md".into(), &retouche, &r1, &g);
        assert_eq!(f.blocs.len(), 1);
        let vus: Vec<_> = f.blocs[0]
            .renvois
            .iter()
            .map(|r| (r.ecrit.as_str(), r.devient.as_deref()))
            .collect();
        assert_eq!(
            vus,
            [("Étape 2", Some("Étape 3")), ("Étape 3", Some("Étape 2"))]
        );
    }

    /// Une étape retirée emporte l'ajout de l'auteur : cela se demande.
    #[test]
    fn retirer_une_etape_annotee_par_l_auteur_se_decide() {
        let r1 = guide(&["Ouvrir.", "Choisis CSV.", "Enregistrer."]);
        let retouche = r1
            .plan()
            .texte
            .replace("Choisis CSV.\n", "Choisis CSV.\n\nLe séparateur est `;`.\n");
        let (r2, _) = reviser(&r1, &retouche, |_| {});
        let mut g = r2.clone();
        g.fusion = None;
        g.etapes.remove(1);
        let f = Fusion::nouvelle("README.md".into(), &r2.plan().texte, &r2, &g);
        assert!(f.blocs.iter().any(|b| !b.resolu));
        assert!(f.blocs.iter().any(|b| b.manuel.contains("séparateur")));
    }

    #[test]
    fn deux_retouches_independantes_et_un_conflit() {
        let base = "Choisir Exporter pour obtenir le CSV.";
        let auteur = "Choisir Exporter pour obtenir le CSV.\n\n[Options](#options)";
        let proposition = "Choisir Télécharger pour obtenir le CSV.";
        assert_eq!(
            rapprocher(base, auteur, proposition).unwrap(),
            "Choisir Télécharger pour obtenir le CSV.\n\n[Options](#options)"
        );
        assert!(rapprocher(base, "Choisir Copier pour obtenir le CSV.", proposition).is_none());
        assert!(rapprocher("é", "à", "ê").is_none());
    }
}
