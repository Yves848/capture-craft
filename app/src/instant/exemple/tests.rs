use super::*;
use std::fs;
struct Dossier(std::path::PathBuf);
impl Drop for Dossier {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn essai(nom: &str) -> (Dossier, Partage, Serie) {
    let d = std::env::temp_dir().join(format!("cc-exemples-{}-{nom}", std::process::id()));
    fs::create_dir(&d).unwrap();
    let c = Partage::depuis(Ok(d.join("c.json")));
    (Dossier(d), c, entrees::essai().unwrap())
}
fn relire(s: &mut Serie) {
    s.titre.accepte = true;
    for v in &mut s.vues {
        v.legende.accepte = true;
        for z in &mut v.zones {
            if s.politique.ambigu(z) {
                z.choix = Choix::Masquer
            }
        }
        v.verifiee = true;
    }
    assert!(s.pret());
    s.valide = true;
}
#[test]
fn trois_vues_deux_points_a_resoudre_et_deux_identites() {
    let (_d, c, mut s) = essai("relire");
    assert_eq!(
        s.politique.dico.entites().len(),
        2,
        "{:?}",
        s.politique.dico.entites()
    );
    assert_eq!([s.problemes(0), s.problemes(1), s.problemes(2)], [0, 1, 1]);
    let z = &mut s.vues[2].zones[4];
    assert_eq!(s.politique.dico.candidats(&z.donnee), vec![0, 1]);
    assert!(
        s.politique
            .substitution(&z.donnee, z.choix, z.doute)
            .0
            .is_empty()
    );
    z.choix = Choix::Lier(1);
    assert_eq!(s.problemes(2), 0);
    assert!(s.guide(&c, c.generation()).is_err());
    let texte = s.vues[1].legende.protege(&s.politique);
    assert!(!texte.contains(tr().exemple.lea));
    assert!(texte.contains(&s.politique.dico.exemple(0, Nature::Nom, 0)));
    relire(&mut s);
    s.politique.graine += 1;
    s.invalider();
    assert!(!s.pret() && !s.valide && s.vues[1].legende.a_revoir());
    assert!(s.film(&c, c.generation()).is_err())
}
#[test]
fn les_modeles_n_emportent_aucune_valeur_ni_decision() {
    let (d, c, mut s) = essai("modele");
    let p = d.0.join("regles.json");
    s.politique.regles = Regles::SUPPORT;
    s.politique.roles[0] = "personne".into();
    let g = c.generation();
    s.fichier(&c, g, Action::Sauver, &p).unwrap();
    let modele = fs::read_to_string(&p).unwrap();
    assert!(
        !modele.contains("personne") && !modele.contains('@') && !modele.contains(tr().exemple.lea)
    );
    s.politique.regles = Regles::COMMERCIAL;
    relire(&mut s);
    s.fichier(&c, g, Action::Charger, &p).unwrap();
    assert_eq!(s.politique.regles, Regles::SUPPORT);
    assert!(!s.valide);
    fs::write(&p, b"{}").unwrap();
    assert!(s.fichier(&c, g, Action::Charger, &p).is_err());
}
#[test]
fn les_png_sont_aplatis_numerotes_et_le_dossier_est_exclusif() {
    let (d, c, mut s) = essai("png");
    let g = c.generation();
    let original = s.vues[0].base.clone();
    assert!(s.fichier(&c, g, Action::Png, &d.0).is_err());
    relire(&mut s);
    s.fichier(&c, g, Action::Png, &d.0).unwrap();
    let refus = s.fichier(&c, g, Action::Png, &d.0).unwrap_err();
    assert_eq!(refus, tr().instant.destination);
    assert_eq!(fs::read_dir(d.0.join("exemples")).unwrap().count(), 3);
    let p = d.0.join("exemples/exemple-001.png");
    let o = crate::fichiers::ouvrir(&p).unwrap();
    assert_eq!(
        o.origine.image().octets(),
        s.image(0, false).unwrap().octets()
    );
    assert!(o.document.annotations.is_empty());
    assert_ne!(o.origine.image().octets(), original.octets());
    assert_eq!(s.vues[0].base.octets(), original.octets());
}
#[test]
fn la_demo_conserve_les_six_instants_et_la_notification_est_opaque() {
    let (_d, c, mut s) = essai("film");
    relire(&mut s);
    let a = s.film(&c, c.generation()).unwrap();
    assert!(a.protege);
    assert_eq!(a.fin_demo, Some(4200));
    assert_eq!(
        a.film
            .vues()
            .iter()
            .flat_map(|v| v.instants())
            .collect::<Vec<_>>(),
        [0, 900, 1100, 2600, 2800, 4000]
    );
    assert_eq!(a.film.vues()[2].image.pixel(590, 254), [21, 26, 42, 255]);
    assert_eq!(
        a.film.vues()[1].image.octets(),
        s.image(1, false).unwrap().octets()
    );
}
#[test]
fn le_guide_prive_ne_contient_ni_nom_source_ni_objet_recuperable() {
    let (d, c, mut s) = essai("guide");
    s.titre = Champ::de(tr().exemple.lea.into());
    s.vues[1].nom = "private-source.png".into();
    s.relever();
    relire(&mut s);
    s.guide(&c, c.generation()).unwrap();
    fn relire_dossier(p: &Path, n: &mut usize) {
        for e in fs::read_dir(p).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                relire_dossier(&p, n)
            } else if p.extension().is_some_and(|s| s == "json") {
                let contenu = fs::read_to_string(&p).unwrap();
                assert!(
                    !contenu.contains(tr().exemple.lea)
                        && !contenu.contains("private-source")
                        && !contenu.contains("lea.martin")
                );
                if e.file_name() == "capture.json" {
                    let o = crate::fichiers::ouvrir(&p).unwrap();
                    assert!(o.document.annotations.is_empty());
                    assert_eq!(o.origine.image().hauteur(), 346);
                    *n += 1
                }
            }
        }
    }
    let mut n = 0;
    relire_dossier(&d.0.join("guides"), &mut n);
    assert_eq!(n, 3);
}
#[test]
fn un_changement_de_profil_bloque_toutes_les_sorties() {
    let (d, c, mut s) = essai("profil");
    let g = c.generation();
    relire(&mut s);
    let mut profils = c.profils();
    profils.actif = ccraft_coeur::CONFIDENTIEL;
    c.enregistrer_les_profils(&profils).unwrap();
    assert!(s.fichier(&c, g, Action::Png, &d.0).is_err());
    assert!(s.guide(&c, g).is_err());
    assert!(s.film(&c, g).is_err());
    profils.actif = 0;
    c.enregistrer_les_profils(&profils).unwrap();
    assert!(s.film(&c, g).is_err());
}

