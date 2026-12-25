use super::*;
use std::collections::HashSet;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Systeme {
    Macos,
    Windows,
    Linux,
}
impl Systeme {
    pub fn facteur(self, d: crate::Densite) -> Option<f64> {
        let k = d.ppp() / if self == Self::Macos { 72. } else { 96. };
        let k = (k * 1000.).round() / 1000.;
        (0.01..=100.).contains(&k).then_some(k)
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct Contexte {
    pub systeme: Option<Systeme>,
    pub echelle: Option<f64>,
    pub theme: Option<String>,
    pub etat: Option<String>,
    /// Translation globale, en pixels de la nouvelle prise.
    pub decalage: [i32; 2],
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Propriete {
    Largeur,
    Hauteur,
    Distance,
    AlignementX,
    AlignementY,
    Rayon,
    Taille,
    Interligne,
    Base,
    Couleur,
    Contraste { usage: Usage, aaa: bool },
}
impl Propriete {
    pub fn longueur(self) -> bool {
        !matches!(self, Self::Couleur | Self::Contraste { .. })
    }
    pub fn estimation(self) -> bool {
        matches!(
            self,
            Self::Taille | Self::Rayon | Self::Base | Self::Interligne | Self::Contraste { .. }
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Unite {
    Px,
    Logique,
    Canal,
    Rapport,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Exception {
    pub systeme: Option<Systeme>,
    pub theme: Option<String>,
    pub etat: Option<String>,
    pub attendu: f64,
    pub tolerance: f64,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Regle {
    pub id: String,
    pub composant: String,
    pub active: bool,
    pub propriete: Propriete,
    pub a: Position,
    pub b: Position,
    pub echelle: Option<f64>,
    pub unite: Unite,
    pub attendu: f64,
    pub tolerance: f64,
    pub teinte: Option<Couleur>,
    pub origine: String,
    pub reference: Option<String>,
    #[serde(default)]
    pub exceptions: Vec<Exception>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Projet {
    pub format: String,
    pub version: u32,
    pub projet: String,
    pub revision: u64,
    pub regles: Vec<Regle>,
}
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Exact,
    Tolere,
    Ecart,
    NonVerifie,
}
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Motif {
    Conforme,
    DansTolerance,
    HorsTolerance,
    Source,
    Contexte,
    Densite,
    Masque,
    HorsChamp,
    Ambigu,
    Absent,
    Conflit,
    Indetermine,
}
impl Motif {
    /// Ce que le schéma d'un contrôle incomplet donne à lire à la place de la mesure, en
    /// anglais si `en`.
    pub(super) fn incomplet(self, en: bool) -> String {
        let choisir = |fr, anglais| if en { anglais } else { fr };
        let titre = choisir("Contrôle incomplet", "Incomplete check");
        let raison = match self {
            Motif::Source => choisir("prise absente ou illisible", "missing or unreadable image"),
            Motif::Contexte => choisir(
                "système, thème ou état non précisé",
                "system, theme or state not given",
            ),
            Motif::Densite => choisir("échelle de la prise inconnue", "unknown image scale"),
            Motif::Masque => choisir("zone masquée", "masked area"),
            Motif::HorsChamp => choisir("zone hors de la capture", "area outside the screenshot"),
            Motif::Ambigu => choisir("plusieurs repères possibles", "multiple possible guides"),
            Motif::Absent => choisir("repère introuvable", "missing guide"),
            Motif::Conflit => choisir("exceptions en conflit", "conflicting exceptions"),
            Motif::Indetermine => choisir("valeur non déterminée", "undetermined value"),
            Motif::Conforme | Motif::DansTolerance | Motif::HorsTolerance => return titre.into(),
        };
        format!("{titre} · {raison}")
    }
}
#[derive(Clone, Debug, Serialize)]
pub struct Resultat {
    pub id: String,
    pub composant: String,
    pub propriete: Propriete,
    pub estime: bool,
    pub unite: Unite,
    pub attendu: f64,
    pub tolerance: f64,
    pub exception: Option<usize>,
    pub mesure: Option<f64>,
    pub pixels: Option<f64>,
    pub observee: Option<Couleur>,
    pub fond: Option<Couleur>,
    pub teinte: Option<Couleur>,
    pub points: Option<[Position; 2]>,
    pub verdict: Verdict,
    pub motif: Motif,
}
#[derive(Clone, Debug, Serialize)]
pub struct Revue {
    pub format: &'static str,
    pub version: u32,
    pub projet: String,
    pub revision: u64,
    pub empreinte: String,
    pub source: usize,
    pub contexte: Contexte,
    pub resultats: Vec<Resultat>,
}
impl Revue {
    pub fn code(&self) -> u8 {
        if self.resultats.is_empty()
            || self
                .resultats
                .iter()
                .any(|r| r.verdict == Verdict::NonVerifie)
        {
            1
        } else if self.resultats.iter().any(|r| r.verdict == Verdict::Ecart) {
            3
        } else {
            0
        }
    }
}
fn valable(v: f64) -> bool {
    (0.0..=1e8).contains(&v)
}
fn echelle(k: f64) -> bool {
    (0.01..=100.).contains(&k)
}
fn nom(s: &str) -> bool {
    identifiant(s) && !crate::maquette::Operation::texte_sensible(s)
}
impl Projet {
    pub fn nouveau(projet: String) -> Self {
        Self {
            format: "capture-craft/regles".into(),
            version: 1,
            projet,
            revision: 1,
            regles: vec![],
        }
    }
    pub fn lire(s: &str) -> Option<Self> {
        let p: Self = serde_json::from_str(s).ok()?;
        p.valide().then_some(p)
    }
    pub fn valide(&self) -> bool {
        let mut ids = HashSet::new();
        self.format == "capture-craft/regles"
            && self.version == 1
            && nom(&self.projet)
            && self.revision > 0
            && !self.regles.is_empty()
            && self.regles.len() <= 1024
            && self.regles.iter().all(|r| r.valide() && ids.insert(&r.id))
    }
    pub fn verifier(
        &self,
        source: usize,
        observation: Option<&Observation>,
        contexte: Contexte,
    ) -> Option<Revue> {
        if !self.valide()
            || !contexte.echelle.is_none_or(echelle)
            || ![&contexte.theme, &contexte.etat]
                .into_iter()
                .flatten()
                .all(|s| nom(s))
        {
            return None;
        }
        let resultats = self
            .regles
            .iter()
            .filter(|r| r.active)
            .map(|r| r.verifier(observation, &contexte))
            .collect();
        Some(Revue {
            format: "capture-craft/revue",
            version: 1,
            projet: self.projet.clone(),
            revision: self.revision,
            empreinte: crate::empreinte_sha256(&serde_json::to_vec(self).ok()?),
            source,
            contexte,
            resultats,
        })
    }
}
impl Regle {
    pub fn valide(&self) -> bool {
        let cible = |v, t| {
            valable(v)
                && valable(t)
                && match self.propriete {
                    Propriete::Contraste { usage, aaa } => {
                        usage.seuil(aaa) == Some(v) && t == 0. && self.unite == Unite::Rapport
                    }
                    Propriete::Couleur => {
                        self.teinte.is_some() && self.unite == Unite::Canal && v == 0. && t <= 255.
                    }
                    _ => {
                        self.teinte.is_none()
                            && (self.unite == Unite::Px
                                || (self.unite == Unite::Logique && self.echelle.is_some()))
                    }
                }
        };
        nom(&self.id)
            && nom(&self.composant)
            && nom(&self.origine)
            && self.echelle.is_none_or(echelle)
            && self
                .reference
                .as_ref()
                .is_none_or(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
            && cible(self.attendu, self.tolerance)
            && self.exceptions.len() <= 64
            && self.exceptions.iter().all(|e| {
                cible(e.attendu, e.tolerance)
                    && (e.systeme.is_some() || e.theme.is_some() || e.etat.is_some())
                    && [&e.theme, &e.etat].into_iter().flatten().all(|s| nom(s))
            })
    }
    fn verifier(&self, o: Option<&Observation>, c: &Contexte) -> Resultat {
        let mut r = Resultat {
            id: self.id.clone(),
            composant: self.composant.clone(),
            propriete: self.propriete,
            estime: self.propriete.estimation(),
            unite: self.unite,
            attendu: self.attendu,
            tolerance: self.tolerance,
            exception: None,
            mesure: None,
            pixels: None,
            teinte: self.teinte,
            observee: None,
            fond: None,
            points: None,
            verdict: Verdict::NonVerifie,
            motif: Motif::Source,
        };
        match self.mesurer(o, c, &mut r) {
            Ok(m) => {
                r.mesure = Some(m);
                let ecart = if matches!(self.propriete, Propriete::Contraste { .. }) {
                    (r.attendu - m).max(0.)
                } else {
                    (r.attendu - m).abs()
                };
                (r.verdict, r.motif) = if ecart == 0. {
                    (Verdict::Exact, Motif::Conforme)
                } else if ecart <= r.tolerance {
                    (Verdict::Tolere, Motif::DansTolerance)
                } else {
                    (Verdict::Ecart, Motif::HorsTolerance)
                };
            }
            Err(m) => r.motif = m,
        }
        r
    }
    fn mesurer(
        &self,
        o: Option<&Observation>,
        c: &Contexte,
        r: &mut Resultat,
    ) -> Result<f64, Motif> {
        let o = o.ok_or(Motif::Source)?;
        if c.systeme.is_none() {
            return Err(Motif::Contexte);
        }
        for (i, e) in self.exceptions.iter().enumerate() {
            if e.systeme.is_some() && e.systeme != c.systeme {
                continue;
            }
            if e.etat.is_some() && c.etat.is_some() && e.etat != c.etat
                || e.theme.is_some() && c.theme.is_some() && e.theme != c.theme
            {
                continue;
            }
            if e.etat.is_some() && c.etat.is_none() || e.theme.is_some() && c.theme.is_none() {
                return Err(Motif::Contexte);
            }
            if r.exception.is_some() {
                return Err(Motif::Conflit);
            }
            r.exception = Some(i + 1);
            r.attendu = e.attendu;
            r.tolerance = e.tolerance;
        }
        let k = match self.echelle {
            Some(v) => c.echelle.ok_or(Motif::Densite)? / v,
            None => 1.,
        };
        let placer = |p: Position| -> Result<Position, Motif> {
            let v = |i: usize| {
                u32::try_from((p[i] as f64 * k).round() as i64 + i64::from(c.decalage[i]))
                    .map_err(|_| Motif::HorsChamp)
            };
            let q = [v(0)?, v(1)?];
            o.verifier_zone(RectPx {
                x: q[0],
                y: q[1],
                largeur: 1,
                hauteur: 1,
            })?;
            Ok(q)
        };
        let (mut a, mut b) = (placer(self.a)?, placer(self.b)?);
        r.points = Some([a, b]);
        let z = rectangle(a, b);
        let rayon = (4. * c.echelle.unwrap_or(1.)).round().clamp(2., 32.) as u32;
        use Propriete::*;
        let px = match self.propriete {
            Largeur | Hauteur | AlignementX | AlignementY | Distance => {
                let mut axes = vec![];
                if matches!(self.propriete, Largeur | AlignementX | Distance) {
                    axes.push(0)
                }
                if matches!(self.propriete, Hauteur | AlignementY | Distance) {
                    axes.push(1)
                }
                for axe in axes {
                    let taille = a[axe].abs_diff(b[axe]);
                    let r = if taille > 1 {
                        rayon.min((taille - 1) / 2)
                    } else {
                        rayon
                    };
                    a[axe] = o.bord(a, axe, r)?;
                    b[axe] = o.bord(b, axe, r)?;
                }
                r.points = Some([a, b]);
                let dx = f64::from(a[0].abs_diff(b[0]));
                let dy = f64::from(a[1].abs_diff(b[1]));
                match self.propriete {
                    Largeur | AlignementX => dx,
                    Hauteur | AlignementY => dy,
                    _ => dx.hypot(dy),
                }
            }
            Couleur => {
                let v = o.pixel(a).ok_or(Motif::Indetermine)?;
                r.observee = Some(v);
                return Ok(ecart(v, self.teinte.ok_or(Motif::Indetermine)?) as f64);
            }
            Contraste { .. } => {
                let x = o.pixel(a).ok_or(Motif::Indetermine)?;
                let y = o.pixel(b).ok_or(Motif::Indetermine)?;
                r.observee = Some(x);
                r.fond = Some(y);
                return contraste(x, y).ok_or(Motif::Indetermine);
            }
            Rayon => {
                o.verifier_zone(z)?;
                o.rayon(z).ok_or(Motif::Indetermine)?
            }
            Taille | Interligne | Base => {
                o.verifier_zone(z)?;
                let t = o.typographie(z).ok_or(Motif::Indetermine)?;
                match self.propriete {
                    Taille => t.taille().ok_or(Motif::Indetermine)?,
                    Interligne => t.interligne.ok_or(Motif::Indetermine)?,
                    _ => f64::from(t.base - z.y),
                }
            }
        };
        r.pixels = Some(px);
        Ok(if self.unite == Unite::Logique {
            px / c.echelle.ok_or(Motif::Densite)?
        } else {
            px
        })
    }
}
impl Observation {
    fn verifier_zone(&self, z: RectPx) -> Result<(), Motif> {
        if !contient(self.zone, z) {
            Err(Motif::HorsChamp)
        } else if !self.visible(z) {
            Err(Motif::Masque)
        } else {
            Ok(())
        }
    }
    fn bord(&self, p: Position, axe: usize, rayon: u32) -> Result<u32, Motif> {
        let mut candidats = self.bords(p, axe, rayon + 1);
        candidats.retain(|v| v.abs_diff(p[axe]) <= rayon);
        // Une seule transition est admise. Une seconde arête proche
        // pourrait appartenir à un autre bouton.
        match candidats.as_slice() {
            [x] => {
                let mut debut = p;
                debut[axe] = *x - 1;
                let mut fin = p;
                fin[axe] = *x + 1;
                self.verifier_zone(rectangle(debut, fin))?;
                self.verifier_zone(rectangle(p, debut))?;
                Ok(*x)
            }
            [] => Err(Motif::Absent),
            _ => Err(Motif::Ambigu),
        }
    }
}

/// Les mots d'un schéma, dans sa langue.
#[derive(Debug)]
struct Mots {
    verdict: &'static str,
    canal: &'static str,
    mesure: &'static str,
    cible: &'static str,
    incomplet: String,
}
impl Mots {
    fn de(verdict: Verdict, motif: Motif, en: bool) -> Self {
        let choisir = |fr, anglais| if en { anglais } else { fr };
        Self {
            verdict: match verdict {
                Verdict::Exact => choisir("Conforme", "Pass"),
                Verdict::Tolere => choisir("Écart toléré", "Within tolerance"),
                Verdict::Ecart => choisir("À corriger", "Needs correction"),
                Verdict::NonVerifie => choisir("Non vérifié", "Not checked"),
            },
            canal: choisir("Δ canal", "Δ channel"),
            mesure: choisir("Mesure", "Measured"),
            cible: choisir("Cible", "Target"),
            incomplet: motif.incomplet(en),
        }
    }
}

impl Resultat {
    /// Schéma de la paire observée, sans sous-image source, même dans
    /// les marges. La capture n'est nécessaire que pour l'inspection privée.
    /// Il s'écrit en anglais si `en`, sinon en français.
    pub fn schema(&self, systeme: Option<Systeme>, en: bool) -> Option<ImageRvba> {
        let (d, chargee) = self.schema_annote(systeme, en)?;
        chargee.aplatir(&d).ok()
    }
    fn schema_annote(
        &self,
        systeme: Option<Systeme>,
        en: bool,
    ) -> Option<(Document, OrigineChargee)> {
        use crate::comparaison::texte;
        let fond = Couleur::opaque(245, 248, 255);
        let encre = Couleur::opaque(18, 34, 60);
        let image =
            ImageRvba::new(700, 216, [fond.r, fond.v, fond.b, 255].repeat(700 * 216)).ok()?;
        let (origine, chargee) =
            OrigineChargee::en_memoire("controle.png", std::sync::Arc::new(image));
        let mut d = Document::de_l_origine(origine);
        let plateforme = match systeme {
            Some(Systeme::Macos) => "macOS",
            Some(Systeme::Windows) => "Windows",
            Some(Systeme::Linux) => "Linux",
            None => "?",
        };
        let mots = Mots::de(self.verdict, self.motif, en);
        let nombre = |v: f64| match en {
            true => format!("{v:.3}"),
            false => format!("{v:.3}").replace('.', ","),
        };
        d.annotations.push(texte(
            18.,
            12.,
            format!("{plateforme}  /  {}  /  {}", self.id, mots.verdict),
            16.,
            encre,
            None,
        ));
        let unite = match self.unite {
            Unite::Px => "px",
            Unite::Logique => "u",
            Unite::Canal => mots.canal,
            Unite::Rapport => ":1",
        };
        d.annotations.push(texte(
            18.,
            44.,
            format!(
                "{}  ·  {} {unite} ± {}",
                self.composant,
                nombre(self.attendu),
                nombre(self.tolerance)
            ),
            15.,
            encre,
            None,
        ));
        if let (Some([a, b]), Some(v)) = (self.points, self.mesure) {
            if let (Some(x), Some(y)) = (self.observee, self.fond.or(self.teinte)) {
                for (i, (c, role)) in [
                    (
                        x,
                        if self.fond.is_some() {
                            "A"
                        } else {
                            mots.mesure
                        },
                    ),
                    (y, if self.fond.is_some() { "B" } else { mots.cible }),
                ]
                .into_iter()
                .enumerate()
                {
                    let dx = 24. + i as f32 * 310.;
                    d.annotations.push(Annotation::Rectangle {
                        zone: crate::Rect {
                            x: dx,
                            y: 112.,
                            largeur: 56.,
                            hauteur: 36.,
                        },
                        trace: Some(Trace {
                            couleur: encre,
                            epaisseur: 1.,
                        }),
                        fond: Some(c),
                        ombre: false,
                        rotation: 0.,
                    });
                    d.annotations.push(texte(
                        dx + 72.,
                        120.,
                        format!("{role}  {c}"),
                        15.,
                        encre,
                        None,
                    ));
                }
            } else {
                let horizontal = a[0].abs_diff(b[0]) >= a[1].abs_diff(b[1]);
                let (de, vers) = if horizontal {
                    ([42, 128], [644, 128])
                } else {
                    ([346, 98], [346, 156])
                };
                d.cotes.push(Cote {
                    a: de,
                    b: vers,
                    c: de,
                    axe: Axe::Libre,
                    libelle: String::new(),
                    echelle: None,
                });
                // Une cote de schéma porte la valeur observée, pas la longueur du trait.
                let mut traits = d.cotes.pop()?.annotations(d.zone_gardee());
                traits.retain(|a| !matches!(a, Annotation::Texte { .. }));
                d.annotations.extend(traits);
            }
            d.annotations.push(texte(
                24.,
                78.,
                format!("A ({}, {})     B ({}, {})", a[0], a[1], b[0], b[1]),
                14.,
                encre,
                None,
            ));
            let correction = if self.verdict == Verdict::Ecart {
                format!("   →   {} {unite}", nombre(self.attendu))
            } else {
                String::new()
            };
            d.annotations.push(texte(
                24.,
                172.,
                format!("{} {unite}{correction}", nombre(v)),
                19.,
                encre,
                None,
            ));
        } else {
            d.annotations
                .push(texte(24., 105., mots.incomplet, 19., encre, None));
        }
        Some((d, chargee))
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Les nombres du schéma prennent la virgule en français. Un identifiant garde son point.
    #[test]
    fn le_schema_ecrit_ses_nombres_dans_sa_langue() {
        let r = Resultat {
            id: "marge_v1.2".into(),
            composant: "carte".into(),
            propriete: Propriete::Largeur,
            unite: Unite::Logique,
            attendu: 12.5,
            tolerance: 0.25,
            exception: None,
            points: Some([[10, 20], [38, 20]]),
            estime: false,
            mesure: Some(14.125),
            pixels: Some(28.),
            observee: None,
            fond: None,
            teinte: None,
            verdict: Verdict::Ecart,
            motif: Motif::HorsTolerance,
        };
        for (en, titre, attendu, lu) in [
            (
                false,
                "Linux  /  marge_v1.2  /  À corriger",
                "carte  ·  12,500 u ± 0,250",
                "14,125 u   →   12,500 u",
            ),
            (
                true,
                "Linux  /  marge_v1.2  /  Needs correction",
                "carte  ·  12.500 u ± 0.250",
                "14.125 u   →   12.500 u",
            ),
        ] {
            let (d, _) = r.schema_annote(Some(Systeme::Linux), en).unwrap();
            let textes: Vec<_> = (d.annotations.iter())
                .filter_map(|a| match a {
                    Annotation::Texte { texte, .. } => Some(texte.as_str()),
                    _ => None,
                })
                .collect();
            assert_eq!(textes, [titre, attendu, "A (10, 20)     B (38, 20)", lu]);
        }
    }

    #[test]
    fn le_schema_s_ecrit_dans_la_langue_demandee() {
        let verdicts = [
            Verdict::Exact,
            Verdict::Tolere,
            Verdict::Ecart,
            Verdict::NonVerifie,
        ];
        let titres = |en| verdicts.map(|v| Mots::de(v, Motif::Source, en).verdict);
        assert_eq!(
            titres(true),
            [
                "Pass",
                "Within tolerance",
                "Needs correction",
                "Not checked"
            ]
        );
        assert_eq!(
            titres(false),
            ["Conforme", "Écart toléré", "À corriger", "Non vérifié"]
        );
        let m = Mots::de(Verdict::NonVerifie, Motif::HorsChamp, true);
        assert_eq!(
            [m.canal, m.mesure, m.cible],
            ["Δ channel", "Measured", "Target"]
        );
        assert_eq!(
            m.incomplet,
            "Incomplete check · area outside the screenshot"
        );
        // Le motif se lit, au lieu du nom que lui donne le code.
        let m = Mots::de(Verdict::NonVerifie, Motif::HorsChamp, false);
        assert_eq!(m.incomplet, "Contrôle incomplet · zone hors de la capture");
    }
}
