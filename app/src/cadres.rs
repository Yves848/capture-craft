//! Les styles de cadre de l'éditeur (issue #18), sans egui : chacun n'est qu'un réglage du
//! cadre du cœur — bord, bordure, ombre, marge, fond —, et le document n'en garde que le
//! résultat. Les noms des styles appartiennent à l'éditeur ; le format ne les connaît pas, et
//! un style peut changer d'allure sans qu'un document change de sens.
//!
//! Les mesures se donnent en points d'écran, comme les traits : `echelle`, les pixels de
//! l'image par point, les convertit. Une capture Retina a donc un filet aussi visible qu'une
//! capture ordinaire.

use ccraft_coeur::{
    Bord, Bordure, Cadre, CadreDOffice, Cote, Couleur, Degrade, Densite, Document, Ombre, Relief,
    Sens, StyleDuCadre, TailleDuCadre,
};

use crate::langue::tr;
use crate::modele::Taille;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Aucun,
    /// Un trait autour de la capture.
    Filet,
    /// La capture flotte au-dessus de la page.
    Ombre,
    /// Des bords arrachés : un extrait d'un écran plus grand.
    Dechire,
    /// Un cadre en biseau, saillant ou en creux.
    Relief,
    /// Une large marge colorée, la capture posée dessus.
    PassePartout,
    /// La capture posée sur un fond dégradé, ses coins arrondis, une ombre douce : la
    /// vitrine d'une notice ou d'une page de présentation (issue #44).
    Fond,
}

impl Style {
    pub const TOUS: [Style; 7] = [
        Style::Aucun,
        Style::Filet,
        Style::Ombre,
        Style::Dechire,
        Style::Relief,
        Style::PassePartout,
        Style::Fond,
    ];

    /// Les styles qu'on peut poser d'office sur chaque capture : la configuration (version
    /// 5, figée par la 0.6.0) ne connaît pas le fond dégradé.
    pub const D_OFFICE: [Style; 6] = [
        Style::Aucun,
        Style::Filet,
        Style::Ombre,
        Style::Dechire,
        Style::Relief,
        Style::PassePartout,
    ];

    /// Ce que le style fait, et à quoi il sert : l'infobulle de son bouton.
    pub fn description(self) -> &'static str {
        let c = &tr().cadres;
        match self {
            Style::Aucun => c.sans_cadre,
            Style::Filet => c.filet,
            Style::Ombre => c.ombre,
            Style::Dechire => c.dechire,
            Style::Relief => c.relief,
            Style::PassePartout => c.passe_partout,
            Style::Fond => c.fond,
        }
    }

    fn couleur(self) -> Couleur {
        match self {
            Style::Relief => COULEURS_DU_CADRE[4],
            Style::PassePartout => COULEURS_DU_CADRE[3],
            _ => COULEURS_DU_CADRE[0],
        }
    }

    /// Les réglages qui agissent sur ce style : la barre ne montre que ceux-là.
    pub fn options(self) -> Options {
        let rien = Options {
            couleur: false,
            taille: false,
            coins: false,
            fond: false,
            cotes: false,
            relief: false,
            degrade: false,
        };
        match self {
            Style::Aucun => rien,
            Style::Filet => Options {
                couleur: true,
                taille: true,
                coins: true,
                ..rien
            },
            Style::Ombre => Options {
                taille: true,
                coins: true,
                fond: true,
                ..rien
            },
            Style::Dechire => Options {
                taille: true,
                fond: true,
                cotes: true,
                ..rien
            },
            Style::Relief => Options {
                couleur: true,
                taille: true,
                coins: true,
                relief: true,
                ..rien
            },
            Style::PassePartout => Options {
                couleur: true,
                taille: true,
                ..rien
            },
            Style::Fond => Options {
                degrade: true,
                taille: true,
                coins: true,
                ..rien
            },
        }
    }

    /// Le nom de la `n`-ième taille de ce style, la plus petite d'abord.
    pub fn taille(self, n: usize) -> &'static str {
        let c = &tr().cadres;
        let noms = match self {
            Style::Filet => c.tailles_du_filet,
            Style::Ombre => c.tailles_de_l_ombre,
            Style::Dechire => c.tailles_de_la_dechirure,
            Style::Relief => c.tailles_du_relief,
            Style::PassePartout => c.tailles_du_passe_partout,
            Style::Fond => c.tailles_du_fond,
            Style::Aucun => ["", "", ""],
        };
        noms[n.min(2)]
    }
}

/// Ce qu'un style laisse régler.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    pub couleur: bool,
    pub taille: bool,
    pub coins: bool,
    pub fond: bool,
    pub cotes: bool,
    pub relief: bool,
    /// Le dégradé du fond, parmi ceux de [`degrades`].
    pub degrade: bool,
}