#[test]
fn les_noms_reconnus_se_retrouvent_dans_une_legende_en_minuscules() {
    let (_d, _c, mut s) = essai("minuscules");
    s.vues[0].legende = Champ::de(tr().exemple.lea.to_lowercase());
    s.relever();
    assert!(s.vues[0].legende.a_revoir());
    assert_eq!(
        s.vues[0].legende.protege(&s.politique),
        s.politique.dico.exemple(0, Nature::Nom, 0)
    );
    s.politique.roles[0] = tr().exemple.lea.into();
    relire_sans_valider(&mut s);
    assert!(!s.pret());
    fn relire_sans_valider(s: &mut Serie) {
        for v in &mut s.vues {
            v.verifiee = true;
            v.legende.accepte = true;
            for z in &mut v.zones {
                z.choix = Choix::Masquer
            }
        }
    }
}
#[test]
fn la_grille_livree_ne_charge_que_des_modes() {
    let (_d, c, mut s) = essai("grille");
    let modele = Path::new(env!("CARGO_MANIFEST_DIR")).join("../essai/exemples.json");
    s.fichier(&c, c.generation(), Action::Charger, &modele)
        .unwrap();
    let z = &s.vues[0].zones[0];
    assert_eq!(s.politique.regles.modes[0], Mode::Role);
    assert!(
        s.politique
            .substitution(&z.donnee, z.choix, false)
            .0
            .starts_with(tr().exemple.client)
    );
    assert_eq!(s.politique.regles.modes[1], Mode::Exemple);
}

// Phrases de test saisies dans le guide, indépendamment de la langue de l’interface.
#[cfg(test)]
#[test]
fn une_majuscule_en_debut_de_phrase_ne_decale_pas_le_nom() {
    let (_d, _c, mut s) = essai("phrase");
    let noms = &tr().exemple;
    s.titre = Champ::de(format!("Compte de {}", noms.lea));
    s.vues[0].legende = Champ::de(format!("Contacter {}", noms.louis));
    s.relever();
    assert_eq!(s.titre.mentions[0].donnee.valeur, noms.lea);
    assert_eq!(s.vues[0].legende.mentions[0].donnee.valeur, noms.louis);
    assert!(
        s.titre
            .protege(&s.politique)
            .ends_with(&s.politique.dico.exemple(0, Nature::Nom, 0))
    );
    assert!(
        s.vues[0]
            .legende
            .protege(&s.politique)
            .ends_with(&s.politique.dico.exemple(1, Nature::Nom, 0))
    );
}

/// #247 : la légende corrigée part dans le guide privé. Aucune autre écriture d'une personne
/// de la série ne doit y rester, et ce qui ne se rattache pas à coup sûr reste masqué.
#[test]
fn une_legende_ne_garde_ni_l_identifiant_ni_le_nom_inverse_d_une_personne_connue() {
    let (_d, _c, mut s) = essai("ecritures");
    let mut lea = tr().exemple.lea.split_whitespace();
    let (prenom, nom) = (lea.next().unwrap(), lea.next().unwrap());
    let compte = "lea.martin";
    s.vues[0].legende = Champ::de(format!("{compte} · {nom}, {prenom} · {nom}"));
    s.relever();
    assert!(s.vues[0].legende.a_revoir());
    let dico = &s.politique.dico;
    assert_eq!(dico.entites().len(), 2, "{:?}", dico.entites());
    assert_eq!(
        s.vues[0].legende.protege(&s.politique),
        format!(
            "{} · {} · {}",
            dico.exemple(0, Nature::Identifiant, 0),
            dico.exemple(0, Nature::Nom, 0),
            tr().exemple.masque
        )
    );
}
