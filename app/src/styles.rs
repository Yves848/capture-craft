//! Le style de chaque outil (issue #64, ADR 0046) : la couleur, la taille, les variantes et
//! l'ombre que prend un outil quand on le choisit. L'éditeur en tient un par outil, part de
//! celui du thème en cours, et n'écrit un thème que sur demande.
//!
//! Un style est fait des [`Reglages`] eux-mêmes : la barre règle ceux de l'outil en main, et
//! [`Styles`] retient pour chaque outil les champs qui font son style. Ce qui n'est à aucun
//! outil — la zone d'un masque, celle qui choisit, le tampon en main, l'échelle — reste aux
//! réglages de l'éditeur.

use ccraft_coeur::{
    Annotation, MotifDeMasque, NOM_MAX_DE_THEME, StyleDEtape, StyleDeBulle, StyleDeFleche,
    StyleDeLaLoupe, StyleDeSurligneur, StyleDeTexte, StyleDeTrait, StyleDuMasque,
    StyleDuProjecteur, StyleDuTampon, StyleDuTexte, THEME_PAR_DEFAUT, Taille as TailleDuTheme,
    Theme, meme_nom, nom_de_theme_refuse,
};

use crate::langue::tr;
use crate::modele::{Motif, Outil, Reglages, StyleTexte, Taille};

/// Pourquoi `nom` ne peut pas nommer un thème parmi `themes` — `sauf` celui qu'on renomme —,
/// dans la langue de l'interface. Les règles sont celles du cœur, qui a le dernier mot : ce
/// qu'il refuserait encore, il le dit dans la sienne.
pub fn refus_du_nom(nom: &str, themes: &[Theme], sauf: Option<&str>) -> Option<String> {
    let t = &tr().themes;
    if nom.trim().is_empty() {
        return Some(t.nom_vide.into());
    }
    if nom.chars().count() > NOM_MAX_DE_THEME {
        return Some((t.nom_trop_long)(NOM_MAX_DE_THEME));
    }
    let pris = |autre: &str| meme_nom(autre, nom) && Some(autre) != sauf;
    if meme_nom(nom, THEME_PAR_DEFAUT) || themes.iter().any(|t| pris(&t.nom)) {
        return Some((t.nom_pris)(nom));
    }
    nom_de_theme_refuse(nom)
}

/// Les outils qui ont un style : tous ceux qui dessinent. La sélection et le cadre n'en ont
/// pas.
pub const OUTILS: [Outil; 13] = [
    Outil::Fleche,
    Outil::Ligne,
    Outil::Rectangle,
    Outil::Ellipse,
    Outil::Crayon,
    Outil::Surligneur,
    Outil::Texte,
    Outil::Bulle,
    Outil::Masque,
    Outil::Numero,
    Outil::Projecteur,
    Outil::Loupe,
    Outil::Tampon,
];

/// L'outil qui pose une annotation comme celle-ci : celui dont elle prend le style. Un texte
/// qui pointe est une bulle.
pub fn outil_de(annotation: &Annotation) -> Outil {
    match annotation {
        Annotation::Ligne { .. } => Outil::Ligne,
        Annotation::Fleche { .. } => Outil::Fleche,
        Annotation::Rectangle { .. } => Outil::Rectangle,
        Annotation::Ellipse { .. } => Outil::Ellipse,
        Annotation::Crayon { .. } => Outil::Crayon,
        Annotation::Surligneur { .. } => Outil::Surligneur,
        Annotation::Texte {
            pointe: Some(_), ..
        } => Outil::Bulle,
        Annotation::Texte { .. } => Outil::Texte,
        Annotation::Masque { .. } => Outil::Masque,
        Annotation::Etape { .. } => Outil::Numero,
        Annotation::Projecteur { .. } => Outil::Projecteur,
        Annotation::Loupe { .. } => Outil::Loupe,
        Annotation::Tampon { .. } => Outil::Tampon,
    }
}

/// Ce que pose l'outil peut-il porter une ombre ? Le surligneur, qui multiplie, la foncerait ;
/// un masque, un projecteur, une loupe n'en ont pas.
pub fn porte_une_ombre(outil: Outil) -> bool {
    matches!(
        outil,
        Outil::Fleche
            | Outil::Ligne
            | Outil::Rectangle
            | Outil::Ellipse
            | Outil::Crayon
            | Outil::Texte
            | Outil::Bulle
            | Outil::Numero
            | Outil::Tampon
    )
}

