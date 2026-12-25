//! Une prise limitée à une fenêtre. Aucun chemin de repli vers une image
//! de moniteur. Une identité incertaine, une autre fenêtre par-dessus ou
//! un changement de géométrie invalide la prise entière.
#[cfg(target_os = "linux")]
use super::linux as natif;
#[cfg(target_os = "macos")]
use super::macos as natif;
use super::nos_fenetres::ACCUEIL;
#[cfg(target_os = "windows")]
use super::windows as natif;
use crate::langue::tr;
use ccraft_coeur::ImageRvba;

#[derive(Clone, Debug, PartialEq)]
pub struct Cible {
    pub id: String,
    pub pid: u32,
    pub application: String,
    pub titre: String,
    pub cadre: [f64; 4],
}

impl Cible {
    fn contient(&self, [x, y]: [f64; 2]) -> bool {
        let [a, b, w, h] = self.cadre;
        x >= a && x < a + w && y >= b && y < b + h
    }
    fn recouvre(&self, [a, b, l, k]: [f64; 4]) -> bool {
        let [x, y, w, h] = self.cadre;
        x < a + l && a < x + w && y < b + k && b < y + h
    }
    /// Le panneau qui conduit la capture défilante : notre fenêtre d'accueil.
    fn est_le_panneau(&self, nous: u32) -> bool {
        self.pid == nous && self.titre == ACCUEIL
    }
    pub fn relatif(&self, p: [f64; 2]) -> Option<[f32; 2]> {
        let [x, y, w, h] = self.cadre;
        self.contient(p)
            .then(|| [((p[0] - x) / w) as f32, ((p[1] - y) / h) as f32])
    }
}

/// À qui est une fenêtre de l'inventaire du Mac. Celles du système, au-dessus du niveau des
/// applications, ne sont à personne : elles gênent une prise et ne se choisissent pas. Les nôtres
/// restent à nous : le panneau du défilement, tenu devant, est au niveau 3.
#[cfg(any(test, target_os = "macos"))]
pub(super) fn proprietaire(pid: u32, numero: u32, niveau: i64, a_nous: bool) -> u32 {
    if a_nous || (numero != 0 && niveau == 0) {
        pid
    } else {
        0
    }
}

/// Les tests et les copies d'écran de démonstration n'interrogent jamais le
/// bureau de la machine hôte.
fn factice() -> bool {
    cfg!(test) || std::env::args_os().any(|a| a == "--factice")
}

pub fn lister() -> Vec<Cible> {
    if factice() || !super::du_systeme(false).autorisation().accordee {
        return vec![];
    }
    natif::cibles()
        .into_iter()
        .filter(|c| {
            c.pid != std::process::id()
                && c.pid > 0
                && !c.id.is_empty()
                && c.cadre[2] > 0.
                && c.cadre[3] > 0.
        })
        .collect()
}

/// Où est maintenant la fenêtre `c`, si c'est encore elle, et elle seule.
pub fn suivre(c: &Cible, pile: &[Cible]) -> Option<Cible> {
    let mut memes = pile.iter().filter(|v| v.id == c.id);
    let trouve = memes.next()?;
    (memes.next().is_none()
        && trouve.pid == c.pid
        && trouve.application == c.application
        && trouve.titre == c.titre)
        .then(|| trouve.clone())
}

/// Pourquoi le système refuse la capture, s'il la refuse : une liste vide ne le dit pas.
pub fn refus() -> Option<String> {
    if factice() {
        return None;
    }
    let autorisation = super::du_systeme(false).autorisation();
    (!autorisation.accordee).then_some(autorisation.detail)
}

/// Ce qui empêche de lire la cible.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Obstacle {
    /// Une autre fenêtre est devant, ou la cible a changé.
    Fenetre,
    /// La même, pendant une prise qui sait la retrouver.
    Derangee,
    /// Notre panneau couvre la zone tracée.
    Panneau,
}
impl Obstacle {
    fn dit(self) -> String {
        match self {
            Obstacle::Fenetre => tr().procedure.hors_perimetre,
            Obstacle::Derangee => tr().defilement.derangee,
            Obstacle::Panneau => tr().defilement.panneau_devant,
        }
        .into()
    }
}

