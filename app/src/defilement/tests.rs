//! La session sans fenêtre à capturer : les vues lui arrivent une à une, comme de la prise.
use super::*;

pub(super) const LARGEUR: u32 = 240;

fn melanger(n: u32) -> u32 {
    let n = (n ^ n >> 15).wrapping_mul(0x2c1b_3c6d);
    (n ^ n >> 12).wrapping_mul(0x297a_2d39) >> 15
}

/// Une ligne de contenu de 20 px, différente des autres.
pub(super) fn page(hauteur: u32) -> ImageRvba {
    let mut pixels = vec![255; (LARGEUR * hauteur * 4) as usize];
    for y in 0..hauteur {
        for x in 0..LARGEUR {
            let (rang, dans) = (y / 20, y % 20);
            let encre = (5..15).contains(&dans)
                && (20..180).contains(&x)
                && melanger((rang << 16) | ((dans / 3) << 8) | (x / 4)) % 5 < 2;
            if encre {
                let i = ((y * LARGEUR + x) * 4) as usize;
                pixels[i..i + 3].copy_from_slice(&[30, 40, 60]);
            }
        }
    }
    ImageRvba::new(LARGEUR, hauteur, pixels).unwrap()
}

pub(super) fn vue(page: &ImageRvba, y: u32) -> ImageRvba {
    let r = RectPx {
        x: 0,
        y,
        largeur: LARGEUR,
        hauteur: 160,
    };
    ccraft_coeur::decouper(page, Some(r)).unwrap()
}

pub(super) fn session() -> Session {
    let cible = Cible {
        id: "1".into(),
        pid: 1,
        application: "tableur".into(),
        titre: "budget".into(),
        cadre: [0., 0., 240., 160.],
    };
    let quand = Horodatage::new(2026, 12, 24, 10, 0, 0).unwrap();
    let provenance = Provenance {
        date: "2026-12-24T10:00:00+01:00".into(),
        application: None,
        fenetre: None,
    };
    let mut s = Session::nouvelle(cible, [0., 0., 240., 160.], quand, provenance, false);
    s.actif = true;
    s
}

/// Une vue stable, puis son raccord : la prise la rend deux fois de suite.
pub(super) fn prendre(s: &mut Session, ctx: &egui::Context, image: &ImageRvba) {
    s.recue(ctx, image.clone());
    s.recue(ctx, image.clone());
    while let Some(rx) = s.calcul.take() {
        let travail = rx.recv().unwrap();
        s.raccord(ctx, travail);
    }
}

/// Critère 132.4 : une zone immobile depuis le départ n'est pas la fin d'une page.
#[test]
fn une_zone_qui_ne_defile_pas_ne_passe_pas_pour_une_fin() {
    let t = &tr().defilement;
    let ctx = egui::Context::default();
    let page = page(600);
    let immobile = |avant: &[u32]| {
        let mut s = session();
        s.automatique = true;
        for y in avant {
            prendre(&mut s, &ctx, &vue(&page, *y));
        }
        let derniere = vue(&page, *avant.last().unwrap());
        for _ in 0..6 {
            s.recue(&ctx, derniere.clone());
        }
        assert!(!s.actif);
        s
    };
    assert_eq!(immobile(&[0]).message, t.ne_defile_pas);
    assert_eq!(immobile(&[0, 60]).message, t.fin);
    // La page a défilé vers le bas, elle ne défile pas de côté.
    let mut s = immobile(&[0, 60]);
    s.horizontal = true;
    s.actif = true;
    s.immobile = 0;
    for _ in 0..6 {
        s.recue(&ctx, vue(&page, 60));
    }
    assert_eq!(s.message, t.ne_defile_pas);
}

/// Critère 132.4 : à la limite de durée, du contenu qui arrive encore se dit.
#[test]
fn la_limite_de_duree_distingue_un_contenu_sans_fin() {
    let t = &tr().defilement;
    let ctx = egui::Context::default();
    let page = page(600);
    let mut s = session();
    s.automatique = true;
    prendre(&mut s, &ctx, &vue(&page, 0));
    prendre(&mut s, &ctx, &vue(&page, 60));
    s.duree = 0;
    s.suivre(&ctx);
    assert_eq!(s.message, t.sans_fin);
    // Une vue immobile entre-temps : rien ne dit que la suite existe.
    let mut s = session();
    s.automatique = true;
    prendre(&mut s, &ctx, &vue(&page, 0));
    prendre(&mut s, &ctx, &vue(&page, 60));
    s.recue(&ctx, vue(&page, 60));
    s.duree = 0;
    s.suivre(&ctx);
    assert_eq!(s.message, t.limite);
}

/// Critère 130.2 : seul l'axe du déplacement s'estime. L'autre bande garde son réglage, et
/// le message dit qu'elle reste à régler.
#[test]
fn l_estimation_ne_touche_que_l_axe_du_deplacement() {
    let t = &tr().defilement;
    let ctx = egui::Context::default();
    let contenu = page(600);
    // Un en-tête fixe de 24 px, uni, au-dessus du contenu.
    let prise = |y: u32| {
        let mut pixels = [190u8, 200, 220, 255].repeat((LARGEUR * 24) as usize);
        let vue = vue(&contenu, y);
        for v in 0..136 {
            for x in 0..LARGEUR {
                pixels.extend(vue.pixel(x, v));
            }
        }
        ImageRvba::new(LARGEUR, 160, pixels).unwrap()
    };
    let mut s = session();
    s.estimer = true;
    s.bandes.gauche = 7;
    prendre(&mut s, &ctx, &prise(0));
    prendre(&mut s, &ctx, &prise(50));
    assert_eq!(
        s.bandes,
        Bandes {
            gauche: 7,
            haut: 24,
            bas: 0
        }
    );
    assert_eq!(s.message, (t.entete_estime)(24, 0));
    assert!(!s.actif);
}

/// Critère 131.2 : l'endroit du conflit, et ses deux versions à leur taille réelle.
#[test]
fn un_conflit_montre_les_deux_versions_du_meme_endroit() {
    let ctx = egui::Context::default();
    let page = page(600);
    let mut s = session();
    prendre(&mut s, &ctx, &vue(&page, 0));
    // La même page, défilée de 60 px ; un mot y a changé, à 100 px du haut de la page.
    let mut pixels = vue(&page, 60).octets().to_vec();
    for y in 44..52 {
        for x in 100..130 {
            let i = ((y * LARGEUR + x) * 4) as usize;
            pixels[i..i + 3].copy_from_slice(&[200, 30, 30]);
        }
    }
    let changee = ImageRvba::new(LARGEUR, 160, pixels).unwrap();
    prendre(&mut s, &ctx, &changee);
    assert_eq!(s.incident, Some(Incident::Modifie));
    let d = s.desaccord.as_ref().expect("un conflit situé");
    assert_eq!(
        d.conflit.zone,
        RectPx {
            x: 100,
            y: 44,
            largeur: 30,
            hauteur: 8
        }
    );
    assert_eq!(d.conflit.vue.y, 60);
    let [deja, nouvelle] = &d.extraits;
    assert_eq!(
        deja,
        &ccraft_coeur::decouper(
            &page,
            Some(RectPx {
                y: d.zone.y + 60,
                ..d.zone
            })
        )
        .unwrap()
    );
    assert_eq!(
        nouvelle,
        &ccraft_coeur::decouper(&changee, Some(d.zone)).unwrap()
    );
    // La portion vérifiée reprend sans garder le désaccord à l'écran.
    s.garder_la_portion(&ctx);
    assert!(s.desaccord.is_none() && s.incident.is_none());
}