/// Les couleurs d'un cadre : des neutres d'abord — un cadre accompagne la capture, il ne
/// l'annote pas —, puis le bois d'un cadre en relief, et le bleu de l'interface. Six, pas
/// sept comme celles des annotations : la barre du cadre tient ainsi dans la fenêtre la
/// plus étroite.
const COULEURS_DU_CADRE: [Couleur; 6] = [
    Couleur::opaque(0x8e, 0x93, 0x9b),
    Couleur::opaque(0x11, 0x11, 0x11),
    Couleur::opaque(0xff, 0xff, 0xff),
    Couleur::opaque(0xf4, 0xf1, 0xea),
    Couleur::opaque(0x8a, 0x6a, 0x4f),
    Couleur::opaque(0x00, 0x90, 0xff),
];

/// Les couleurs d'un cadre, et leur nom dans la langue de l'interface.
pub fn palette_du_cadre() -> [(&'static str, Couleur); 6] {
    let c = &tr().couleurs;
    let noms = [c.gris, c.noir, c.blanc, c.creme, c.bois, c.bleu];
    std::array::from_fn(|i| (noms[i], COULEURS_DU_CADRE[i]))
}

const BLANC: Couleur = Couleur::opaque(0xff, 0xff, 0xff);

/// Les dégradés d'un fond : quatre vifs, pour une page de présentation, et deux sobres —
/// clair et sombre — pour une notice qui s'imprime. Six, comme les couleurs d'un cadre : la
/// barre tient dans la fenêtre la plus étroite. Tous descendent vers la droite : la lumière
/// vient d'en haut à gauche, comme celle de l'ombre.
const DEGRADES: [&[Couleur]; 6] = [
    // Aurore : indigo, violet, rose.
    &[
        Couleur::opaque(0x63, 0x66, 0xf1),
        Couleur::opaque(0xa8, 0x55, 0xf7),
        Couleur::opaque(0xec, 0x48, 0x99),
    ],
    // Lagon : cyan, bleu.
    &[
        Couleur::opaque(0x22, 0xd3, 0xee),
        Couleur::opaque(0x3b, 0x82, 0xf6),
    ],
    // Pêche : abricot, rose.
    &[
        Couleur::opaque(0xfd, 0xba, 0x74),
        Couleur::opaque(0xf4, 0x72, 0xb6),
    ],
    // Menthe : vert d'eau, sarcelle.
    &[
        Couleur::opaque(0x6e, 0xe7, 0xb7),
        Couleur::opaque(0x14, 0xb8, 0xa6),
    ],
    // Brume : deux gris bleutés très clairs.
    &[
        Couleur::opaque(0xf1, 0xf5, 0xf9),
        Couleur::opaque(0xcb, 0xd5, 0xe1),
    ],
    // Ardoise : deux gris bleutés profonds.
    &[
        Couleur::opaque(0x47, 0x55, 0x69),
        Couleur::opaque(0x0f, 0x17, 0x2a),
    ],
];

/// Le dégradé de fond de rang `n`.
fn degrade(n: usize) -> Degrade {
    Degrade {
        couleurs: DEGRADES[n.min(DEGRADES.len() - 1)].to_vec(),
        sens: Sens::BasDroite,
    }
}

/// Les dégradés d'un fond, et leur nom dans la langue de l'interface.
pub fn degrades() -> [(&'static str, &'static [Couleur]); 6] {
    let noms = tr().cadres.degrades;
    std::array::from_fn(|i| (noms[i], DEGRADES[i]))
}

/// Les côtés d'un bord déchiré, dans l'ordre de [`Cote::TOUS`] : haut, droite, bas, gauche.
pub const COTES: [Cote; 4] = Cote::TOUS;

/// Le style choisi, et ses réglages.
#[derive(Clone, Debug, PartialEq)]
pub struct ReglagesCadre {
    pub style: Style,
    pub couleur: Couleur,
    pub taille: Taille,
    /// Les coins arrondis.
    pub coins: bool,
    /// Un fond blanc sous la marge, plutôt que transparent.
    pub fond_blanc: bool,
    /// Les côtés déchirés : haut, droite, bas, gauche.
    pub cotes: [bool; 4],
    /// Un relief en creux plutôt que saillant.
    pub creux: bool,
    /// Le dégradé d'un fond : l'un de [`degrades`], ou celui, écrit à la main, du document
    /// ouvert — gardé tel quel quand on change la marge.
    pub degrade: Degrade,
}

impl Default for ReglagesCadre {
    fn default() -> Self {
        ReglagesCadre {
            style: Style::Aucun,
            couleur: Style::Filet.couleur(),
            taille: Taille::Moyenne,
            coins: true,
            fond_blanc: false,
            cotes: [false, false, true, false],
            creux: false,
            degrade: degrade(0),
        }
    }
}

/// Les mesures de chaque style, en points, de la plus petite taille à la plus grande.
const FILET: [f32; 3] = [1.0, 2.0, 4.0];
const RELIEF: [f32; 3] = [6.0, 12.0, 20.0];
const PROFONDEUR: [f32; 3] = [5.0, 9.0, 14.0];
const MARGE: [f32; 3] = [16.0, 32.0, 56.0];
/// La marge d'un fond : plus large que celle d'un passe-partout, le dégradé doit se voir.
const MARGE_DU_FOND: [f32; 3] = [24.0, 48.0, 80.0];
/// L'ombre : son flou, sa chute, son opacité.
const OMBRE: [(f32, f32, u8); 3] = [(12.0, 3.0, 0x40), (24.0, 8.0, 0x59), (40.0, 14.0, 0x73)];

/// Le rayon des coins des fenêtres du système, en points : 16 sous macOS — relevé sur
/// macOS 27, `_cornerRadius` des fenêtres titrées, avec ou sans barre d'outils —, 8 sous
/// Windows 11 — celui de `DWMWCP_ROUND` —, 12 ailleurs, comme les fenêtres de libadwaita.
/// Hyprland dit le sien : `plateforme::rayon_des_fenetres`.
pub const RAYON_DES_FENETRES: f32 = if cfg!(target_os = "macos") {
    16.0
} else if cfg!(target_os = "windows") {
    8.0
} else {
    12.0
};

/// L'ombre d'une fenêtre détourée : flou et chute en points, opacité.
const OMBRE_DE_FENETRE: (f32, f32, u8) = (32.0, 12.0, 0x66);

/// Les pixels d'une capture par point de son écran, d'après la densité qu'elle dit : 2 pour
/// une capture Retina ; 1 pour celle qui n'en dit aucune.
pub fn echelle_de_la_capture(densite: Option<Densite>) -> f32 {
    densite.map_or(1.0, |d| (d.ppp() / crate::plateforme::PPP_DE_BASE) as f32)
}

/// Le cadre d'une fenêtre capturée (issue #41) : ses coins arrondis au `rayon` des fenêtres
/// du système, en points, sans rien dessous — le bureau que l'écran figé montrait aux coins
/// disparaît —, et une ombre portée, dans une marge transparente qu'elle élargit d'elle-même.
/// `echelle` : les pixels de l'image par point. Le cadre est dans le document : l'éditeur le
/// change ou le retire, et l'original reste la découpe de l'écran figé (ADR 0013).
pub fn de_fenetre(rayon: f32, echelle: f32) -> Cadre {
    let px = |points: f32| (points * echelle).round().max(1.0) as u32;
    let (flou, chute, opacite) = OMBRE_DE_FENETRE;
    Cadre {
        bord: Bord::Arrondi { rayon: px(rayon) },
        ombre: Some(Ombre {
            couleur: Couleur {
                r: 0,
                v: 0,
                b: 0,
                a: opacite,
            },
            flou: px(flou),
            decalage: [0, px(chute) as i32],
        }),
        ..Cadre::default()
    }
}

fn indice(taille: Taille) -> usize {
    match taille {
        Taille::Fine => 0,
        Taille::Moyenne => 1,
        Taille::Grande => 2,
    }
}

/// La taille dont la mesure, en pixels, est la plus proche de `pixels`.
fn la_plus_proche(mesures: [f32; 3], pixels: u32, echelle: f32) -> Taille {
    let ecart = |n: usize| (mesures[n] * echelle - pixels as f32).abs();
    let n = (0..3)
        .min_by(|a, b| ecart(*a).total_cmp(&ecart(*b)))
        .unwrap_or(1);
    Taille::TOUTES[n]
}

/// Ce que la configuration pose sur une capture rangée : le détourage d'une fenêtre prise
/// (issue #41), le cadre de chaque capture (issue #42).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Habillage {
    pub detourer: bool,
    pub cadre: Option<ReglagesCadre>,
}