/// Les champs des réglages qui font le style d'un outil, une seule liste pour qui les copie
/// et qui les compare : `$faire!(champ)` pour chacun. Chaque outil n'en lit que les siens ;
/// les autres suivent sans rien changer.
macro_rules! champs_de_style {
    ($faire:ident) => {
        $faire!(couleur);
        $faire!(taille);
        $faire!(motif);
        $faire!(forme);
        $faire!(courbe);
        $faire!(double);
        $faire!(profil);
        $faire!(style_de_texte);
        $faire!(forme_du_projecteur);
        $faire!(forme_de_la_loupe);
        $faire!(forme_de_bulle);
        $faire!(queue);
        $faire!(bord);
        $faire!(ombre);
        $faire!(alignement);
        $faire!(lien_de_loupe);
        $faire!(opacite_du_tampon);
    };
}

/// Le style de chaque outil de [`OUTILS`], dans son ordre.
#[derive(Clone, Debug, PartialEq)]
pub struct Styles(Vec<Reglages>);

impl Default for Styles {
    /// Ceux du thème par défaut.
    fn default() -> Self {
        Styles::du_theme(&Theme::capture_craft())
    }
}

impl Styles {
    /// Le style de chaque outil, tel que le donne `theme`.
    pub fn du_theme(theme: &Theme) -> Styles {
        Styles(
            OUTILS
                .iter()
                .map(|&outil| {
                    let mut r = Reglages::default();
                    lire(theme, outil, &mut r);
                    r
                })
                .collect(),
        )
    }

    /// Le thème `nom` que font ces styles : chaque outil y écrit tous ses champs.
    pub fn vers_theme(&self, nom: &str) -> Theme {
        let mut theme = Theme::nomme(nom);
        for (&outil, r) in OUTILS.iter().zip(&self.0) {
            ecrire(r, outil, &mut theme);
        }
        theme
    }

    fn rang(outil: Outil) -> Option<usize> {
        OUTILS.iter().position(|&o| o == outil)
    }

    /// Donne à `reglages` le style de `outil` ; rien pour un outil sans style.
    pub fn porter_sur(&self, outil: Outil, reglages: &mut Reglages) {
        if let Some(r) = Styles::rang(outil) {
            porter(&self.0[r], reglages);
        }
    }

    /// Les réglages de `outil` : `base`, avec son style.
    pub fn reglages_de(&self, outil: Outil, base: &Reglages) -> Reglages {
        let mut r = base.clone();
        self.porter_sur(outil, &mut r);
        r
    }

    /// Change le style de `outil` comme `regler` change des réglages.
    #[cfg(test)]
    pub fn regler(&mut self, outil: Outil, regler: impl Fn(&mut Reglages)) {
        if let Some(r) = Styles::rang(outil) {
            regler(&mut self.0[r]);
        }
    }

    /// Retient dans le style de chacun des `outils` ce que la barre vient de changer : les
    /// champs de style que `apres` change à `avant`, et eux seuls — une couleur choisie sur
    /// une flèche et un rectangle ne change pas leur taille. L'outil bulle reste une bulle.
    pub fn retenir(&mut self, outils: &[Outil], avant: &Reglages, apres: &Reglages) {
        for &outil in outils {
            let Some(r) = Styles::rang(outil) else {
                continue;
            };
            let style = &mut self.0[r];
            macro_rules! retenir {
                ($champ:ident) => {
                    if avant.$champ != apres.$champ {
                        style.$champ = apres.$champ;
                    }
                };
            }
            champs_de_style!(retenir);
            if outil == Outil::Bulle {
                style.style_de_texte = StyleTexte::Bulle;
            }
        }
    }
}

/// Les champs qui font le style d'un outil, de `de` à `vers`.
fn porter(de: &Reglages, vers: &mut Reglages) {
    macro_rules! copier {
        ($champ:ident) => {
            vers.$champ = de.$champ;
        };
    }
    champs_de_style!(copier);
}

