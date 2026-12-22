//! Profils d’annotation. Leur rang reste stable quand on renomme un profil ou
//! qu’on réorganise ses outils. Les préréglages conservent ainsi leur association.

use crate::{Prereglage, Theme, meme_nom};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outil {
    Selection,
    Fleche,
    Ligne,
    Rectangle,
    Ellipse,
    Crayon,
    Surligneur,
    Texte,
    /// Une bulle de bande dessinée qui pointe ce dont elle parle (issue #46) : on appuie sur
    /// la cible, on relâche où la bulle s'écrit.
    Bulle,
    Masque,
    /// Pose des étapes numérotées, chacune du numéro qui suit la précédente (issue #17).
    Numero,
    /// Voile l'image hors d'une zone, pour y mener l'œil (issue #44).
    Projecteur,
    /// Agrandit un détail de l'image dans une lentille (issue #44).
    Loupe,
    /// Appose un tampon — une icône, un tampon encreur, une image détourée (issue #53) :
    /// un clic le pose à sa taille, un glissé le dimensionne sans le déformer.
    Tampon,
    /// Ne dessine rien sur l'image : il règle ce qui l'entoure (issue #18).
    Cadre,
    /// Ne dessine rien non plus : ses poignées disent ce qu'on garde de l'image (issue #83,
    /// ADR 0059).
    Rogner,
}

impl Outil {
    /// Dans l'ordre de la barre, par familles : choisir ; tracer ; écrire ; cacher et montrer ;
    /// habiller l'image ([`Outil::ouvre_une_famille`]).
    pub const TOUS: [Outil; 16] = [
        Outil::Selection,
        Outil::Fleche,
        Outil::Ligne,
        Outil::Rectangle,
        Outil::Ellipse,
        Outil::Crayon,
        Outil::Surligneur,
        Outil::Texte,
        Outil::Bulle,
        Outil::Numero,
        Outil::Masque,
        Outil::Projecteur,
        Outil::Loupe,
        Outil::Tampon,
        Outil::Cadre,
        Outil::Rogner,
    ];

    /// S'il est le premier de sa famille : un filet le sépare de celui d'avant.
    pub fn ouvre_une_famille(self) -> bool {
        matches!(
            self,
            Outil::Fleche | Outil::Texte | Outil::Masque | Outil::Tampon
        )
    }

    /// La touche qui choisit l'outil : une lettre, que les claviers AZERTY et QWERTY
    /// donnent sans touche de modification.
    pub fn touche(self) -> char {
        match self {
            Outil::Selection => 'v',
            Outil::Fleche => 'f',
            Outil::Ligne => 'l',
            Outil::Rectangle => 'r',
            Outil::Ellipse => 'e',
            Outil::Crayon => 'c',
            Outil::Surligneur => 's',
            Outil::Texte => 't',
            // D comme dialogue : B est au cadre.
            Outil::Bulle => 'd',
            Outil::Masque => 'm',
            Outil::Numero => 'n',
            // P comme projecteur — et comme spotlight.
            Outil::Projecteur => 'p',
            // G comme grossir : L est à la ligne, et Z garde le zoom pour plus tard.
            Outil::Loupe => 'g',
            // I comme icône, comme image : T est au texte, A est loin de la main gauche sur
            // un clavier QWERTY.
            Outil::Tampon => 'i',
            // B comme bordure — et la lettre de l'outil « fond » de CleanShot X.
            Outil::Cadre => 'b',
            // X comme couper : C et R sont au crayon et au rectangle.
            Outil::Rogner => 'x',
        }
    }

    pub fn de_la_touche(touche: char) -> Option<Outil> {
        let touche = touche.to_ascii_lowercase();
        Outil::TOUS.into_iter().find(|o| o.touche() == touche)
    }
}

/// Quand arrêter une sortie pour en montrer le rendu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OuvertureApercu {
    #[default]
    SurDemande,
    SurAlerte,
    Toujours,
}

/// Une règle bloquante prévaut sur l'ouverture à la demande. Les cinq
/// booléens expriment un blocage. Sans blocage, le signal reste un avertissement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ReglesPartage {
    pub ouverture: OuvertureApercu,
    pub secret: bool,
    pub pixelisation: bool,
    pub filigrane: bool,
    pub coupure: bool,
    pub lecture: bool,
}

impl ReglesPartage {
    pub fn sur_demande(&self) -> bool {
        *self == Self::default()
    }
    pub fn controler_le_texte(&self) -> bool {
        self.secret || self.lecture || self.ouverture != OuvertureApercu::SurDemande
    }
}

/// Rang stable du profil qui exige une session sans archivage.
pub const CONFIDENTIEL: usize = 3;
/// Quatre profils intégrés et vingt profils personnels.
pub const PROFILS_MAX: usize = 24;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profil {
    pub nom: String,
    pub outils: Vec<Outil>,
    #[serde(default, skip_serializing_if = "ReglesPartage::sur_demande")]
    pub partage: ReglesPartage,
    /// Instantané indépendant du catalogue des thèmes. En son absence, suivre le thème actif.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub styles: Option<Theme>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profils {
    pub actif: usize,
    pub liste: Vec<Profil>,
}