impl Habillage {
    /// Une fenêtre prise détourée, sans cadre d'office : le défaut de la configuration.
    #[cfg(test)]
    pub fn detoure() -> Habillage {
        Habillage {
            detourer: true,
            cadre: None,
        }
    }

    pub fn de(configuration: &ccraft_coeur::Configuration) -> Habillage {
        Habillage {
            detourer: configuration.fenetres_detourees,
            cadre: configuration.cadre.as_ref().map(ReglagesCadre::d_office),
        }
    }
}

/// Le cadre d'une capture au rangement (issues #41 et #42) : celui posé d'office, composé
/// avec celui d'une fenêtre détourée. Le cadre d'office garde les coins arrondis de la
/// fenêtre — sauf une déchirure, qui fait ses propres bords — et l'ombre de la fenêtre, s'il
/// n'en pose pas une à lui. Sa bordure, sa marge et son fond restent les siens.
pub fn composer(d_office: Option<Cadre>, fenetre: Option<Cadre>) -> Option<Cadre> {
    match (d_office, fenetre) {
        (Some(mut cadre), Some(fenetre)) => {
            if !matches!(cadre.bord, Bord::Dechire { .. }) {
                cadre.bord = fenetre.bord;
            }
            if cadre.ombre.is_none() {
                cadre.ombre = fenetre.ombre;
            }
            Some(cadre)
        }
        (d_office, fenetre) => d_office.or(fenetre),
    }
}