fn taille(t: TailleDuTheme) -> Taille {
    match t {
        TailleDuTheme::Fine => Taille::Fine,
        TailleDuTheme::Moyenne => Taille::Moyenne,
        TailleDuTheme::Grande => Taille::Grande,
    }
}

fn taille_du_theme(t: Taille) -> TailleDuTheme {
    match t {
        Taille::Fine => TailleDuTheme::Fine,
        Taille::Moyenne => TailleDuTheme::Moyenne,
        Taille::Grande => TailleDuTheme::Grande,
    }
}

/// Le style de `outil` dans `theme`, porté sur `r`.
fn lire(theme: &Theme, outil: Outil, r: &mut Reglages) {
    let trait_ = |s: &StyleDeTrait, r: &mut Reglages| {
        r.couleur = s.couleur;
        r.taille = taille(s.taille);
        r.ombre = s.ombre;
    };
    match outil {
        Outil::Fleche => {
            let s = &theme.fleche;
            r.couleur = s.couleur;
            r.taille = taille(s.taille);
            r.courbe = s.courbe;
            r.double = s.double;
            r.profil = s.profil;
            r.ombre = s.ombre;
        }
        Outil::Ligne => trait_(&theme.ligne, r),
        Outil::Rectangle => trait_(&theme.rectangle, r),
        Outil::Ellipse => trait_(&theme.ellipse, r),
        Outil::Crayon => trait_(&theme.crayon, r),
        Outil::Surligneur => {
            r.couleur = theme.surligneur.couleur;
            r.taille = taille(theme.surligneur.taille);
        }
        Outil::Texte => {
            let s = &theme.texte;
            r.couleur = s.couleur;
            r.taille = taille(s.taille);
            r.style_de_texte = match s.style {
                StyleDeTexte::Contour => StyleTexte::Contour,
                StyleDeTexte::Simple => StyleTexte::Simple,
                StyleDeTexte::Encadre => StyleTexte::Encadre,
                StyleDeTexte::Bulle => StyleTexte::Bulle,
            };
            r.forme_de_bulle = s.forme;
            r.queue = s.queue;
            r.bord = s.bord;
            r.alignement = s.alignement;
            r.ombre = s.ombre;
        }
        Outil::Bulle => {
            let s = &theme.bulle;
            r.couleur = s.couleur;
            r.taille = taille(s.taille);
            r.style_de_texte = StyleTexte::Bulle;
            r.forme_de_bulle = s.forme;
            r.queue = s.queue;
            r.bord = s.bord;
            r.alignement = s.alignement;
            r.ombre = s.ombre;
        }
        Outil::Masque => {
            r.motif = match theme.masque.motif {
                MotifDeMasque::Mosaique => Motif::Mosaique,
                MotifDeMasque::Aplat => Motif::Aplat,
                MotifDeMasque::Pixelisation => Motif::Pixelisation,
            };
            r.taille = taille(theme.masque.taille);
        }
        Outil::Numero => {
            let s = &theme.etape;
            r.couleur = s.couleur;
            r.taille = taille(s.taille);
            r.forme = s.forme;
            r.ombre = s.ombre;
        }
        Outil::Projecteur => {
            r.taille = taille(theme.projecteur.taille);
            r.forme_du_projecteur = theme.projecteur.forme;
        }
        Outil::Loupe => {
            let s = &theme.loupe;
            r.couleur = s.couleur;
            r.taille = taille(s.taille);
            r.forme_de_la_loupe = s.forme;
            r.lien_de_loupe = s.lien;
        }
        Outil::Tampon => {
            r.opacite_du_tampon = theme.tampon.opacite;
            r.ombre = theme.tampon.ombre;
        }
        Outil::Selection | Outil::Cadre | Outil::Rogner => {}
    }
}