/// `pile` va de la fenêtre de devant à celle du fond. Une fenêtre devant la cible, où que ce
/// soit, arrête tout : elle peut montrer ce qu'on n'a pas voulu capturer, ou cacher ce qu'on
/// voulait. Avec une `zone` tracée, notre panneau fait exception tant qu'il reste à côté : il
/// se place forcément devant une fenêtre en plein écran.
fn obstacle(cible: &Cible, zone: Option<[f64; 4]>, pile: &[Cible], nous: u32) -> Option<Obstacle> {
    let mut memes = pile.iter().enumerate().filter(|(_, c)| c.id == cible.id);
    let Some((i, actuelle)) = memes.next() else {
        return Some(Obstacle::Fenetre);
    };
    if actuelle != cible || memes.next().is_some() {
        return Some(Obstacle::Fenetre);
    }
    let mut panneau = None;
    for f in pile[..i].iter().filter(|f| f.recouvre(cible.cadre)) {
        match zone {
            Some(zone) if f.est_le_panneau(nous) => {
                if f.recouvre(zone) {
                    panneau = Some(Obstacle::Panneau);
                }
            }
            _ => return Some(Obstacle::Fenetre),
        }
    }
    panneau
}

pub fn pointeur() -> Option<([f64; 2], bool)> {
    if factice() { None } else { natif::bouton() }
}

pub fn prise(cible: &Cible) -> Result<ImageRvba, String> {
    isoler(cible, None)
}

/// À 1×, l'image ne porte pas de densité, comme toute capture (ADR 0028).
fn dense(image: ImageRvba, echelle: Option<f64>) -> ImageRvba {
    let ppp = echelle
        .filter(|k| *k > 1.)
        .map(|k| k * crate::plateforme::PPP_DE_BASE);
    image.avec_densite(ppp.and_then(ccraft_coeur::Densite::depuis_ppp))
}

/// La fenêtre entière, lue pour cette `zone` seulement : notre panneau peut la couvrir ailleurs.
pub fn prise_autour(cible: &Cible, zone: [f64; 4]) -> Result<ImageRvba, String> {
    isoler(cible, Some(zone))
}

fn isoler(cible: &Cible, zone: Option<[f64; 4]>) -> Result<ImageRvba, String> {
    let degagee = || match obstacle(cible, zone, &natif::cibles(), std::process::id()) {
        Some(Obstacle::Fenetre) if zone.is_some() => Err(Obstacle::Derangee.dit()),
        Some(o) => Err(o.dit()),
        None => Ok(()),
    };
    if factice() || !super::du_systeme(false).autorisation().accordee {
        return Err(Obstacle::Fenetre.dit());
    }
    degagee()?;
    let prise = natif::isoler(cible)?;
    degagee()?;
    accepter(cible, prise)
}