/// La graine de la déchirure d'une capture : tirée de l'empreinte de son image, elle reste la
/// même d'un réglage à l'autre — la déchirure ne change pas de dents quand on change sa
/// profondeur — et diffère d'une capture à l'autre.
pub fn graine(document: &Document) -> u32 {
    u32::from_str_radix(document.origine.sha256.get(..8).unwrap_or("0"), 16).unwrap_or(0)
}

impl ReglagesCadre {
    /// Les réglages qu'écrit la configuration pour le cadre posé d'office (issue #42) : ce
    /// qu'elle ne dit pas — la couleur, les côtés — prend la valeur du style.
    pub fn d_office(cadre: &CadreDOffice) -> ReglagesCadre {
        let style = match cadre.style {
            StyleDuCadre::Filet => Style::Filet,
            StyleDuCadre::Ombre => Style::Ombre,
            StyleDuCadre::Dechire => Style::Dechire,
            StyleDuCadre::Relief => Style::Relief,
            StyleDuCadre::PassePartout => Style::PassePartout,
        };
        let du_style = ReglagesCadre::default().vers(style);
        ReglagesCadre {
            style,
            couleur: cadre.couleur.unwrap_or(du_style.couleur),
            taille: match cadre.taille {
                TailleDuCadre::Fine => Taille::Fine,
                TailleDuCadre::Moyenne => Taille::Moyenne,
                TailleDuCadre::Grande => Taille::Grande,
            },
            coins: cadre.coins,
            fond_blanc: cadre.fond_blanc,
            cotes: if cadre.cotes.is_empty() {
                du_style.cotes
            } else {
                COTES.map(|c| cadre.cotes.contains(&c))
            },
            creux: cadre.creux,
            degrade: du_style.degrade,
        }
    }

    /// Ce que la configuration garde de ces réglages pour les poser d'office ; rien sans
    /// cadre — ni avec un fond dégradé, qu'elle ne connaît pas : la fenêtre des réglages ne
    /// le propose pas.
    pub fn vers_la_configuration(&self) -> Option<CadreDOffice> {
        let style = match self.style {
            Style::Aucun | Style::Fond => return None,
            Style::Filet => StyleDuCadre::Filet,
            Style::Ombre => StyleDuCadre::Ombre,
            Style::Dechire => StyleDuCadre::Dechire,
            Style::Relief => StyleDuCadre::Relief,
            Style::PassePartout => StyleDuCadre::PassePartout,
        };
        Some(CadreDOffice {
            style,
            taille: match self.taille {
                Taille::Fine => TailleDuCadre::Fine,
                Taille::Moyenne => TailleDuCadre::Moyenne,
                Taille::Grande => TailleDuCadre::Grande,
            },
            couleur: Some(self.couleur),
            coins: self.coins,
            fond_blanc: self.fond_blanc,
            creux: self.creux,
            cotes: COTES
                .iter()
                .zip(self.cotes)
                .filter(|(_, choisi)| *choisi)
                .map(|(c, _)| *c)
                .collect(),
        })
    }

    /// Le rang du dégradé choisi dans [`degrades`] ; aucun pour un dégradé écrit à la main,
    /// que la barre ne montre pas choisi.
    pub fn degrade_choisi(&self) -> Option<usize> {
        (0..DEGRADES.len()).find(|&n| degrade(n) == self.degrade)
    }

    /// Choisit le dégradé de rang `n` dans [`degrades`].
    pub fn choisir_le_degrade(&mut self, n: usize) {
        if n < DEGRADES.len() {
            self.degrade = degrade(n);
        }
    }

    /// Les réglages au choix d'un autre style : sa couleur par défaut, le reste gardé.
    pub fn vers(&self, style: Style) -> ReglagesCadre {
        let mut suivants = self.clone();
        if style != self.style {
            suivants.couleur = style.couleur();
        }
        suivants.style = style;
        suivants
    }