/// Le style de `outil`, lu sur `r`, écrit dans `theme`.
fn ecrire(r: &Reglages, outil: Outil, theme: &mut Theme) {
    let trait_ = || StyleDeTrait {
        couleur: r.couleur,
        taille: taille_du_theme(r.taille),
        ombre: r.ombre,
    };
    match outil {
        Outil::Fleche => {
            theme.fleche = StyleDeFleche {
                couleur: r.couleur,
                taille: taille_du_theme(r.taille),
                courbe: r.courbe,
                double: r.double,
                profil: r.profil,
                ombre: r.ombre,
            }
        }
        Outil::Ligne => theme.ligne = trait_(),
        Outil::Rectangle => theme.rectangle = trait_(),
        Outil::Ellipse => theme.ellipse = trait_(),
        Outil::Crayon => theme.crayon = trait_(),
        Outil::Surligneur => {
            theme.surligneur = StyleDeSurligneur {
                couleur: r.couleur,
                taille: taille_du_theme(r.taille),
            }
        }
        Outil::Texte => {
            theme.texte = StyleDuTexte {
                couleur: r.couleur,
                taille: taille_du_theme(r.taille),
                style: match r.style_de_texte {
                    StyleTexte::Contour => StyleDeTexte::Contour,
                    StyleTexte::Simple => StyleDeTexte::Simple,
                    StyleTexte::Encadre => StyleDeTexte::Encadre,
                    StyleTexte::Bulle => StyleDeTexte::Bulle,
                },
                forme: r.forme_de_bulle,
                queue: r.queue,
                bord: r.bord,
                alignement: r.alignement,
                ombre: r.ombre,
            }
        }
        Outil::Bulle => {
            theme.bulle = StyleDeBulle {
                couleur: r.couleur,
                taille: taille_du_theme(r.taille),
                forme: r.forme_de_bulle,
                queue: r.queue,
                bord: r.bord,
                alignement: r.alignement,
                ombre: r.ombre,
            }
        }
        Outil::Masque => {
            theme.masque = StyleDuMasque {
                motif: match r.motif {
                    Motif::Mosaique => MotifDeMasque::Mosaique,
                    Motif::Aplat => MotifDeMasque::Aplat,
                    Motif::Pixelisation => MotifDeMasque::Pixelisation,
                },
                taille: taille_du_theme(r.taille),
            }
        }
        Outil::Numero => {
            theme.etape = StyleDEtape {
                couleur: r.couleur,
                taille: taille_du_theme(r.taille),
                forme: r.forme,
                ombre: r.ombre,
            }
        }
        Outil::Projecteur => {
            theme.projecteur = StyleDuProjecteur {
                taille: taille_du_theme(r.taille),
                forme: r.forme_du_projecteur,
            }
        }
        Outil::Loupe => {
            theme.loupe = StyleDeLaLoupe {
                couleur: r.couleur,
                taille: taille_du_theme(r.taille),
                forme: r.forme_de_la_loupe,
                lien: r.lien_de_loupe,
            }
        }
        Outil::Tampon => {
            theme.tampon = StyleDuTampon {
                opacite: r.opacite_du_tampon,
                ombre: r.ombre,
            }
        }
        Outil::Selection | Outil::Cadre | Outil::Rogner => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::{
        Alignement, Couleur, FormeDeBulle, FormeEtape, Queue, Silhouette, THEME_PAR_DEFAUT,
    };

    use crate::modele::palette;

    /// Le thème par défaut reprend les réglages de l'éditeur d'avant les thèmes, outil par
    /// outil — sauf le surligneur, jaune, et l'outil bulle, qui pose des bulles.
    #[test]
    fn le_theme_par_defaut_reprend_les_reglages_d_avant() {
        let styles = Styles::default();
        let avant = Reglages::default();
        for outil in OUTILS {
            let r = styles.reglages_de(outil, &avant);
            let mut attendu = avant.clone();
            match outil {
                Outil::Surligneur => attendu.couleur = palette()[2].1,
                Outil::Bulle => attendu.style_de_texte = StyleTexte::Bulle,
                _ => {}
            }
            assert_eq!(r, attendu, "{outil:?}");
        }
        assert_eq!(palette()[0].1, avant.couleur, "le rouge de la palette");
    }

    /// Un thème lu puis réécrit par l'éditeur est le même : aucun champ ne se perd entre le
    /// format et les réglages.
    #[test]
    fn un_theme_passe_par_les_reglages_sans_rien_perdre() {
        let bleu = Couleur::opaque(0, 0x90, 0xff);
        let mut theme = Theme::nomme("Charte");
        theme.fleche = StyleDeFleche {
            couleur: bleu,
            taille: TailleDuTheme::Grande,
            courbe: true,
            double: true,
            profil: ccraft_coeur::ProfilDeFleche::Effile,
            ombre: true,
        };
        theme.ligne.ombre = true;
        theme.rectangle.taille = TailleDuTheme::Fine;
        theme.ellipse.couleur = bleu;
        theme.crayon.ombre = true;
        theme.surligneur.taille = TailleDuTheme::Grande;
        theme.texte = StyleDuTexte {
            couleur: bleu,
            taille: TailleDuTheme::Fine,
            style: StyleDeTexte::Encadre,
            forme: FormeDeBulle::Nuage,
            queue: Queue::Courbe,
            bord: true,
            alignement: Alignement::Centre,
            ombre: true,
        };
        theme.bulle = StyleDeBulle {
            couleur: bleu,
            taille: TailleDuTheme::Grande,
            forme: FormeDeBulle::Ovale,
            queue: Queue::Pensee,
            bord: true,
            alignement: Alignement::Droite,
            ombre: true,
        };
        theme.masque = StyleDuMasque {
            motif: MotifDeMasque::Pixelisation,
            taille: TailleDuTheme::Grande,
        };
        theme.etape = StyleDEtape {
            couleur: bleu,
            taille: TailleDuTheme::Fine,
            forme: FormeEtape::Carre,
            ombre: true,
        };
        theme.projecteur = StyleDuProjecteur {
            taille: TailleDuTheme::Fine,
            forme: Silhouette::Ellipse,
        };
        theme.loupe = StyleDeLaLoupe {
            couleur: bleu,
            taille: TailleDuTheme::Grande,
            forme: Silhouette::Ellipse,
            lien: None,
        };
        theme.tampon = StyleDuTampon {
            opacite: 60,
            ombre: true,
        };
        assert_eq!(Styles::du_theme(&theme).vers_theme("Charte"), theme);
        for style in [
            StyleDeTexte::Contour,
            StyleDeTexte::Simple,
            StyleDeTexte::Encadre,
            StyleDeTexte::Bulle,
        ] {
            let mut theme = Theme::nomme("Styles");
            theme.texte.style = style;
            assert_eq!(
                Styles::du_theme(&theme).vers_theme("Styles"),
                theme,
                "{style:?}"
            );
        }
        assert_eq!(
            Styles::default().vers_theme(THEME_PAR_DEFAUT),
            Theme::capture_craft()
        );
    }

    /// Changer le style d'un outil ne touche pas aux autres.
    #[test]
    fn chaque_outil_garde_son_style() {
        let mut styles = Styles::default();
        let bleu = palette()[4].1;
        styles.regler(Outil::Fleche, |r| {
            r.couleur = bleu;
            r.ombre = true;
        });
        let base = Reglages::default();
        assert_eq!(styles.reglages_de(Outil::Fleche, &base).couleur, bleu);
        assert!(styles.reglages_de(Outil::Fleche, &base).ombre);
        assert_eq!(
            styles.reglages_de(Outil::Rectangle, &base),
            Styles::default().reglages_de(Outil::Rectangle, &base)
        );
        // Ce qui n'est à aucun outil reste aux réglages de l'éditeur.
        let mut ailleurs = base.clone();
        ailleurs.echelle = 2.0;
        assert_eq!(styles.reglages_de(Outil::Fleche, &ailleurs).echelle, 2.0);
    }

    /// Ce que la barre change sur une sélection va aux outils de ce qui est choisi, champ par
    /// champ : tous les champs du style, et rien d'autre.
    #[test]
    fn la_barre_retient_ce_qu_elle_change_et_rien_d_autre() {
        let base = Reglages::default();
        let mut tout = base.clone();
        tout.couleur = palette()[4].1;
        tout.taille = Taille::Grande;
        tout.motif = Motif::Pixelisation;
        tout.forme = FormeEtape::Carre;
        tout.courbe = true;
        tout.double = true;
        tout.profil = ccraft_coeur::ProfilDeFleche::Effile;
        tout.style_de_texte = StyleTexte::Encadre;
        tout.forme_du_projecteur = Silhouette::Ellipse;
        tout.forme_de_la_loupe = Silhouette::Ellipse;
        tout.forme_de_bulle = FormeDeBulle::Cri;
        tout.queue = Queue::Trait;
        tout.bord = true;
        tout.ombre = true;
        tout.alignement = Alignement::Droite;
        tout.lien_de_loupe = None;
        tout.opacite_du_tampon = 50;
        // Ce qui n'est pas du style ne s'y retient pas.
        tout.echelle = 3.0;
        tout.detourer = true;
        let mut styles = Styles::default();
        styles.retenir(&[Outil::Fleche], &base, &tout);
        let mut attendu = base.clone();
        porter(&tout, &mut attendu);
        assert_eq!(styles.reglages_de(Outil::Fleche, &base), attendu);
        assert_ne!(attendu, tout, "l'échelle et le détourage n'en sont pas");
        // Une seule couleur changée : la flèche la prend, sa taille reste la sienne.
        let mut styles = Styles::default();
        styles.regler(Outil::Rectangle, |r| r.taille = Taille::Fine);
        let mut bleu = base.clone();
        bleu.couleur = palette()[4].1;
        styles.retenir(&[Outil::Rectangle, Outil::Bulle], &base, &bleu);
        let rectangle = styles.reglages_de(Outil::Rectangle, &base);
        assert_eq!(
            (rectangle.couleur, rectangle.taille),
            (bleu.couleur, Taille::Fine)
        );
        assert_eq!(
            styles.reglages_de(Outil::Fleche, &base).couleur,
            base.couleur
        );
        // Un style de texte retenu sur une bulle la laisse bulle.
        let mut encadre = base.clone();
        encadre.style_de_texte = StyleTexte::Encadre;
        styles.retenir(&[Outil::Bulle], &base, &encadre);
        assert_eq!(
            styles.reglages_de(Outil::Bulle, &base).style_de_texte,
            StyleTexte::Bulle
        );
    }

    /// Ce que le dialogue refuse, le cœur le refuse, et l'inverse : un nom que l'éditeur
    /// accepterait sans que la configuration le lise la rendrait illisible.
    #[test]
    fn le_dialogue_refuse_les_noms_que_la_configuration_refuserait() {
        let themes = vec![Theme::nomme("Charte"), Theme::nomme("Démo")];
        let long = "x".repeat(NOM_MAX_DE_THEME + 1);
        let juste = "x".repeat(NOM_MAX_DE_THEME);
        for nom in [
            "",
            "  ",
            " Bord",
            "Bord ",
            "Capture-Craft",
            "capture-craft",
            "charte",
            "DÉMO",
            "Tab\tulation",
            long.as_str(),
            juste.as_str(),
            "Charte 2",
            "Été",
        ] {
            let mut essai = themes.clone();
            essai.push(Theme::nomme(nom));
            let refuse = ccraft_coeur::verifier_les_themes(&essai, None).is_err();
            assert_eq!(
                refus_du_nom(nom, &themes, None).is_some(),
                refuse,
                "« {nom} »"
            );
        }
        // Renommer un thème en changeant sa casse : c'est encore lui.
        assert_eq!(refus_du_nom("CHARTE", &themes, Some("Charte")), None);
        assert!(refus_du_nom("Démo", &themes, Some("Charte")).is_some());
    }

    #[test]
    fn l_outil_d_une_annotation_est_celui_qui_la_pose() {
        let texte = |pointe| Annotation::Texte {
            position: ccraft_coeur::Point::new(0.0, 0.0),
            texte: "A".into(),
            taille: 10.0,
            couleur: palette()[0].1,
            graisse: ccraft_coeur::Graisse::Grasse,
            contour: None,
            fond: None,
            pointe,
            alignement: Alignement::Gauche,
            forme: None,
            queue: None,
            bord: None,
            ombre: false,
            rotation: 0.0,
        };
        assert_eq!(outil_de(&texte(None)), Outil::Texte);
        assert_eq!(
            outil_de(&texte(Some(ccraft_coeur::Point::new(1.0, 1.0)))),
            Outil::Bulle
        );
        for outil in OUTILS {
            assert!(Outil::TOUS.contains(&outil));
        }
        assert!(!porte_une_ombre(Outil::Surligneur) && porte_une_ombre(Outil::Tampon));
    }
}