/// L'image que le système a rendue de cette fenêtre, et l'échelle de son écran, qu'aucun des
/// trois n'écrit dans l'image. Elle entre ici, une fois pour tous : la capture défilante, le
/// direct, la démo et les étapes.
fn accepter(cible: &Cible, prise: (ImageRvba, Option<f64>)) -> Result<ImageRvba, String> {
    let (image, echelle) = prise;
    let [_, _, l, h] = cible.cadre;
    if ((image.largeur() as f64 / l) / (image.hauteur() as f64 / h) - 1.).abs() > 0.03 {
        return Err(tr().procedure.hors_perimetre.into());
    }
    Ok(dense(image, echelle))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 109.2, 129.5 : sans densité, le numéro d'une étape prise à 2× paraît deux fois trop petit,
    /// et un assemblage enregistré s'ouvre deux fois trop grand.
    #[test]
    fn une_fenetre_prise_garde_la_densite_de_son_ecran() {
        let cible = Cible {
            id: "1".into(),
            pid: 1,
            application: "firefox".into(),
            titre: "Tableau".into(),
            cadre: [0., 0., 2., 2.],
        };
        let ppp = |echelle| {
            let image = ImageRvba::new(4, 4, vec![255; 64]).unwrap();
            let image = accepter(&cible, (image, echelle)).unwrap();
            image.densite().map(|d| d.ppp().round())
        };
        assert_eq!(ppp(Some(2.)), Some(2. * crate::plateforme::PPP_DE_BASE));
        assert_eq!(ppp(Some(1.)), None);
        assert_eq!(ppp(None), None);
    }

    #[test]
    fn couverture_disparition_et_reutilisation_d_un_identifiant_suspendent_la_session() {
        let a = Cible {
            id: "1".into(),
            pid: 1,
            application: "A".into(),
            titre: "Test".into(),
            cadre: [-500., 0., 500., 800.],
        };
        assert_eq!(a.relatif([-250., 200.]), Some([0.5, 0.25]));
        assert!(a.relatif([0., 200.]).is_none());
        let b = Cible {
            id: "2".into(),
            pid: 3,
            cadre: [-25., 25., 50., 50.],
            ..a.clone()
        };
        let visible = |a: &Cible, pile: &[Cible]| obstacle(a, None, pile, 7).is_none();
        assert!(visible(&a, &[a.clone(), b.clone()]));
        assert!(!visible(&a, &[b.clone(), a.clone()]));
        assert!(!visible(&a, &[b]));
        assert!(!visible(
            &a,
            &[Cible {
                pid: 42,
                ..a.clone()
            }]
        ));
        assert!(!visible(&a, &[a.clone(), a.clone()]));
        assert!(prise(&a).is_err());
    }

    /// 114.2, 114.7 : ce qui arrête la vérification l'arrête toujours, et dit maintenant quoi.
    #[test]
    fn chaque_changement_depuis_l_accord_a_sa_raison() {
        let cible = Cible {
            id: "1".into(),
            pid: 3,
            application: "boutique".into(),
            titre: "Boutique".into(),
            cadre: [20., 60., 700., 420.],
        };
        let p = Perimetre {
            cible: cible.clone(),
            pixels: [700, 420],
            echelle: 1.,
        };
        let dans = |cadre| Cible {
            cadre,
            ..cible.clone()
        };
        let mesure = Some(([700, 420], 1.));
        assert_eq!(p.empechement(std::slice::from_ref(&cible), mesure), None);
        let notification = Cible {
            id: "2".into(),
            pid: 0,
            cadre: [600., 40., 300., 80.],
            ..cible.clone()
        };
        let reprise = Cible {
            pid: 9,
            ..cible.clone()
        };
        let renommee = Cible {
            titre: "Boutique (2)".into(),
            ..cible.clone()
        };
        for (pile, mesure, attendu) in [
            (
                vec![notification, cible.clone()],
                mesure,
                Empechement::Couverte,
            ),
            (
                vec![dans([21., 60., 700., 420.])],
                mesure,
                Empechement::Deplacee,
            ),
            (
                vec![dans([20., 60., 700., 421.])],
                mesure,
                Empechement::Redimensionnee,
            ),
            (
                vec![cible.clone()],
                Some(([1400, 840], 2.)),
                Empechement::Echelle,
            ),
            (vec![], mesure, Empechement::Fermee),
            (vec![reprise], mesure, Empechement::Fermee),
            (vec![renommee], mesure, Empechement::Autre),
            (vec![cible.clone()], None, Empechement::Illisible),
        ] {
            assert_eq!(p.empechement(&pile, mesure), Some(attendu));
        }
    }

    /// Une fenêtre en plein écran passe forcément sous le panneau : il ne gêne que sur la zone
    /// tracée, et c'est lui que le message accuse. Toute autre fenêtre devant la cible, même
    /// à côté de la zone, arrête la prise comme avant (critère 132.5).
    #[test]
    fn le_panneau_ne_gene_que_sur_la_zone_tracee() {
        const NOUS: u32 = 7;
        let cible = Cible {
            id: "1".into(),
            pid: 1,
            application: "firefox".into(),
            titre: "Tableau".into(),
            cadre: [0., 0., 1280., 800.],
        };
        let zone = [40., 100., 600., 500.];
        let fenetre = |pid, titre: &str, x| Cible {
            id: "2".into(),
            pid,
            application: String::new(),
            titre: titre.into(),
            cadre: [x, 120., 475., 560.],
        };
        let devant = |f: Cible, zone| obstacle(&cible, zone, &[f, cible.clone()], NOUS);
        let panneau = |x| fenetre(NOUS, ACCUEIL, x);
        assert_eq!(devant(panneau(700.), Some(zone)), None);
        assert_eq!(devant(panneau(600.), Some(zone)), Some(Obstacle::Panneau));
        assert_eq!(Obstacle::Panneau.dit(), tr().defilement.panneau_devant);
        // Sans zone tracée, la garde vaut pour la fenêtre entière.
        assert_eq!(devant(panneau(700.), None), Some(Obstacle::Fenetre));
        // Une fenêtre qui n'est pas le panneau : une autre application, la même sous notre
        // titre, ou l'une des nôtres.
        for f in [
            fenetre(9, "Messagerie", 700.),
            fenetre(9, ACCUEIL, 700.),
            fenetre(NOUS, "Réglages", 700.),
            fenetre(0, "", 700.),
        ] {
            assert_eq!(devant(f, Some(zone)), Some(Obstacle::Fenetre));
        }
        // Sur le Mac, il est tenu devant au niveau 3, comme la barre des menus à un autre.
        let sur_mac = |pid, niveau| Cible {
            pid: proprietaire(pid, 12, niveau, pid == NOUS),
            ..panneau(700.)
        };
        assert_eq!(devant(sur_mac(NOUS, 3), Some(zone)), None);
        assert_eq!(devant(sur_mac(9, 24), Some(zone)), Some(Obstacle::Fenetre));
        assert_eq!([sur_mac(9, 24).pid, sur_mac(9, 0).pid], [0, 9]);
        // Les deux à la fois : la fenêtre étrangère l'emporte.
        let pile = [panneau(600.), fenetre(9, "Messagerie", 700.), cible.clone()];
        assert_eq!(
            obstacle(&cible, Some(zone), &pile, NOUS),
            Some(Obstacle::Fenetre)
        );
    }
}