    /// Le cadre que donnent ces réglages, pour une image à `echelle` pixels par point.
    pub fn cadre(&self, echelle: f32, graine: u32) -> Option<Cadre> {
        let px = |points: f32| ((points * echelle.max(0.25)).round() as u32).max(1);
        let n = indice(self.taille);
        let coins = |rayon: f32| {
            if self.coins {
                Bord::Arrondi { rayon: px(rayon) }
            } else {
                Bord::Droit
            }
        };
        let fond = self.fond_blanc.then_some(BLANC);
        let noire = |a: u8| Couleur {
            r: 0,
            v: 0,
            b: 0,
            a,
        };
        Some(match self.style {
            Style::Aucun => return None,
            Style::Filet => Cadre {
                bord: coins(8.0),
                bordure: Some(Bordure {
                    couleur: self.couleur,
                    epaisseur: px(FILET[n]),
                    relief: None,
                }),
                ..Cadre::default()
            },
            Style::Ombre => {
                let (flou, chute, opacite) = OMBRE[n];
                Cadre {
                    bord: coins(10.0),
                    ombre: Some(Ombre {
                        couleur: noire(opacite),
                        flou: px(flou),
                        decalage: [0, px(chute) as i32],
                    }),
                    fond,
                    ..Cadre::default()
                }
            }
            Style::Dechire => {
                let mut cotes: Vec<Cote> = COTES
                    .iter()
                    .zip(self.cotes)
                    .filter(|(_, choisi)| *choisi)
                    .map(|(c, _)| *c)
                    .collect();
                if cotes.is_empty() {
                    cotes.push(Cote::Bas);
                }
                let profondeur = px(PROFONDEUR[n]);
                Cadre {
                    bord: Bord::Dechire {
                        cotes,
                        profondeur,
                        pas: (profondeur * 3 / 2).max(2),
                        graine,
                    },
                    // Une ombre légère : le papier se détache de la page.
                    ombre: Some(Ombre {
                        couleur: noire(0x50),
                        flou: px(6.0),
                        decalage: [px(1.0) as i32, px(2.0) as i32],
                    }),
                    fond,
                    ..Cadre::default()
                }
            }
            Style::Relief => Cadre {
                bord: coins(6.0),
                bordure: Some(Bordure {
                    couleur: self.couleur,
                    epaisseur: px(RELIEF[n]),
                    relief: Some(if self.creux {
                        Relief::Creux
                    } else {
                        Relief::Saillant
                    }),
                }),
                ..Cadre::default()
            },
            Style::PassePartout => Cadre {
                ombre: Some(Ombre {
                    couleur: noire(0x38),
                    flou: px(8.0),
                    decalage: [0, px(2.0) as i32],
                }),
                marge: px(MARGE[n]),
                fond: Some(self.couleur),
                ..Cadre::default()
            },
            Style::Fond => Cadre {
                bord: coins(10.0),
                ombre: Some(Ombre {
                    couleur: noire(0x52),
                    flou: px(MARGE_DU_FOND[n] / 2.0),
                    decalage: [0, px(MARGE_DU_FOND[n] / 6.0) as i32],
                }),
                marge: px(MARGE_DU_FOND[n]),
                degrade: Some(self.degrade.clone()),
                ..Cadre::default()
            },
        })
    }

    /// Les réglages qui expliquent le cadre d'un document — à l'ouverture, après une
    /// annulation —, au mieux : le cadre lui-même reste tel qu'écrit tant qu'on ne touche pas
    /// aux réglages. `avant` donne ce que le cadre ne dit pas : la couleur choisie pour un
    /// autre style, les côtés d'une déchirure qu'il n'a pas.
    pub fn reconnaitre(cadre: Option<&Cadre>, echelle: f32, avant: &ReglagesCadre) -> Self {
        let mut r = avant.clone();
        let Some(cadre) = cadre else {
            r.style = Style::Aucun;
            return r;
        };
        r.style = style_de(cadre);
        let options = r.style.options();
        if options.coins {
            r.coins = matches!(cadre.bord, Bord::Arrondi { .. });
        }
        if options.fond {
            r.fond_blanc = cadre.fond == Some(BLANC);
        }
        match (r.style, &cadre.bord, cadre.bordure) {
            (
                Style::Dechire,
                Bord::Dechire {
                    cotes, profondeur, ..
                },
                _,
            ) => {
                r.cotes = COTES.map(|c| cotes.contains(&c));
                r.taille = la_plus_proche(PROFONDEUR, *profondeur, echelle);
            }
            (Style::Relief, _, Some(bordure)) => {
                r.couleur = bordure.couleur;
                r.creux = bordure.relief == Some(Relief::Creux);
                r.taille = la_plus_proche(RELIEF, bordure.epaisseur, echelle);
            }
            (Style::Filet, _, Some(bordure)) => {
                r.couleur = bordure.couleur;
                r.taille = la_plus_proche(FILET, bordure.epaisseur, echelle);
            }
            (Style::PassePartout, _, _) => {
                r.couleur = cadre.fond.unwrap_or(r.couleur);
                r.taille = la_plus_proche(MARGE, cadre.marge, echelle);
            }
            (Style::Ombre, _, _) => {
                let flou = cadre.ombre.map_or(0, |o| o.flou);
                r.taille = la_plus_proche(OMBRE.map(|(f, _, _)| f), flou, echelle);
            }
            (Style::Fond, _, _) => {
                r.taille = la_plus_proche(MARGE_DU_FOND, cadre.marge, echelle);
                if let Some(d) = &cadre.degrade {
                    r.degrade = d.clone();
                }
            }
            _ => {}
        }
        r
    }
}

