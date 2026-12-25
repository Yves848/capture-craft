//! L’atelier travaille sur des rendus en mémoire. Les seules sorties sont
//! reconstruites depuis les pixels et textes contrôlés, sans rattachement.
use super::*;
use crate::{actualisation::Prise, mode_operatoire::Etape};
use ccraft_coeur::exemples::Mode;
use ccraft_coeur::exemples::*;
mod entrees;
mod interface;
mod sorties;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Choix {
    #[default]
    Auto,
    Masquer,
    Lier(usize),
}
struct CiblePrivee {
    rect: RectPx,
    donnee: Donnee,
    doute: bool,
    choix: Choix,
    manuelle: bool,
}
impl From<Zone> for CiblePrivee {
    fn from(z: Zone) -> Self {
        Self {
            donnee: z.donnee,
            rect: z.rect,
            doute: z.doute,
            choix: Choix::Auto,
            manuelle: false,
        }
    }
}
#[derive(Default)]
struct Champ {
    brut: String,
    mentions: Vec<Mention>,
    accepte: bool,
}
impl Champ {
    fn de(brut: String) -> Self {
        Self {
            mentions: relever(&brut),
            brut,
            accepte: false,
        }
    }
    fn a_revoir(&self) -> bool {
        !self.mentions.is_empty() && !self.accepte
    }
    fn protege(&self, politique: &Politique) -> String {
        let mut s = self.brut.clone();
        for m in self.mentions.iter().rev() {
            let (mut texte, _) = politique.substitution(&m.donnee, Choix::Auto, false);
            if texte.is_empty() {
                texte = tr().exemple.masque.into()
            }
            s.replace_range(m.plage.clone(), &texte);
        }
        s
    }
}
struct Vue {
    base: Arc<ImageRvba>,
    temps: Vec<u64>,
    zones: Vec<CiblePrivee>,
    legende: Champ,
    nom: String,
    lecture_incomplete: bool,
    verifiee: bool,
}
struct Politique {
    dico: Dictionnaire,
    regles: Regles,
    roles: Vec<String>,
    graine: usize,
}
impl Politique {
    fn ambigu(&self, z: &CiblePrivee) -> bool {
        z.choix == Choix::Auto && (z.doute || self.dico.automatique(&z.donnee).is_none())
    }
    fn substitution(&self, v: &Donnee, choix: Choix, doute: bool) -> (String, bool) {
        let index = match choix {
            Choix::Lier(i) => Some(i),
            Choix::Auto if !doute => self.dico.automatique(v),
            _ => None,
        };
        let Some(i) = index else {
            return (String::new(), false);
        };
        let t = &tr().exemple;
        let mode = self.regles.modes[v.nature as usize];
        if v.nature == Nature::Secret || mode == Mode::Aplat {
            return (String::new(), false);
        }
        let role = &self.roles[i];
        if !role.trim().is_empty() {
            return (role.clone(), true);
        }
        if mode == Mode::Role {
            let nom = match v.nature {
                Nature::Nom | Nature::Courriel => t.client,
                n => nature(n),
            };
            let code = if i < 26 {
                ((b'A' + i as u8) as char).to_string()
            } else {
                (i + 1).to_string()
            };
            (format!("{nom} {code}"), true)
        } else {
            (self.dico.exemple(i, v.nature, self.graine), false)
        }
    }
    fn interdit(&self) -> bool {
        self.roles
            .iter()
            .filter(|s| !s.trim().is_empty())
            .any(|s| !relever(s).is_empty() || self.dico.contient_une_valeur(s))
    }
}
fn nature(n: Nature) -> &'static str {
    let t = &tr().exemple;
    [
        t.nom,
        t.mail,
        t.tel,
        t.adresse,
        t.reference,
        t.identifiant,
        t.secret,
    ][n as usize]
}
struct Serie {
    titre: Champ,
    vues: Vec<Vue>,
    politique: Politique,
    fin: Option<u64>,
    valide: bool,
}
impl Serie {
    fn nouvelle(titre: String, vues: Vec<Vue>, fin: Option<u64>) -> Resultat<Self> {
        if vues.is_empty() {
            return Err(tr().instant.incomplet.into());
        }
        let mut s = Self {
            titre: Champ::de(titre),
            vues,
            fin,
            valide: false,
            politique: Politique {
                dico: Dictionnaire::default(),
                regles: Regles::COMMERCIAL,
                graine: 0,
                roles: vec![],
            },
        };
        s.relever();
        Ok(s)
    }
    fn relever(&mut self) {
        let noms = Connus::de(
            self.vues
                .iter()
                .flat_map(|v| {
                    v.zones
                        .iter()
                        .map(|z| &z.donnee)
                        .chain(v.legende.mentions.iter().map(|m| &m.donnee))
                })
                .chain(self.titre.mentions.iter().map(|m| &m.donnee)),
        );
        for champ in self
            .vues
            .iter_mut()
            .map(|v| &mut v.legende)
            .chain([&mut self.titre])
        {
            champ.mentions = noms.mentions(&champ.brut);
        }
        let dico = Dictionnaire::nouveau(
            self.vues
                .iter()
                .flat_map(|v| v.zones.iter().filter(|z| !z.manuelle).map(|z| &z.donnee))
                .chain(
                    self.vues
                        .iter()
                        .flat_map(|v| v.legende.mentions.iter())
                        .chain(&self.titre.mentions)
                        .map(|m| &m.donnee),
                ),
        );
        // Conserver les choix explicites par valeur lorsque le titre ajoute une personne.
        if dico.entites() != self.politique.dico.entites() {
            let p = &mut self.politique;
            let indices: Vec<_> = p
                .dico
                .entites()
                .iter()
                .map(|e| dico.automatique(e))
                .collect();
            let mut roles = vec![String::new(); dico.entites().len()];
            for (ancien, nouveau) in indices.iter().enumerate() {
                if let Some(i) = nouveau {
                    roles[*i] = std::mem::take(&mut p.roles[ancien])
                }
            }
            p.roles = roles;
            p.dico = dico;
            for v in &mut self.vues {
                for z in &mut v.zones {
                    if let Choix::Lier(k) = z.choix {
                        z.choix = indices[k].map_or(Choix::Auto, Choix::Lier);
                    }
                }
            }
        }
        self.invalider();
    }
    fn invalider(&mut self) {
        self.valide = false;
        self.titre.accepte = false;
        for v in &mut self.vues {
            v.verifiee = false;
            v.legende.accepte = false
        }
    }
    fn problemes(&self, i: usize) -> usize {
        let v = &self.vues[i];
        v.zones.iter().filter(|z| self.politique.ambigu(z)).count()
            + usize::from(v.legende.a_revoir())
            + usize::from(i == 0 && self.titre.a_revoir())
    }
    fn pret(&self) -> bool {
        !self.politique.interdit()
            && self
                .vues
                .iter()
                .enumerate()
                .all(|(i, v)| v.verifiee && self.problemes(i) == 0)
    }
    fn image(&self, i: usize, aplats: bool) -> Resultat<ImageRvba> {
        let v = &self.vues[i];
        let zones: Vec<_> = v
            .zones
            .iter()
            .map(|z| {
                let (libelle, role) = if aplats {
                    (String::new(), false)
                } else {
                    self.politique.substitution(&z.donnee, z.choix, z.doute)
                };
                Remplacement {
                    rect: z.rect,
                    lu: &z.donnee.valeur,
                    libelle,
                    role,
                }
            })
            .collect();
        composer(&v.base, &zones, tr().exemple.titre).map_err(erreur)
    }
}
#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Affichage {
    Original,
    Aplats,
    #[default]
    Exemples,
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Png,
    Guide,
    Film,
    Sauver,
    Charger,
}
#[derive(Default)]
pub(super) struct Travail {
    pub(super) demo: Option<Box<Atelier>>,
    reception: Option<mpsc::Receiver<Resultat<Serie>>>,
    serie: Option<Serie>,
    courant: usize,
    affichage: Affichage,
    texture: Option<egui::TextureHandle>,
    debut: Option<Pos2>,
    dialogue: Option<Dialogue<Action>>,
    message: String,
    zone: Option<usize>,
    zoom: bool,
    synthese: bool,
    progression: Arc<std::sync::atomic::AtomicUsize>,
    annule: Arc<AtomicBool>,
    total: usize,
}
impl Drop for Travail {
    fn drop(&mut self) {
        self.annule.store(true, Ordering::Release)
    }
}
pub(super) enum Suite {
    Fermer,
    Continuer,
    Film(Box<Atelier>),
}