/// L'accord est consommé par l'appel à contrôler. L'interface ne peut
/// réutiliser cette valeur pour une autre observation.
pub struct Perimetre {
    pub cible: Cible,
    pub pixels: [u32; 2],
    pub echelle: f64,
}
impl Perimetre {
    pub fn proposer(cible: Cible) -> Option<Self> {
        if factice() {
            return None;
        }
        let (pixels, echelle) = natif::dimensions_cible(&cible)?;
        (pixels[0] > 0 && pixels[1] > 0 && echelle.is_finite() && echelle > 0.).then_some(Self {
            cible,
            pixels,
            echelle,
        })
    }
    pub fn controler(self) -> Result<ImageRvba, Empechement> {
        if factice() {
            return Err(Empechement::Illisible);
        }
        let intacte = || {
            let mesure = natif::dimensions_cible(&self.cible);
            match self.empechement(&natif::cibles(), mesure) {
                Some(e) => Err(e),
                None => Ok(()),
            }
        };
        intacte()?;
        // Refusée malgré tout : ce qui a changé pendant la prise se dit mieux que « illisible ».
        let image = prise(&self.cible).or_else(|_| {
            intacte()?;
            Err(Empechement::Illisible)
        })?;
        intacte()?;
        if [image.largeur(), image.hauteur()] != self.pixels {
            return Err(Empechement::Illisible);
        }
        Ok(image)
    }

    /// Ce qui a changé depuis l'accord, `pile` allant de la fenêtre de devant à celle du fond.
    fn empechement(&self, pile: &[Cible], mesure: Option<([u32; 2], f64)>) -> Option<Empechement> {
        let c = &self.cible;
        let actuelle = pile.iter().find(|f| f.id == c.id && f.pid == c.pid);
        let Some(actuelle) = actuelle else {
            return Some(Empechement::Fermee);
        };
        if actuelle.cadre[2..] != c.cadre[2..] {
            return Some(Empechement::Redimensionnee);
        }
        if actuelle.cadre != c.cadre {
            return Some(Empechement::Deplacee);
        }
        match mesure {
            Some((_, echelle)) if echelle != self.echelle => return Some(Empechement::Echelle),
            Some((pixels, _)) if pixels != self.pixels => {
                return Some(Empechement::Redimensionnee);
            }
            Some(_) => {}
            None => return Some(Empechement::Illisible),
        }
        if actuelle != c {
            return Some(Empechement::Autre);
        }
        obstacle(c, None, pile, std::process::id()).map(|_| Empechement::Couverte)
    }
}

/// Pourquoi une fenêtre choisie ne se prend plus. L'ordre est celui des textes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Empechement {
    Couverte,
    Deplacee,
    Redimensionnee,
    Echelle,
    Fermee,
    /// Le même cadre, sous un autre titre ou une autre application.
    Autre,
    /// Le système n'a pas donné l'image.
    Illisible,
}

/// Vérifie les deux coins avant de lier le suivi à cette seule fenêtre.
pub fn pour_defilement([x, y, w, h]: [f64; 4]) -> Option<Cible> {
    if w < 2. || h < 2. {
        return None;
    }
    let c = lister()
        .into_iter()
        .find(|c| c.contient([x + w / 2., y + h / 2.]))?;
    (c.contient([x, y]) && c.contient([x + w - 0.01, y + h - 0.01])).then_some(c)
}
pub fn pilotage() -> bool {
    !factice() && natif::pilotage()
}
pub fn avancer(cible: &Cible, zone: [f64; 4], horizontal: bool, pas: i32) -> bool {
    if !pilotage()
        || !super::du_systeme(false).autorisation().accordee
        || obstacle(cible, Some(zone), &natif::cibles(), std::process::id()).is_some()
    {
        return false;
    }
    let [x, y, w, h] = zone;
    let centre = [x + w * 0.5, y + h * 0.5];
    cible.contient(centre) && natif::avancer(cible, centre, horizontal, pas.clamp(1, 8))
}