impl Default for Profils {
    fn default() -> Self {
        use Outil::*;
        let profil = |nom: &str, outils| Profil {
            nom: nom.into(),
            outils,
            styles: None,
            partage: ReglesPartage::default(),
        };
        Self {
            actif: 2,
            liste: vec![
                profil("Ticket", vec![Fleche, Rectangle, Texte, Masque, Loupe]),
                profil(
                    "Documentation",
                    vec![Numero, Bulle, Fleche, Surligneur, Projecteur, Loupe],
                ),
                profil("Complet", Outil::TOUS.to_vec()),
                Profil {
                    partage: ReglesPartage {
                        ouverture: OuvertureApercu::Toujours,
                        secret: true,
                        pixelisation: true,
                        ..Default::default()
                    },
                    ..profil(
                        "Confidentiel",
                        vec![Masque, Fleche, Rectangle, Texte, Loupe],
                    )
                },
            ],
        }
    }
}

impl Profils {
    pub fn confidentiel(&self) -> bool {
        self.actif == CONFIDENTIEL
    }

    pub fn controle_requis(&self) -> bool {
        self.confidentiel() || !self.liste[self.actif].partage.sur_demande()
    }

    pub fn par_defaut(&self) -> bool {
        *self == Self::default()
    }

    pub fn verifier(&self, prereglages: &[Prereglage]) -> Result<(), String> {
        let fournis = Self::default().liste;
        if !(fournis.len()..=PROFILS_MAX).contains(&self.liste.len()) {
            return Err(format!(
                "une configuration contient de 4 à {PROFILS_MAX} profils"
            ));
        }
        if self.actif >= self.liste.len()
            || prereglages
                .iter()
                .filter_map(|p| p.profil)
                .any(|i| i >= self.liste.len())
        {
            return Err("profil d’annotation introuvable".into());
        }
        for (i, p) in self.liste.iter().enumerate() {
            if let Some(original) = fournis.get(i)
                && p.nom != original.nom
            {
                return Err(format!(
                    "le profil fourni « {} » a changé de nom",
                    original.nom
                ));
            }
            if p.nom.trim() != p.nom
                || p.nom.is_empty()
                || p.nom.chars().count() > 40
                || p.nom.chars().any(char::is_control)
                || meme_nom(&p.nom, "Full")
                || meme_nom(&p.nom, "Confidential")
                || self.liste[..i]
                    .iter()
                    .any(|autre| meme_nom(&autre.nom, &p.nom))
            {
                return Err("nom de profil vide, trop long, invalide ou déjà pris".into());
            }
            if p.outils.len() > Outil::TOUS.len()
                || p.outils
                    .iter()
                    .enumerate()
                    .any(|(rang, o)| p.outils[..rang].contains(o))
            {
                return Err(format!("outil en double dans le profil « {} »", p.nom));
            }
            if let Some(t) = &p.styles {
                // Un instantané peut provenir du thème que fournit l’application.
                crate::theme::verifier(&[t.renomme("profil")], None)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Actions, Configuration, ModeDeCapture};
    #[test]
    fn le_format_ne_monte_que_pour_les_profils_utilises() {
        let mut c = Configuration::default();
        assert_eq!(c.version(), 1);
        assert!(!c.ecrire().contains("profils"));
        c.profils.actif = 1;
        c.profils.liste[1].styles = Some(Theme::capture_craft());
        assert_eq!(c.version(), 12);
        assert_eq!(Configuration::lire(&c.ecrire()).unwrap(), c);
        let mut valeur = serde_json::to_value(&c).unwrap();
        valeur["version"] = 11.into();
        assert!(Configuration::lire(&valeur.to_string()).is_err());
        c.profils = Profils::default();
        c.prereglages.push(Prereglage {
            nom: "Essai".into(),
            profil: Some(0),
            mode: ModeDeCapture::Zone,
            raccourci: None,
            actions: Actions::AUCUNE,
        });
        assert_eq!(c.version(), 12);
        assert_eq!(Configuration::lire(&c.ecrire()).unwrap(), c);
        c.prereglages[0].profil = Some(4);
        assert!(Configuration::lire(&c.ecrire()).is_err());
    }
    #[test]
    fn les_profils_invalides_sont_refuses() {
        let mut p = Profils::default();
        let mut copie = p.liste[0].clone();
        copie.nom = "ticket".into();
        p.liste.push(copie);
        assert!(p.verifier(&[]).is_err());
        p.liste[4].nom = "Personnel".into();
        p.liste[4].outils.reverse();
        assert!(p.verifier(&[]).is_ok());
        assert_ne!(p.liste[0].outils, p.liste[4].outils);
        p.liste[4].outils.push(Outil::Fleche);
        assert!(p.verifier(&[]).is_err());
    }
}