/// Le style le plus proche d'un cadre : celui qui l'a fait, s'il vient de l'éditeur.
fn style_de(cadre: &Cadre) -> Style {
    if cadre.degrade.is_some() {
        return Style::Fond;
    }
    match (&cadre.bord, cadre.bordure) {
        (Bord::Dechire { .. }, _) => Style::Dechire,
        (_, Some(b)) if b.relief.is_some() => Style::Relief,
        (_, Some(_)) => Style::Filet,
        _ if cadre.marge > 0 => Style::PassePartout,
        _ if cadre.ombre.is_some() => Style::Ombre,
        _ if cadre.fond.is_some() => Style::PassePartout,
        // Un cadre qui ne fait que découper le bord : le filet en est le plus proche.
        _ => Style::Filet,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ccraft_coeur::{ImageRvba, encoder_png};

    fn document() -> Document {
        let png =
            encoder_png(&ImageRvba::new(300, 200, [90; 4].repeat(300 * 200)).unwrap()).unwrap();
        Document::nouveau("capture.png", &png).unwrap().0
    }

    fn tous_les_reglages() -> Vec<ReglagesCadre> {
        let mut tous = Vec::new();
        for style in Style::TOUS {
            for taille in Taille::TOUTES {
                for coins in [false, true] {
                    for fond_blanc in [false, true] {
                        for creux in [false, true] {
                            tous.push(ReglagesCadre {
                                style,
                                taille,
                                coins,
                                fond_blanc,
                                creux,
                                ..ReglagesCadre::default().vers(style)
                            });
                        }
                    }
                }
            }
        }
        tous
    }

    /// Les réglages du cadre posé d'office passent par la configuration sans rien perdre, à
    /// chaque style et chaque réglage ; sans cadre, la configuration n'écrit rien.
    #[test]
    fn le_cadre_d_office_se_relit_tel_que_regle() {
        for reglages in tous_les_reglages() {
            match reglages.vers_la_configuration() {
                // Le fond dégradé n'est pas dans la configuration : elle ne connaît pas `degrade`
                // (ADR 0037).
                None => assert!(
                    matches!(reglages.style, Style::Aucun | Style::Fond),
                    "{reglages:?}"
                ),
                Some(ecrit) => assert_eq!(ReglagesCadre::d_office(&ecrit), reglages),
            }
        }
        // Les côtés tous retirés se relisent au bas : c'est ce que dessine la déchirure.
        let sans_cote = ReglagesCadre {
            cotes: [false; 4],
            ..ReglagesCadre::default().vers(Style::Dechire)
        };
        let relu = ReglagesCadre::d_office(&sans_cote.vers_la_configuration().unwrap());
        assert_eq!(relu.cotes, [false, false, true, false]);
        // Sans couleur écrite, celle du style : le bois du relief.
        let sans_couleur = CadreDOffice {
            couleur: None,
            ..ReglagesCadre::default()
                .vers(Style::Relief)
                .vers_la_configuration()
                .unwrap()
        };
        assert_eq!(
            ReglagesCadre::d_office(&sans_couleur).couleur,
            ReglagesCadre::default().vers(Style::Relief).couleur
        );
    }

    /// L'habillage d'une capture est celui de la configuration : son détourage et son cadre
    /// d'office, lu comme l'éditeur le montre.
    #[test]
    fn l_habillage_suit_la_configuration() {
        let defaut = Habillage::de(&ccraft_coeur::Configuration::default());
        assert_eq!(defaut, Habillage::detoure());
        let relief = ReglagesCadre::default().vers(Style::Relief);
        let configuration = ccraft_coeur::Configuration {
            fenetres_detourees: false,
            cadre: relief.vers_la_configuration(),
            ..ccraft_coeur::Configuration::default()
        };
        assert_eq!(
            Habillage::de(&configuration),
            Habillage {
                detourer: false,
                cadre: Some(relief),
            }
        );
    }

    /// Sur une fenêtre détourée, le cadre d'office prend ses coins arrondis et, s'il n'en a
    /// pas, son ombre ; il garde sa bordure, sa marge, son fond. Une déchirure garde ses bords.
    /// Seul, chacun des deux reste lui-même.
    #[test]
    fn le_cadre_d_office_se_compose_avec_la_fenetre() {
        let fenetre = de_fenetre(RAYON_DES_FENETRES, 2.0);
        let regle = |style: Style| {
            ReglagesCadre {
                coins: false,
                fond_blanc: true,
                ..ReglagesCadre::default().vers(style)
            }
            .cadre(2.0, 7)
            .unwrap()
        };

        let filet = regle(Style::Filet);
        let compose = composer(Some(filet.clone()), Some(fenetre.clone())).unwrap();
        assert_eq!(compose.bord, fenetre.bord);
        assert_eq!(compose.ombre, fenetre.ombre);
        assert_eq!(compose.bordure, filet.bordure);

        let passe_partout = regle(Style::PassePartout);
        let compose = composer(Some(passe_partout.clone()), Some(fenetre.clone())).unwrap();
        assert_eq!(compose.bord, fenetre.bord);
        assert_eq!(compose.ombre, passe_partout.ombre);
        assert_eq!(
            (compose.marge, compose.fond),
            (passe_partout.marge, passe_partout.fond)
        );

        let dechire = regle(Style::Dechire);
        let compose = composer(Some(dechire.clone()), Some(fenetre.clone())).unwrap();
        assert_eq!(compose, dechire);

        assert_eq!(composer(Some(filet.clone()), None), Some(filet));
        assert_eq!(composer(None, Some(fenetre.clone())), Some(fenetre));
        assert_eq!(composer(None, None), None);
    }

    /// Le cadre d'une fenêtre suit la densité de la capture : à 2×, ses coins, son flou et
    /// sa chute doublent. Il n'a ni fond, ni marge, ni bordure — ce qui sort des coins est
    /// transparent, et la marge n'est que celle de l'ombre. Le cœur le rend, autour de la
    /// plus petite fenêtre comme d'une grande.
    #[test]
    fn le_cadre_d_une_fenetre_suit_la_densite_et_se_rend() {
        let base = crate::plateforme::PPP_DE_BASE;
        assert_eq!(echelle_de_la_capture(None), 1.0);
        let retina = echelle_de_la_capture(Densite::depuis_ppp(base * 2.0));
        assert!((retina - 2.0).abs() < 0.01, "{retina}");

        let simple = de_fenetre(RAYON_DES_FENETRES, 1.0);
        let double = de_fenetre(RAYON_DES_FENETRES, retina);
        let rayon = RAYON_DES_FENETRES as u32;
        assert_eq!(simple.bord, Bord::Arrondi { rayon });
        assert_eq!(double.bord, Bord::Arrondi { rayon: 2 * rayon });
        let (o1, o2) = (simple.ombre.unwrap(), double.ombre.unwrap());
        assert!(o1.flou > 0 && o1.decalage[1] > 0, "{o1:?}");
        assert_eq!(o2.flou, 2 * o1.flou);
        assert_eq!(o2.decalage, [0, 2 * o1.decalage[1]]);
        assert_eq!((simple.fond, simple.marge, simple.bordure), (None, 0, None));
        // L'éditeur le montre comme son style Ombre, coins arrondis, sans fond blanc.
        let vu = ReglagesCadre::reconnaitre(Some(&simple), 1.0, &ReglagesCadre::default());
        assert_eq!(
            (vu.style, vu.coins, vu.fond_blanc),
            (Style::Ombre, true, false)
        );

        for (l, h) in [(1, 1), (1600, 1000)] {
            let png = encoder_png(&ImageRvba::new(l, h, [90; 4].repeat((l * h) as usize)).unwrap())
                .unwrap();
            let mut doc = Document::nouveau("fenetre.png", &png).unwrap().0;
            for cadre in [&simple, &double] {
                doc.cadre = Some(cadre.clone());
                doc.valider().unwrap_or_else(|e| panic!("{l} × {h} : {e}"));
            }
        }
    }

    /// Chaque style, à chaque réglage, donne un cadre que le cœur accepte et rend — sur une
    /// capture ordinaire comme sur une capture Retina.
    #[test]
    fn chaque_reglage_donne_un_cadre_qui_se_rend() {
        let mut doc = document();
        for reglages in tous_les_reglages() {
            for echelle in [1.0, 2.0] {
                let cadre = reglages.cadre(echelle, graine(&doc));
                assert_eq!(cadre.is_none(), reglages.style == Style::Aucun);
                doc.cadre = cadre;
                doc.valider()
                    .unwrap_or_else(|e| panic!("{reglages:?} à l'échelle {echelle} : {e}"));
            }
        }
        // Aucun côté choisi : le déchiré garde le bas plutôt que de rendre un cadre refusé.
        let sans_cote = ReglagesCadre {
            style: Style::Dechire,
            cotes: [false; 4],
            ..ReglagesCadre::default()
        };
        doc.cadre = sans_cote.cadre(1.0, 7);
        doc.valider().unwrap();
    }

    /// Un document rouvert montre le style et les réglages qui ont fait son cadre.
    #[test]
    fn un_cadre_se_reconnait_a_la_reouverture() {
        let avant = ReglagesCadre::default();
        for reglages in tous_les_reglages() {
            for echelle in [1.0, 2.0] {
                let cadre = reglages.cadre(echelle, 42);
                let reconnus = ReglagesCadre::reconnaitre(cadre.as_ref(), echelle, &avant);
                assert_eq!(reconnus.style, reglages.style, "{reglages:?}");
                if reglages.style != Style::Aucun {
                    assert_eq!(
                        reconnus.cadre(echelle, 42),
                        cadre,
                        "{reglages:?} à l'échelle {echelle}"
                    );
                }
            }
        }
    }

    #[test]
    fn les_mesures_suivent_l_echelle() {
        let filet = ReglagesCadre {
            style: Style::Filet,
            taille: Taille::Grande,
            ..ReglagesCadre::default()
        };
        let epaisseur = |echelle| filet.cadre(echelle, 0).unwrap().bordure.unwrap().epaisseur;
        assert_eq!(epaisseur(1.0), 4);
        assert_eq!(epaisseur(2.0), 8);
    }

    /// Changer de style prend sa couleur ; changer de taille, de coins ou de fond garde la
    /// déchirure telle qu'elle est : la graine vient de l'image, pas du réglage.
    #[test]
    fn la_dechirure_garde_ses_dents_d_un_reglage_a_l_autre() {
        let doc = document();
        let r = ReglagesCadre::default().vers(Style::Dechire);
        let dents = |r: &ReglagesCadre| match r.cadre(1.0, graine(&doc)).unwrap().bord {
            Bord::Dechire { graine, .. } => graine,
            _ => panic!(),
        };
        let autre = ReglagesCadre {
            fond_blanc: true,
            taille: Taille::Grande,
            ..r.clone()
        };
        assert_eq!(dents(&r), dents(&autre));
        assert_eq!(
            ReglagesCadre::default().vers(Style::Relief).couleur,
            COULEURS_DU_CADRE[4]
        );
    }

    /// Le fond (issue #44) : un dégradé de la liste sous une marge, qui se reconnaît. Un
    /// dégradé écrit à la main survit à un changement de marge : la barre n'en montre aucun
    /// de choisi, et ne le remplace pas.
    #[test]
    fn le_fond_degrade_se_reconnait_et_garde_un_degrade_ecrit_a_la_main() {
        let mut reglages = ReglagesCadre::default().vers(Style::Fond);
        reglages.choisir_le_degrade(2);
        let cadre = reglages.cadre(1.0, 0).unwrap();
        assert_eq!(cadre.degrade, Some(degrade(2)));
        assert!(cadre.marge > 0);
        let mut document = document();
        document.cadre = Some(cadre.clone());
        assert_eq!(document.valider(), Ok(()));
        let relu = ReglagesCadre::reconnaitre(Some(&cadre), 1.0, &ReglagesCadre::default());
        assert_eq!(relu, reglages);
        assert_eq!(relu.degrade_choisi(), Some(2));

        let a_la_main = Degrade {
            couleurs: vec![Couleur::opaque(1, 2, 3), Couleur::opaque(4, 5, 6)],
            sens: Sens::Bas,
        };
        let ecrit = Cadre {
            degrade: Some(a_la_main.clone()),
            marge: 48,
            ..Cadre::default()
        };
        let mut lu = ReglagesCadre::reconnaitre(Some(&ecrit), 1.0, &ReglagesCadre::default());
        assert_eq!(lu.style, Style::Fond);
        assert_eq!(lu.degrade_choisi(), None);
        lu.taille = Taille::Grande;
        assert_eq!(lu.cadre(1.0, 0).unwrap().degrade, Some(a_la_main));
    }
}
