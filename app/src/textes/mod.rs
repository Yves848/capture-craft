//! Les textes de l'interface, un catalogue par langue — issue #27, ADR 0025.
//!
//! Chaque texte est un champ de [`Textes`] ; chaque langue en donne la valeur, dans
//! [`fr`] — la langue source — et [`en`]. Le compilateur refuse un catalogue auquel il manque
//! un texte : une traduction oubliée ne passe pas pour une traduction faite. Un texte qui
//! dépend d'un nombre ou d'un nom est une fonction : l'accord, l'ordre des mots et la
//! ponctuation — l'espace avant les deux-points, les guillemets — y sont ceux de sa langue.
//!
//! Les textes s'obtiennent par [`crate::langue::tr`]. Ajouter une langue : copier `en.rs`,
//! traduire chaque valeur, et la nommer dans [`crate::langue::Langue`].
//!
//! Ce qui ne se traduit pas : les lettres des outils et des modes (F, V, R…) — elles sont
//! les mêmes dans toutes les langues, comme les gestes qu'on apprend —, les noms des
//! fichiers sur le disque, et le nom de l'application.

pub mod en;
pub mod fr;
#[cfg(test)]
mod garde;

use ccraft_coeur::Cote;

type S = &'static str;

/// Deux textes joints par les deux-points de la langue : `fichier : erreur` en français,
/// `file: error` en anglais. Les messages d'erreur en sont faits, chemin d'abord.
pub fn deux_points(avant: impl std::fmt::Display, apres: impl std::fmt::Display) -> String {
    (crate::langue::tr().commun.deux_points)(&avant.to_string(), &apres.to_string())
}

/// Une raison faite pour suivre un deux-points — celle d'un échec, en minuscule — fermée
/// d'un point pour finir une phrase de l'accueil ou des réglages.
pub fn fin_de_phrase(raison: &str) -> String {
    let raison = raison.trim_end();
    match raison.chars().last() {
        Some('.' | '…' | '!' | '?') => raison.to_owned(),
        _ => format!("{raison}."),
    }
}

/// Le titre d'une fenêtre : son nom, puis celui de l'application.

pub fn titre_de_fenetre(nom: &str) -> String {
    format!("{nom} — Capture-Craft")
}

pub const AXES_RECETTE: [S; 2] = ["Δx ", "Δy "];
pub const TYPES_RECETTE: S = "PNG / JSON";
pub struct Recette {
    pub titre: S,
    pub onglets: [S; 4],
    pub vues: [S; 6],
    pub types: [S; 7],
    pub aides: [S; 7],
    pub verdicts: [S; 4],
    pub motifs: [S; 7],
    pub invalide: S,
    pub existe: S,
    pub epingler: S,
    pub prendre: S,
    pub ouvrir: S,
    pub verifier: S,
    pub rejouer: S,
    pub source: [S; 4],
    pub zone: S,
    pub tout: S,
    pub groupe: S,
    pub defaut: S,
    pub sauver: S,
    pub restaurer: S,
    pub dispositions: S,
    pub masquer: S,
    pub montrer: S,
    pub fermer_groupe: S,
    pub visible: S,
    pub traverser: S,
    pub actualiser: S,
    pub palette: S,
    pub taille: S,
    pub seuil: S,
    pub opacite: S,
    pub volet: S,
    pub basculer: S,
    pub attacher: S,
    pub detacher: S,
    pub cibles: S,
    pub relire: S,
    pub suspendue: S,
    pub cible_inconnue: S,
    pub observer: S,
    pub calages: [S; 3],
    pub placer: S,
    pub densite: S,
    pub densites: [S; 2],
    pub recaler: S,
    pub translation: S,
    pub ajouter: S,
    pub retirer: S,
    pub tolerance: S,
    pub regles: S,
    pub automatique: S,
    pub independant: S,
    pub attente: S,
    pub calcul: S,
    pub perime: S,
    pub mesure: [S; 7],
    pub historique: S,
    pub garder: S,
    pub reprendre: S,
    pub rapport: S,
    pub ticket: S,
    pub copie: S,
    pub fait: S,
    pub controle: S,
    pub contexte: [S; 6],
    pub changements: [S; 4],
    pub derniere: S,
    pub rien: S,
    pub plein: S,
    pub limite: S,
    pub confidentiel: S,
    pub ouvrir_dossier: S,
    pub epingles: S,
    pub selection: S,
    pub alerte: S,
}

pub struct Textes {
    pub recette: Recette,
    pub comparaison: Comparaison,
    pub partage: PartageImage,
    pub profils: Profils,
    pub commun: Commun,
    pub couleurs: Couleurs,
    pub outils: Outils,
    pub mise_en_page: MiseEnPage,
    pub menus: Menus,
    pub cadres: Cadres,
    pub editeur: Editeur,
    pub selection: Selection,
    pub sur_l_ecran: SurLEcran,
    pub accueil: Accueil,
    pub vignette: Vignette,
    pub lecture: Lecture,
    pub epingle: Epingle,
    pub bibliotheque: Bibliotheque,
    pub reglages: Reglages,
    pub raccourci: Raccourci,
    pub menu: Menu,
    pub capture: Capture,
    pub systeme: Systeme,
    pub fichiers: Fichiers,
    pub configuration: Configuration,
    pub mise_a_jour: MiseAJour,
    pub tampons: Tampons,
    pub themes: Themes,
    pub masquage_assiste: MasquageAssiste,
    pub mode_operatoire: ModeOperatoire,
    pub procedure: Procedure,
    pub illustration: Illustration,
    pub maquette: Maquette,
    pub espaces: Espaces,
    pub classement: Classement,
    pub extraction: Extraction,
    pub studio: Studio,
    pub mesures: Mesures,
    pub defilement: Defilement,
    pub lecture_guide: LectureGuide,
    pub actualisation: Actualisation,
}

/// Ce qui revient d'une fenêtre à l'autre.
pub struct Commun {
    pub copier: S,
    pub copier_et_fermer: S,
    /// La bulle du bouton Copier.
    pub copier_l_image: S,
    pub annoter: S,
    pub fermer: S,
    /// Le bouton qui renonce, dans un dialogue.
    pub annuler: S,
    pub enregistrer: S,
    pub ne_pas_enregistrer: S,
    pub ouvrir_la_bibliotheque: S,
    pub ouvrir_l_editeur: S,
    pub capturer_une_zone: S,
    /// La touche Échap, telle qu'un clavier de cette langue l'écrit.
    pub touche_echap: S,
    /// La touche qui supprime, sous Windows et Linux.
    pub touche_suppr: S,
    pub touche_entree: S,
    pub image_png: S,
    /// Entre deux éléments d'une liste de raisons.
    pub separateur: S,
    pub un_de_moins: S,
    pub un_de_plus: S,
    pub effacer_la_recherche: S,
    /// Ni couleur ni liseré.
    pub aucun: S,
    /// Les noms des mois, de janvier à décembre, en minuscules s'ils en prennent.
    pub mois: [S; 12],
    /// `19 nov. · 14:02` : jour, mois de 1 à 12, heure, minute.
    pub date_courte: fn(u16, u16, u16, u16) -> String,
    /// `novembre 2026` : mois de 1 à 12, année.
    pub mois_et_annee: fn(usize, &str) -> String,
    /// Une chose et ce qu'on en dit : `nom : raison`.
    pub deux_points: fn(&str, &str) -> String,
    pub impossible_de_copier: fn(&str) -> String,
    pub glisser_impossible: fn(&str) -> String,
    pub nombre_d_annotations: fn(usize) -> String,
    /// « avec le filigrane » : ce qu'un message de copie ou d'enregistrement ajoute.
    pub avec_le_filigrane: S,
    pub sans_filigrane: fn(&str) -> String,
    /// Le nombre écrit comme dans cette langue : la virgule du français.
    pub decimal: fn(f32) -> String,
    /// Lit un nombre écrit dans cette langue.
    pub lire_un_decimal: fn(&str) -> Option<f64>,
    /// Le pourcentage d'une échelle : `150 %`.
    pub pourcent: fn(f32) -> String,
    /// Ce qui suit un nombre de pourcents sur un curseur : ` %`.
    pub suffixe_pourcent: S,
}

/// Les couleurs des palettes.
pub struct Couleurs {
    pub rouge: S,
    pub orange: S,
    pub jaune: S,
    pub vert: S,
    pub bleu: S,
    pub noir: S,
    pub blanc: S,
    pub gris: S,
    pub creme: S,
    pub bois: S,
}

/// Les outils de l'éditeur, et ce qu'ils règlent.
pub struct Outils {
    pub selection: S,
    pub fleche: S,
    pub ligne: S,
    pub rectangle: S,
    pub ellipse: S,
    pub crayon: S,
    pub surligneur: S,
    pub texte: S,
    pub bulle: S,
    pub masque: S,
    pub numero: S,
    pub projecteur: S,
    pub loupe: S,
    pub tampon: S,
    pub cadre: S,
    pub rogner: S,
    /// L'opacité d'un tampon : pleine, aux trois quarts, à moitié, au quart.
    pub opacites: [S; 4],
    /// Fin, moyen, épais.
    pub traits: [S; 3],
    pub tailles_d_etape: [S; 3],
    pub tailles_de_texte: [S; 3],
    /// Les bascules de la flèche : courbe, double pointe (issue #43).
    pub fleche_courbe: S,
    pub double_pointe: S,
    /// Les styles de flèche, dans l'ordre du menu : classique, puis ceux de CleanShot —
    /// Standard, Fancy, Curved, Double (issue #75).
    pub styles_de_fleche: [S; 5],
    /// Les styles du texte, dans l'ordre de `StyleTexte::TOUS` : liseré, simple, encadré,
    /// bulle.
    pub styles_de_texte: [S; 4],
    /// La densité du voile des projecteurs : léger, moyen, dense.
    pub voiles: [S; 3],
    /// Le grossissement d'une loupe : ×2, ×3, ×4.
    pub grossissements: [S; 3],
    /// Les formes d'un projecteur, puis d'une loupe : rectangle, ellipse.
    pub formes_du_projecteur: [S; 2],
    pub formes_de_la_loupe: [S; 2],
    pub grains: [S; 3],
    pub etape_ronde: S,
    pub etape_carree: S,
    pub mosaique: S,
    pub aplat: S,
    pub pixelisation: S,
    pub masque_rectangulaire: S,
    pub masque_en_ellipse: S,
    pub choisir_dans_un_rectangle: S,
    pub choisir_dans_une_ellipse: S,
    pub lasso: S,
    pub main_levee: S,
    /// Haut, droite, bas, gauche.
    pub cotes_dechires: [S; 4],
    pub coins_arrondis: S,
    pub fond_blanc: S,
    pub en_creux: S,
    /// La bulle du numéro de l'étape choisie ; son étiquette est le nom de l'outil.
    pub aide_du_numero: S,
    pub suivant: S,
    pub aide_du_suivant: S,
    /// Les formes d'une bulle, dans l'ordre de `FormeDeBulle::TOUTES` : arrondie, rectangle,
    /// ovale, nuage, cri (issue #46).
    pub formes_de_bulle: [S; 5],
    /// Ses queues, dans l'ordre de `Queue::TOUTES` : pointe, courbe, pensée, trait.
    pub queues: [S; 4],
    pub bord_de_bulle: S,
    /// L'ombre portée : celle d'une bulle, et celle de tout ce qui en porte une (issue #64).
    pub ombre_portee: S,
    /// L'alignement des lignes d'un texte : à gauche, centrées, à droite.
    pub alignements: [S; 3],
    /// Ce qui relie une loupe à son détail : rien, puis dans l'ordre de `Lien::TOUS` — net,
    /// pointillé, faisceau, bulle, éclair (issue #45).
    pub liens: [S; 6],
}

/// La mise en page (issues #47, #48, #49) : aligner, répartir, les règles, la grille,
/// l'aimant.
pub struct MiseEnPage {
    /// Dans l'ordre de `Bord::TOUS` : gauches, centres, droites, hauts, milieux, bas.
    pub aligner: [S; 6],
    /// Répartir à l'horizontale, à la verticale.
    pub repartir: [S; 2],
    /// Par rapport à quoi : la sélection, l'image, les repères.
    pub references: [S; 3],
    pub ecart: S,
    pub aide_de_l_ecart: S,
    pub regles: S,
    pub grille: S,
    pub aimant: S,
    pub pas: S,
    pub aide_du_pas: S,
    pub aide_des_regles: S,
}

/// Les menus de la barre de l'éditeur (ADR 0041) : leur nom, et le titre de leurs sections.
pub struct Menus {
    /// Les outils repliés en un menu, dans une fenêtre trop étroite pour leur palette.
    pub outil: S,
    pub couleur: S,
    pub style: S,
    /// Aligner, répartir.
    pub disposition: S,
    /// La forme de la zone que trace un masque ou que choisit la sélection.
    pub zone: S,
    /// Le style d'un texte : liseré, simple, encadré, bulle.
    pub texte: S,
    pub forme: S,
    pub queue: S,
    pub bord_et_ombre: S,
    /// L'ombre d'une annotation sans fond (issue #64).
    pub ombre: S,
    pub alignement: S,
    pub lien: S,
    /// Ce que fait un masque : aplat, pixelisation.
    pub effet: S,
    /// Les tailles, selon ce qu'elles règlent : le trait, le texte et l'étape, le grain d'un
    /// masque, le voile d'un projecteur, le grossissement d'une loupe.
    pub epaisseur: S,
    pub taille: S,
    pub grain: S,
    pub voile: S,
    pub grossissement: S,
    /// L'opacité d'un tampon.
    pub opacite: S,
    /// Le fond d'un cadre : ses dégradés, ses couleurs.
    pub degrades: S,
    pub couleurs: S,
    /// Les bascules d'un cadre : coins, fond blanc, creux.
    pub options: S,
    pub bords_dechires: S,
    pub aligner: S,
    pub repartir: S,
    pub par_rapport_a: S,
}

/// Les styles du cadre.
pub struct Cadres {
    pub sans_cadre: S,
    pub filet: S,
    pub ombre: S,
    pub dechire: S,
    pub relief: S,
    pub passe_partout: S,
    pub fond: S,
    pub tailles_du_filet: [S; 3],
    pub tailles_de_l_ombre: [S; 3],
    pub tailles_de_la_dechirure: [S; 3],
    pub tailles_du_relief: [S; 3],
    pub tailles_du_passe_partout: [S; 3],
    pub tailles_du_fond: [S; 3],
    /// Les dégradés d'un fond, dans l'ordre de `cadres::degrades`.
    pub degrades: [S; 6],
}

/// L'éditeur.
pub struct Editeur {
    pub nom: S,
    pub ouvrir_une_capture: S,
    pub capture_ou_document: S,
    pub enregistrer_la_capture: S,
    pub exporter_l_image_annotee: S,
    pub masquer_la_bibliotheque: S,
    pub afficher_la_bibliotheque: S,
    pub ouvrir_une_capture_menu: S,
    pub enregistrer_le_document: S,
    /// Défaire le dernier geste.
    pub annuler: S,
    pub retablir: S,
    pub exporter_en_png: S,
    pub supprimer_les_annotations: S,
    pub supprimer_l_annotation: S,
    pub ouvert: fn(&str) -> String,
    /// Une capture faite pour le presse-papiers seulement, ouverte (issue #73) : ce qu'il en
    /// advient.
    pub volante_ouverte: S,
    /// Ce qu'un document rouvert ramène : `3 annotations reprises`.
    pub reprises: fn(usize) -> String,
    pub impossible_d_ouvrir: fn(&str) -> String,
    pub texte_en_cours_ne_s_ecrit_pas: fn(&str) -> String,
    pub impossible_d_enregistrer: fn(&str) -> String,
    pub enregistre_dans_la_bibliotheque: S,
    pub enregistre_a_cote: fn(&str) -> String,
    pub rendu_echoue: fn(&str) -> String,
    pub exporte: S,
    pub impossible_d_exporter: fn(&str) -> String,
    pub copier_et_fermer_detail: S,
    /// Le menu accolé à « Copier ».
    pub autres_sorties: S,
    pub image_annotee_copiee: S,
    /// Ce qui suit « copiée » : où la coller. Commence par sa ponctuation.
    pub colle_la: S,
    pub texte_abandonne: fn(&str) -> String,
    pub rien_a_annuler: S,
    pub rien_a_retablir: S,
    pub image_collee_illisible: fn(&str) -> String,
    pub presse_papiers_sans_image: S,
    pub enregistrer_avant_de_fermer: S,
    pub enregistrer_avant_d_ouvrir: S,
    pub annotations_non_enregistrees: fn(&str) -> String,
    pub taille_d_affichage: S,
    /// Sous `taille_d_affichage` : les gestes du zoom et du défilement, d'après le nom de la
    /// touche de commande du système, `Ctrl` ou `⌘` (issue #56).
    pub aide_du_zoom: fn(&str) -> String,
    /// Le menu du pourcentage de la barre d'état : l'image entière, puis les paliers.
    pub ajuster: S,
    pub zoom_avant: S,
    pub zoom_arriere: S,
    pub non_enregistre: S,
    pub encadree: fn(u32, u32) -> String,
    pub depose_ta_capture: S,
    pub ouvre_une_capture: S,
    pub glisse_un_fichier: S,
    pub ouvrir_une_image: S,
    pub ou_coller: S,
    pub ce_texte_ne_s_ecrit_pas: fn(&str) -> String,
    pub depose_pour_ouvrir: S,
    pub ton_texte: S,
    pub aide_de_la_saisie: S,
    pub image_trop_grande: fn(usize, usize, usize) -> String,
    pub bibliotheque_ne_s_ouvre_pas: S,
    /// Un fichier tenu près d'un bord de la capture : `Dépose pour l'accoler en bas`.
    pub depose_pour_accoler: fn(Cote) -> S,
    /// Sous `depose_pour_ouvrir`, quand le pointeur est au milieu de la capture.
    pub pres_d_un_bord_pour_accoler: S,
    /// `« 02.png » accolée en bas`.
    pub accolee: fn(&str, Cote) -> String,
    /// Ce qui suit `accolee`, commence par sa ponctuation.
    pub cadre_de_la_piece_ecarte: S,
    pub densite_de_la_piece: S,
    pub voile_de_la_piece: S,
    /// L'outil « Recadrer » : ôter le rognage, et revenir à la capture recadrée.
    pub garder_toute_l_image: S,
    pub finir_de_recadrer: S,
    /// Une annotation que le rognage coupait, dans une capture accolée (ADR 0059).
    pub annotations_fixees: S,
    pub annuler_la_retire: S,
    pub impossible_d_accoler: fn(&str, &str) -> String,
}

/// La sélection d'une zone ou d'une fenêtre, sur l'écran figé.
pub struct Selection {
    pub zone: S,
    pub fenetre: S,
    /// Le mode *Écran* : l'écran entier sous le pointeur (issue #59).
    pub ecran: S,
    /// Le mode *Texte* : la zone devient du texte dans le presse-papiers (issue #35).
    pub texte: S,
    /// La consigne de chaque mode qui capture : elle nomme la touche du presse-papiers seul
    /// (issue #73), ⌃ sous macOS, Ctrl ailleurs.
    pub consigne_zone: fn(&str) -> String,
    pub consigne_fenetre: fn(&str) -> String,
    pub consigne_ecran: fn(&str) -> String,
    pub consigne_texte: S,
    /// Ajouté à l'étiquette de ce qu'on vise quand ⌃ ou Ctrl est tenue (issue #73).
    pub presse_papiers_seulement: S,
    /// Sous la couleur que montre la loupe : la touche qui la copie (issue #66).
    pub copier_la_couleur: S,
    /// Une taille imposée suit le pointeur ; un clic la prend.
    pub consigne_taille: fn(&str) -> String,
    /// Une zone posée au clavier — la dernière, par `L` — attend `Entrée`.
    pub consigne_posee: S,
    /// `L` alors qu'aucune zone n'a encore été capturée.
    pub sans_derniere: S,
    /// Le menu des proportions, sans contrainte.
    pub libre: S,
    /// Les deux champs de la taille imposée, vides.
    pub largeur: S,
    pub hauteur: S,
    /// Le bouton qui impose la taille tapée.
    pub imposer: S,
    /// Une taille imposée plus grande que l'écran : celle qu'on avait demandée.
    pub taille_rognee: fn(u32, u32) -> String,
}

/// L'annotation sur l'écran figé (issue #83, ADR 0060).
pub struct SurLEcran {
    /// Les bulles des quatre sorties : chacune dit tout ce qu'elle fait.
    pub copier: S,
    pub enregistrer: S,
    pub epingler: S,
    pub fermer: S,
    /// Les touches, dans la pastille du bas : `Entrée`, `Échap`, `Espace`.
    pub consigne: S,
    /// Dans la pastille, quand une annotation coupée par le bord ne s'écrit pas : ce qu'on
    /// garde ne se modifiera plus.
    pub aplaties: S,
}

/// La fenêtre d'accueil.
pub struct Accueil {
    pub sous_titre: S,
    /// Ce que font la première et la dernière action ; celle du milieu dit où est la bibliothèque.
    pub capturer_detail: S,
    pub editeur_detail: S,
    /// Sous le nom de l'application, quand le raccourci répond.
    pub pret: S,
    pub dernieres_captures: S,
    pub reessayer: S,
    pub bibliotheque_introuvable: fn(&str) -> String,
    pub configuration_illisible: fn(&str) -> String,
    /// Où le filigrane est posé : « à la copie », « à l'enregistrement », les deux.
    pub filigrane_pose: fn(bool, bool) -> String,
    pub icone_indisponible: fn(&str) -> String,
    pub reste_dans_la_barre_des_menus: S,
    pub reste_dans_la_zone_de_notification: S,
    pub fermer_quitte: S,
    pub capture_par: fn(&str) -> String,
    pub densite_refusee: fn(&str) -> String,
    pub aucun_ecran_capture: fn(&str) -> String,
    pub images_unies: fn(&str, &str) -> String,
    pub non_capture: fn(&str) -> String,
    pub ecran_inconnu: S,
    pub selection_introuvable: fn(&str) -> String,
    pub selection_sous_la_barre: fn(&str, &str) -> String,
    pub rangee: S,
    /// Une capture lancée depuis l'accueil, qui ne montre ni vignette ni éditeur (issue #34).
    pub rangee_seulement: S,
    /// La couleur sous le pointeur, copiée par `C` dans une sélection lancée depuis
    /// l'accueil (issue #66).
    pub couleur_copiee: fn(&str) -> String,
    pub capture_non_rangee: fn(&str) -> String,
    /// Une capture faite pour le presse-papiers (issue #73) qui n'a pu être ni montrée, ni
    /// copiée.
    pub capture_non_copiee: fn(&str) -> String,
    pub vignette_ne_relit_pas: fn(&str) -> String,
    pub bibliotheque_ne_s_ouvre_pas: fn(&str) -> String,
}

/// La vignette, après la capture.
pub struct Vignette {
    pub glisse_l_image: S,
    pub copiee: S,
    pub tout_fermer: S,
    /// *Enregistrer sous…* (issue #60) : le choix du menu de la carte, le titre du dialogue,
    /// ce qu'en dit la carte.
    pub enregistrer_sous: S,
    pub enregistrer_l_image: S,
    pub enregistree: S,
    pub impossible_d_enregistrer: fn(&str) -> String,
    /// La dernière vignette fermée, à l'accueil : ce qu'elle portait, et le bouton qui la
    /// rouvre (issue #60).
    pub fermee: fn(&str) -> String,
    /// Ce que portait la carte d'une zone lue.
    pub texte_lu: S,
    pub rouvrir: S,
    pub ne_se_rouvre_pas: fn(&str) -> String,
    /// La carte d'une capture faite pour le presse-papiers seulement (issue #73) : son bouton
    /// qui la range, et son nom au long, dans le menu ; ce que dit la carte après la copie,
    /// pour qui lit l'écran autrement, et une fois rangée.
    pub enregistrer: S,
    pub ranger_dans_la_bibliotheque: S,
    pub pas_enregistree: S,
    pub copiee_seulement: S,
    pub rangee: S,
}

/// La lecture d'une zone : son texte, ses codes QR (issue #35, ADR 0039). Ce que dit sa
/// carte, et les raisons d'un échec — des phrases entières : elles se lisent seules sur la
/// carte.
pub struct Lecture {
    pub en_cours: S,
    /// Ce que la carte dit à qui lit l'écran autrement.
    pub texte_lu: S,
    /// Le bouton qui copie le texte sur une seule ligne, et celui qui revient aux lignes.
    pub sur_une_ligne: S,
    pub ligne_a_ligne: S,
    /// Le texte copié : son nombre de lignes, s'il les garde.
    pub texte_copie: fn(usize, bool) -> String,
    pub codes_copies: fn(usize) -> String,
    /// La légende de la carte, au survol.
    pub legende_texte: fn(usize) -> String,
    pub legende_codes: fn(usize) -> String,
    pub aucun_texte: S,
    /// Sous Linux, la reconnaissance passe par Tesseract, qui peut manquer.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub tesseract_introuvable: S,
    /// Le nom d'une langue, tel qu'il suit « en » : `français`, ou le code entre guillemets.
    pub nom_de_langue: fn(&str) -> String,
    /// La langue choisie, celles que le système lit.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub langue_absente_macos: fn(&str, &str) -> String,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub langue_absente_windows: fn(&str, &str) -> String,
    /// La langue choisie, celles que Tesseract lit, et le code de ses données.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub langue_absente_linux: fn(&str, &str, &str) -> String,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub aucune_langue_de_tesseract: S,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub aucune_langue_du_profil: fn(&str) -> String,
    /// Aucune langue lue.
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub aucune: S,
    #[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
    pub moteur_en_echec: fn(&str) -> String,
    pub fil_refuse: fn(&str) -> String,
    pub interrompue: S,
}

/// L'image épinglée (issue #36) : son menu, ce qu'en disent le menu de l'icône et l'accueil.
pub struct Epingle {
    /// Le bouton de la vignette.
    pub epingler: S,
    /// Le menu de l'icône, et la fenêtre qui choisit le fichier.
    #[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
    pub epingler_un_fichier: S,
    #[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
    pub epingler_le_presse_papiers: S,
    pub masquer_les_epingles: S,
    #[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
    pub montrer_les_epingles: S,
    #[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
    pub deverrouiller_les_epingles: S,
    /// Le filtre de la fenêtre qui choisit le fichier : une image ou un document.
    #[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
    pub image_ou_document: S,
    /// Les sous-menus d'une épingle.
    pub taille: S,
    pub opacite: S,
    /// `100 % — taille réelle`, d'après le pourcentage écrit.
    pub taille_reelle: fn(&str) -> String,
    pub coins_arrondis: S,
    pub bordure: S,
    pub ombre: S,
    /// Verrouiller : les clics la traversent.
    pub verrouiller: S,
    /// Ce qu'une molette vient de régler : `Opacité 60 %`.
    pub opacite_de: fn(&str) -> String,
    /// Ce que l'épingle dit à qui lit l'écran autrement.
    pub glisse_pour_deplacer: S,
    /// La ligne de l'accueil : combien d'épingles, combien verrouillées, masquées ou non.
    pub sur_l_ecran: fn(usize, usize, bool) -> String,
    pub deverrouiller: S,
    pub montrer: S,
    pub ne_s_epingle_pas: fn(&str) -> String,
    pub presse_papiers_vide: S,
    pub ni_png_ni_document: fn(&str) -> String,
}

/// La bibliothèque : sa fenêtre et le tiroir de l'éditeur.
pub struct Bibliotheque {
    pub nom: S,
    pub ne_se_relit_pas: fn(&str) -> String,
    pub lecture_arretee: S,
    /// Le fil qui lit le texte des captures n'a pas pu démarrer (issue #63).
    pub lecture_du_texte_refusee: fn(&str) -> String,
    /// La lecture du texte des captures a échoué : `nom : raison`.
    pub texte_ne_se_lit_pas: fn(&str) -> String,
    /// Les captures dont le texte n'est pas encore lu, que la recherche ne trouve pas encore
    /// par lui.
    pub texte_a_lire: fn(usize) -> String,
    /// Le même nombre, au bas de la fenêtre, après celui des captures affichées.
    pub texte_a_lire_court: fn(usize) -> String,
    pub dossier_ne_s_ouvre_pas: fn(&str) -> String,
    pub capture_ne_se_lit_pas: fn(&str) -> String,
    pub dans_la_corbeille: fn(&str) -> String,
    pub corbeille_interrompue: fn(&str) -> String,
    pub images_restaurees: fn(usize) -> String,
    pub restauration_incomplete: fn(&str) -> String,
    pub originaux_a_la_corbeille: S,
    pub corbeille_incomplete: fn(&str) -> String,
    pub invite_de_recherche: S,
    pub mettre_a_la_corbeille: S,
    pub annoter_dans_l_editeur: S,
    pub ouvrir_dans_l_editeur: S,
    pub ouvrir_la_fenetre: S,
    pub chercher: S,
    /// Ce que font les touches que le pied de la fenêtre montre : ⌘F, ⌘A, ⌘⌫.
    pub tout_choisir: S,
    pub lecture: S,
    pub sans_document_detail: S,
    pub nombre_de_captures: fn(usize) -> String,
    pub affichees: fn(usize) -> String,
    pub lecture_de_la_bibliotheque: S,
    pub aucune_capture: S,
    pub aucune_capture_detail: fn(&str) -> String,
    pub rien_ne_repond: fn(&str) -> String,
    pub portee_de_la_recherche: S,
    pub afficher_dans_le_finder: S,
    pub afficher_dans_l_explorateur: S,
    pub ouvrir_son_dossier: S,
    pub orphelines_du_tiroir: fn(usize) -> String,
    pub orphelines: fn(usize) -> String,
    pub ne_se_lit_pas: fn(&str) -> String,
    pub restaurer_les_images: S,
    pub jeter_les_originaux: S,
    pub mois_courts: [S; 12],
    pub apercu_illisible: fn(&str) -> String,
    pub document_illisible: S,
    pub sans_document: S,
    pub dossier_images_inconnu: S,
    pub aucun_nom_libre: S,
    pub ni_document_ni_original: S,
    /// Les projets (issue #68, ADR 0045).
    pub nom_de_projet_refuse: fn(&str) -> String,
    pub ne_se_deplace_pas: fn(&str) -> String,
    pub nom_deja_pris: fn(&str) -> String,
    pub deplacement_annule: fn(&str) -> String,
    pub deplacement_interrompu: fn(&str, &str) -> String,
    /// La colonne des projets de la fenêtre.
    pub projets: S,
    pub toutes_les_captures: S,
    pub sans_projet: S,
    pub nouveau_projet: S,
    pub nom_du_projet: S,
    /// Le pied de la colonne : où vont les nouvelles captures.
    pub nouvelles_captures: fn(Option<&str>) -> String,
    pub ranger_ici: S,
    /// La bulle du projet en cours.
    pub vont_ici: S,
    /// Ce que dit la fenêtre quand le projet en cours change.
    pub nouvelles_vont: fn(Option<&str>) -> String,
    pub deplacer_vers: S,
    pub deplacee: fn(&str, Option<&str>) -> String,
    pub ouverte_dans_l_editeur: S,
    pub projet_vide: fn(Option<&str>) -> String,
    pub projet_vide_detail: S,
    /// Plusieurs captures choisies à la fois (issue #67) : la barre d'état le dit.
    pub captures_choisies: fn(usize) -> String,
}

/// La fenêtre des réglages.
pub struct Reglages {
    /// « Réglages » sous macOS.
    pub nom_macos: S,
    /// « Paramètres » sous Windows et Linux.
    pub nom_ailleurs: S,
    pub ancienne_gardee: fn(&str) -> String,
    pub choisir_le_logo: S,
    pub logo_trop_lourd: fn(usize, usize) -> String,
    pub pas_un_logo: fn(&str, &str) -> String,
    pub langue: S,
    pub langue_du_systeme: S,
    /// La langue en vigueur, dite dans la phrase qui l'explique : `le français`.
    pub nom_dans_la_phrase: fn(crate::langue::Langue) -> &'static str,
    pub suit_le_systeme: fn(&str) -> String,
    pub par_defaut: fn(&str) -> String,
    pub langue_inconnue: fn(&str, &str) -> String,
    pub au_prochain_lancement: S,
    /// La section des captures : leur réduction à 1× (ADR 0028).
    pub captures: S,
    pub reduire_a_1x: S,
    pub reduire_a_1x_detail: S,
    pub sans_reduction_detail: S,
    /// Les fenêtres détourées (issue #41).
    pub fenetres_detourees: S,
    pub fenetres_detourees_detail: S,
    pub fenetres_brutes_detail: S,
    /// La langue du texte reconnu (issue #35).
    pub texte_reconnu: S,
    pub langue_automatique: S,
    pub langue_du_texte_macos: S,
    pub langue_du_texte_windows: S,
    pub langue_du_texte_linux: S,
    pub langue_du_texte_choisie: S,
    /// Le cadre posé d'office sur chaque capture (issue #42).
    pub cadre_de_chaque_capture: S,
    /// Aucun, filet, ombre, déchiré, relief, passe-partout : l'ordre de `cadres::Style::TOUS`.
    pub styles_du_cadre: [S; 6],
    pub cadre_de_chaque_capture_detail: S,
    pub vignette: S,
    /// Les deux côtés de l'écran, dans l'ordre : gauche, droite.
    pub cotes_de_la_vignette: [S; 2],
    pub cote_de_la_vignette_detail: S,
    pub fermer_apres_glisser: S,
    pub fermer_apres_glisser_detail: S,
    /// Le temps que reste la carte d'une capture faite pour le presse-papiers (issue #73), et
    /// ce qu'est cette capture : la note nomme la touche, ⌃ sous macOS, Ctrl ailleurs.
    pub delai_du_presse_papiers: S,
    pub delai: S,
    pub suffixe_secondes: S,
    pub delai_du_presse_papiers_detail: fn(&str) -> String,
    pub filigrane: S,
    pub filigrane_pose_sur: S,
    pub refus: fn(&str) -> String,
    pub pas_enregistre: fn(&str) -> String,
    pub rien_n_est_applique: fn(&str) -> String,
    pub enregistrement: S,
    pub enregistres_dans: fn(&str) -> String,
    pub nulle_part: fn(&str) -> String,
    pub ou_le_poser: S,
    pub a_la_copie: S,
    pub a_la_copie_detail: S,
    pub a_l_enregistrement: S,
    pub a_l_enregistrement_detail: S,
    pub pose_nulle_part: S,
    pub ni_texte_ni_logo: S,
    pub ce_qu_il_dit: S,
    pub invite_du_texte: S,
    pub graisse: S,
    pub normale: S,
    pub grasse: S,
    pub couleur: S,
    pub couleur_du_fichier: fn(&str) -> String,
    pub lisere: S,
    pub lisere_du_fichier: fn(&str) -> String,
    pub logo: S,
    pub retirer: S,
    pub changer: S,
    pub choisir_une_image: S,
    pub logo_detail: S,
    pub son_allure: S,
    pub opacite: S,
    pub hauteur: S,
    pub selon_l_image: S,
    pub en_pixels: S,
    pub hauteur_detail: S,
    pub angle: S,
    pub droit: S,
    pub sa_place: S,
    pub un_seul: S,
    pub en_mosaique: S,
    pub coin: S,
    pub marge: S,
    pub marge_detail: S,
    pub ecart: S,
    pub ecart_detail: S,
    pub encadree_detail: S,
    pub apercu: fn(u32, u32, bool, bool) -> String,
    /// Les neuf places d'un filigrane seul, dans l'ordre de `Ancre::TOUTES`.
    pub ancres: [S; 9],
    /// Ce qui suit chaque capture, et les préréglages (issue #34).
    pub apres_la_capture: S,
    pub apres_la_capture_detail: S,
    /// La partie de ce qui suit chaque capture, avec le raccourci principal.
    pub chaque_capture: fn(&str) -> String,
    pub chaque_capture_detail: S,
    pub ranger_dans_la_bibliotheque: S,
    /// La zone prise s'annote sur l'écran figé, avant de se ranger (issue #83).
    pub annoter_sur_l_ecran: S,
    pub montrer_la_vignette: S,
    pub copier_l_image: S,
    pub ouvrir_dans_l_editeur: S,
    pub rien_que_ranger: S,
    pub prereglages: S,
    pub prereglages_detail: S,
    /// Les règles d'un raccourci, avec les deux jeux de modificateurs du système.
    pub regle_des_raccourcis: fn(&str, &str) -> String,
    pub ajouter_un_prereglage: S,
    pub nouveau_prereglage: fn(usize) -> String,
    pub nom_du_prereglage: S,
    pub raccourci: S,
    /// La touche d'un préréglage qui n'a pas de raccourci.
    pub aucune_touche: S,
    pub mode: S,
    pub sans_raccourci: S,
    pub raccourci_en_attente: S,
    pub raccourci_reserve: fn(&str) -> String,
    pub meme_raccourci: fn(&str) -> String,
    pub trop_de_prereglages: fn(usize) -> String,
}

/// Le raccourci global.
pub struct Raccourci {
    pub impr_ecran: S,
    pub reglage_macos: S,
    pub reglage_windows: S,
    pub pret: fn(&str) -> String,
    pub pris_par_le_systeme: fn(&str, &str) -> String,
    pub refuse_avec_conseil: fn(&str, &str, &str) -> String,
    pub refuse: fn(&str, &str) -> String,
    pub incertain: fn(&str, &str) -> String,
    pub reglage_macos_illisible: fn(&str) -> String,
    pub autre_application: S,
    /// Windows peut ouvrir aussi son outil : ce que dit le réglage qui l'en empêche.
    pub outil_capture: fn(&str) -> String,
    /// Hors de Hyprland, les raccourcis passent par X11.
    pub wayland: S,
    /// Ce que Hyprland lance déjà de cette touche, d'après la description de son raccourci.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub hyprland_la_donne: fn(&str) -> String,
    /// La ligne de configuration qui rend la touche, sous Omarchy.
    pub reglage_hyprland: S,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub reglage_pas_un_dictionnaire: S,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub entree_pas_un_dictionnaire: S,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub code: fn(i64) -> String,
    /// Les modificateurs d'un préréglage sur un clavier de PC : `Ctrl+Maj`, `Ctrl+Shift`.
    pub ctrl_maj: S,
    pub alt_maj: S,
    /// Un raccourci qu'une autre application a enregistré avant nous.
    pub deja_pris: S,
    /// Ce qu'on fait d'un raccourci de préréglage refusé.
    pub autre_raccourci: S,
    /// Où macOS règle ses raccourcis.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub reglage_macos_clavier: S,
    /// Un préréglage prêt, dans la liste de l'accueil : sa touche, son nom.
    pub prereglage_dans_la_liste: fn(&str, &str) -> String,
    pub prereglages_prets: fn(&str) -> String,
    /// Le nom du préréglage, sa touche, puis ce qu'il faut savoir.
    pub prereglage_pret: fn(&str, &str) -> String,
    pub prereglage_pris: fn(&str, &str, &str) -> String,
    pub prereglage_refuse: fn(&str, &str, &str, &str) -> String,
    pub prereglage_incertain: fn(&str, &str, &str) -> String,
}

/// Le menu de l'icône, dans la barre des menus ou la zone de notification.
pub struct Menu {
    pub quitter: S,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub sans_zone_de_notification: S,
    /// Les captures que lance le menu, à côté de *Capturer une zone* (issue #61).
    pub capturer_une_fenetre: S,
    pub capturer_l_ecran: S,
    pub capturer_du_texte: S,
    /// Le sous-menu des dernières captures : un clic en copie une.
    pub copier_une_capture_recente: S,
    /// Ce qu'il montre tant que la bibliothèque est vide.
    pub aucune_capture: S,
    /// Une capture récente : quand elle a été prise, puis l'application d'où elle vient.
    pub capture_recente: fn(&str, &str) -> String,
    /// Le préréglage choisi dans le menu n'est plus dans la configuration.
    pub prereglage_disparu: S,
    /// Rouvre la carte fermée en dernier (issue #60).
    pub rouvrir_la_vignette: S,
    /// Le sous-menu du projet où se rangent les nouvelles captures (issue #68), qui le nomme.
    pub projet_en_cours: fn(Option<&str>) -> String,
    pub sans_projet: S,
    pub nouveau_projet: S,
}

/// La capture du système.
pub struct Capture {
    pub factice: S,
    pub factice_accordee: S,
    pub factice_refusee: S,
    pub ecran_factice_a: S,
    pub ecran_factice_b: S,
    pub mire: S,
    pub mire_de_l_ecran: S,
    pub bureau_factice: S,
    #[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
    pub ecran: fn(&str) -> String,
    pub aucune_image_en: fn(u64) -> String,
    pub session_interrompue: S,
    pub session_echouee: fn(&str) -> String,
    pub session_terminee: S,
    pub fil_en_panique: S,
    pub zone_vide: S,
    pub zone_hors_de_l_image: fn(&str, u32, u32) -> String,
    pub image_vide: S,
    pub pas_de_ligne: fn(usize, usize) -> String,
    pub tampon_trop_court: fn(usize, usize) -> String,
    pub demi_flottants: fn(usize, u32, u32, usize) -> String,
    pub blanc_sdr_invalide: fn(f32) -> String,
    // macOS
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub erreur_sans_description: S,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub erreur_et_code: fn(&str, isize) -> String,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub ecran_autorise: S,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub ecran_non_autorise: S,
    pub aucun_ecran: S,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub liste_refusee: fn(&str) -> String,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub liste_sans_reponse: S,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub format_d_image: fn(&str) -> String,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub alpha_inattendu: fn(&str) -> String,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub sens_inattendu: fn(&str) -> String,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub sans_fournisseur: S,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub sans_donnees: S,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub ecran_de_taille_nulle: S,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub aucune_image_du_systeme: S,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub format_detail: fn(usize, usize, usize, usize, &str, &str) -> String,
    // Windows
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub lecture_de_l_image: fn(&str) -> String,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub windows_sans_autorisation: S,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub enumeration: fn(&str) -> String,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub etat_hdr_inconnu: fn(&str) -> String,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub bordure_jaune: fn(&str) -> String,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub ecran_hdr: fn(f32) -> String,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub taille_de_la_configuration: fn(&str) -> String,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub configuration_d_affichage: fn(&str) -> String,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub couleur_avancee_illisible: fn(i32) -> String,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub blanc_sdr_illisible: fn(i32) -> String,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub absent_de_la_configuration: fn(&str) -> String,
    // Linux
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub linux_autorise: S,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub linux_sans_hyprland: S,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub grim_introuvable: S,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub grim_en_echec: fn(&str) -> String,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub image_de_grim_illisible: S,
}

/// Ce que le système refuse : fenêtres, presse-papiers, glisser-déposer.
pub struct Systeme {
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub hors_du_fil_principal: S,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub macos_sans_ecran: S,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub niveau_au_lieu_de: fn(isize, isize) -> String,
    #[cfg_attr(target_os = "windows", allow(dead_code))]
    pub posee_au_lieu_de: fn(&str, &str) -> String,
    /// Le glisser n'a pas de session Wayland, ou aucun bouton n'est tenu.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub glisser_sans_wayland: S,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub glisser_sans_bouton: S,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub sans_hyprland: S,
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub hyprland_muet: fn(&str) -> String,
    pub presse_papiers_refuse: S,
    pub dossier_des_copies_inconnu: S,
    pub fichier_de_la_copie: fn(&str) -> String,
    #[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
    pub fenetre_introuvable: fn(&str) -> String,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fenetre_sans_contenu: fn(&str) -> String,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub fenetre_introuvable_car: fn(&str, &str) -> String,
}

/// L'ouverture et l'écriture des fichiers.
pub struct Fichiers {
    pub image_illisible: fn(&str) -> String,
    pub nom_illisible: fn(&str) -> String,
    pub aucun_emplacement: S,
    /// L'image d'origine en mémoire n'est pas celle du document : rien ne s'écrit.
    pub image_perdue: S,
}

/// La configuration sur disque.
pub struct Configuration {
    pub filigrane_ne_se_pose_pas: fn(&str) -> String,
    pub dossier_inconnu: S,
    pub illisible: fn(&str) -> String,
    pub pas_mise_de_cote: fn(&str, &str) -> String,
    /// Le projet en cours ne change pas tant que la configuration est illisible
    /// (issue #68).
    pub projet_pas_change: fn(&str) -> String,
}

/// Les thèmes (issue #64, ADR 0046) : le menu de l'éditeur, le dialogue d'un nouveau thème,
/// leur place dans les réglages.
pub struct Themes {
    /// Le menu de la barre de l'éditeur.
    pub theme: S,
    /// Sa section des thèmes.
    pub themes: S,
    /// Enregistrer les styles de l'éditeur dans le thème en cours.
    pub enregistrer_dans: fn(&str) -> String,
    pub nouveau_theme: S,
    /// Le dialogue « Nouveau thème… ».
    pub titre_du_nouveau_theme: S,
    pub explication_du_nouveau_theme: S,
    pub nom: S,
    /// Le nom proposé au thème qu'on crée : le n-ième.
    pub nom_propose: fn(usize) -> String,
    pub creer: S,
    /// Les noms refusés.
    pub nom_vide: S,
    pub nom_pris: fn(&str) -> String,
    pub nom_trop_long: fn(usize) -> String,
    pub trop_de_themes: fn(usize) -> String,
    /// Le fichier de la configuration ne se lit pas : l'éditeur n'y écrit pas.
    pub configuration_illisible: fn(&str) -> String,
    pub enregistre: fn(&str) -> String,
    pub pas_enregistre: fn(&str) -> String,
    /// Le groupe des réglages.
    pub groupe: S,
    pub detail: S,
    pub aucun: S,
    /// Le thème où s'ouvre l'éditeur, dans les réglages.
    pub en_cours: S,
    pub ouvrir_sur: S,
}

/// Les tampons (issue #53) : le tiroir où on les choisit, le détourage qui en fait d'une
/// capture.
pub struct Tampons {
    /// Le titre du tiroir.
    pub titre: S,
    pub icones: S,
    pub encreurs: S,
    /// Le texte des tampons encreurs, dans l'ordre de `ccraft_coeur::ENCREURS` : approuvé,
    /// refusé, confidentiel, brouillon, urgent, à vérifier, corrigé, nouveau. En capitales :
    /// le tampon les écrit telles quelles.
    pub textes_des_encreurs: [S; 8],
    pub les_miens: S,
    pub aucun_des_miens: S,
    pub detourer: S,
    /// Ce que dit le tiroir pendant qu'on trace la zone à détourer.
    pub aide_du_detourage: S,
    pub importer: S,
    pub image_png: S,
    pub choisir_une_image: S,
    pub mettre_a_la_corbeille: S,
    /// Un clic sur la capture sans tampon en main.
    pub choisir_un_tampon: S,
    /// Le dialogue du détourage.
    pub titre_du_detourage: S,
    pub tolerance: S,
    pub aide_de_la_tolerance: S,
    pub partout: S,
    pub aide_de_partout: S,
    pub ajouter: S,
    pub rien_ne_se_detache: S,
    pub ajoute: S,
    pub impossible_d_importer: fn(&str) -> String,
    pub impossible_d_enregistrer: fn(&str) -> String,
    pub impossible_de_lire: fn(&str) -> String,
    pub impossible_de_jeter: fn(&str) -> String,
}

/// Le masquage assisté (issue #62, ADR 0049) : le bouton de la barre de l'outil masque, et
/// le panneau où l'on coche ce que la lecture propose de masquer. Aucun de ces textes ne dit
/// que tout est masqué : un secret que la lecture ne voit pas n'est pas proposé.
pub struct MasquageAssiste {
    /// Le bouton de la barre, dans sa bulle.
    pub bouton: S,
    /// Le titre du panneau.
    pub titre: S,
    pub lecture_en_cours: S,
    /// Les genres, dans l'ordre de `GenreDeSecret::TOUS` : courriels, adresses IP, jetons et
    /// mots de passe, numéros.
    pub genres: [S; 4],
    /// Un genre et le nombre de ses propositions : `Courriels (2)`.
    pub genre_et_nombre: fn(&str, usize) -> String,
    /// Le nombre de zones proposées, zéro compris.
    pub proposees: fn(usize) -> String,
    /// Ce que la lecture a trouvé déjà sous un aplat ou une mosaïque.
    pub deja_masquees: fn(usize) -> String,
    /// Ce que le panneau dit toujours, sous la liste.
    pub ne_voit_pas_tout: S,
    pub masquer_par: S,
    /// Les deux motifs qu'il pose, en un mot : la pixelisation n'en est pas.
    pub mosaique: S,
    pub aplat: S,
    /// Le bouton qui masque ce qui est coché.
    pub masquer: fn(usize) -> String,
    /// Ce que dit le bandeau une fois les masques posés.
    pub poses: fn(usize) -> String,
    pub fil_arrete: S,
}

/// La mise à jour de l'application — issue #28, ADR 0026 : la section des réglages, la ligne
/// de l'accueil, l'élément du menu, et les raisons d'un échec.
pub struct MiseAJour {
    pub titre: S,
    pub detail: S,
    /// Les trois modes, dans l'ordre de `ModeDeMiseAJour::TOUS`.
    pub modes: [S; 3],
    /// Ce que fait chaque mode, dans le même ordre.
    pub modes_detail: [S; 3],
    pub version_installee: fn(&str) -> String,
    pub version_d_essai: fn(&str) -> String,
    pub version_simulee: fn(&str, &str) -> String,
    pub sans_version_publiee: fn(&str) -> String,
    pub configuration_illisible: S,
    pub pas_encore: S,
    pub recherche: S,
    /// À jour ; l'heure de la dernière recherche.
    pub a_jour: fn(&str) -> String,
    pub disponible: fn(&str) -> String,
    pub telechargement: fn(&str) -> String,
    pub installee: fn(&str) -> String,
    /// L'échec, et quand.
    pub echec: fn(&str, &str) -> String,
    /// Quand, dans les deux phrases d'avant : aujourd'hui ou non, la date, l'heure.
    pub quand: fn(bool, &str, &str) -> String,
    pub rechercher: S,
    pub installer: S,
    pub relancer: S,
    /// La ligne de l'accueil.
    pub accueil_disponible: fn(&str) -> String,
    pub accueil_installee: fn(&str) -> String,
    pub accueil_echec: fn(&str) -> String,
    /// L'élément du menu de l'icône.
    #[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
    pub menu_installer: fn(&str) -> String,
    #[cfg_attr(not(any(target_os = "macos", target_os = "windows")), allow(dead_code))]
    pub menu_relancer: fn(&str) -> String,
    // Les raisons d'un échec.
    pub outil_introuvable: fn(&str) -> String,
    pub outil_en_echec: fn(&str, &str) -> String,
    pub release_illisible: fn(&str) -> String,
    pub release_a_venir: S,
    pub numero_illisible: fn(&str) -> String,
    pub archive_absente: fn(&str) -> String,
    pub lien_etranger: fn(&str) -> String,
    pub empreinte_absente: fn(&str) -> String,
    pub empreinte_fausse: fn(&str) -> String,
    pub archive_incomplete: fn(&str) -> String,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub signature_refusee: fn(&str) -> String,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub gatekeeper_refuse: fn(&str) -> String,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub version_inattendue: fn(&str, &str) -> String,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub systeme_trop_ancien: fn(&str, &str, &str) -> String,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub translocation: S,
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub hors_paquet: S,
    pub emplacement_inconnu: fn(&str) -> String,
    pub dossier_ferme: fn(&str, &str) -> String,
    pub pas_remplacee: fn(&str, &str) -> String,
    pub pas_relancee: fn(&str) -> String,
}

/// L'export d'un mode opératoire (issue #67, ADR 0051) : le bouton de la bibliothèque, son
/// dialogue, et ce qu'il dit une fois fait.
pub struct Actualisation {
    pub actualiser: S,
    pub ouvrir_image: S,
    pub coller_image: S,
    pub conserver_objets: S,
    pub precedente_position: S,
    pub cible: S,
    pub objet: S,
    pub replacer: S,
    pub choix: S,
    pub examiner_placement: S,
    pub ocr_indisponible: S,
    pub chercher: S,
    pub aucune_cible: S,
    pub renomme: S,
    pub coupure: S,
    pub chevauche: S,
    pub original_seul: S,
    pub taille_change: S,
    pub prive: S,
    pub correction: S,
    pub consigne: S,
    pub echelle: S,
    pub lot: S,
    pub suspendre: S,
    pub reprendre: S,
    pub passer: S,
    pub arreter: S,
    pub masque: S,
    pub lentille: S,
    pub retour: S,
    pub vue: S,
    pub choix_zone: S,
    pub pas_de_lecture: S,
}

pub struct LectureGuide {
    pub langues: S,
    pub redaction: S,
    pub interface: S,
    pub instruction: S,
    pub sous_titre: S,
    pub alternative_traduction: S,
    pub autre_image: S,
    pub neutre: S,
    pub choisir_langue: S,
    pub originale: S,
    pub manque_traduction: S,
    pub relu: S,
    pub confirmer_traduction: S,
    pub enlever: S,
    pub sensible: S,
    pub revoir: S,
    pub brouillon: S,
    pub traduire: S,

    pub titre: S,
    pub resultat: S,
    pub depannage: S,
    pub facultative: S,
    pub reponse: S,
    pub erreur: S,
    pub attente: S,
    pub inconnue: S,
    pub choix: S,
    pub libelle: S,
    pub vers: S,
    pub fin: S,
    pub aucune: S,
    pub image: S,
    pub alternative: S,
    pub comparer: S,
    pub conserver: S,
    pub retirer: S,
    pub zone: S,
    pub masques: S,
    pub lecture: S,
    pub pret: S,
    pub refus: S,
    pub charge: S,
    pub aucun: S,
    pub controle: S,
    pub manque: S,
    pub impasse: S,
    pub inaccessible: S,
    pub perime: S,
    pub doublon: S,
    pub lire: S,
    pub apercu: S,
    pub pause: S,
    pub reprendre: S,
    pub recommencer: S,
    pub retour: S,
    pub suivante: S,
    pub passer: S,
    pub inconnu: S,
    pub manuelle: S,
    pub visuelle: S,
    pub ignoree: S,
    pub reduire: S,
    pub agrandir: S,
    pub devant: S,
    pub parcourues: S,
    pub version: S,
    pub memoire: S,
    pub verifier: S,
    pub confirmer: S,
    pub portee: S,
    pub impossible: S,
    pub different: S,
    pub correspond: S,
    pub autre: S,
    pub quitter: S,
    pub rectifier: S,
}

pub struct Defilement {
    pub unite: S,

    pub titre: S,
    pub aide: S,
    pub manuel: S,
    pub auto: S,
    pub parcours: S,
    pub pilotage: S,
    pub depart: S,
    pub pause: S,
    pub reprendre: S,
    pub terminer: S,
    pub abandon: S,
    pub annuler: S,
    pub reessayer: S,
    pub portion: S,
    pub stable: S,
    pub retour: S,
    pub ajout: S,
    pub manque: S,
    pub doute: S,
    pub change: S,
    pub trou: S,
    pub budget: S,
    pub taille: S,
    pub cible: S,
    pub attente: S,
    pub fin: S,
    pub limite: S,
    pub bandes: S,
    pub gauche: S,
    pub haut: S,
    pub bas: S,
    pub garder: S,
    pub estimer: S,
    pub horizontal: S,
    pub vertical: S,
    pub carte: S,
    pub fiable: S,
    pub conflit: S,
    pub memoire: S,
    pub pages: S,
    pub paginer: S,
    pub png: S,
    pub pieces: S,
    pub pdf: S,
    pub largeur: S,
    pub hauteur: S,
    pub coupures: S,
    pub espaces: S,
    pub page: S,
    pub repeter: S,
    pub exporter: S,
    pub existe: S,
    pub ecrit: S,
    pub fermer: S,
    pub interrompre: S,
    pub suivi: S,
    pub recherche: S,
    pub partiel: S,
    pub lire: S,
    pub vide: S,
    pub arreter: S,
    pub complet: S,
    pub bloc: S,
}

pub struct Mesures {
    pub windows: S,
    pub linux: S,
    pub regle: S,
    pub non_conserve: S,

    pub titre: S,
    pub aide: S,
    pub cotes: S,
    pub couleurs: S,
    pub contraste: S,
    pub composants: S,
    pub regles: S,
    pub annuler: S,
    pub appliquer: S,
    pub zone: S,
    pub angle: S,
    pub libre: S,
    pub largeur: S,
    pub hauteur: S,
    pub accroche: S,
    pub aide_cote: S,
    pub copier: S,
    pub garder: S,
    pub modifier: S,
    pub nouvelle: S,
    pub libelle: S,
    pub supprimer: S,
    pub ambigu: S,
    pub inconnu: S,
    pub etalonnage: S,
    pub logique: S,
    pub densite: S,
    pub systeme: S,
    pub indetermine: S,
    pub partiel: S,
    pub prive: S,
    pub pipette: S,
    pub espace: S,
    pub palette: S,
    pub palette_locale: S,
    pub fond: S,
    pub encre: S,
    pub permuter: S,
    pub ajouter: S,
    pub fusion: S,
    pub collision: S,
    pub css: S,
    pub json: S,
    pub degrade: S,
    pub complexe: S,
    pub direction: S,
    pub estimation: S,
    pub style: S,
    pub categorie: S,
    pub courant: S,
    pub grand: S,
    pub objet: S,
    pub succes: S,
    pub echec: S,
    pub na: S,
    pub correction: S,
    pub simulation: S,
    pub original: S,
    pub protanopie: S,
    pub deuteranopie: S,
    pub tritanopie: S,
    pub symbole: S,
    pub opaque: S,
    pub observer: S,
    pub typo: S,
    pub taille: S,
    pub graisse: S,
    pub normale: S,
    pub grasse: S,
    pub base: S,
    pub interligne: S,
    pub rayon: S,
    pub famille: S,
    pub mono: S,
    pub proportionnel: S,
    pub incertain: S,
    pub groupe: S,
    pub repere: S,
    pub hypothese: S,
    pub exclure: S,
    pub alignement_x: S,
    pub alignement_y: S,
    pub projet: S,
    pub ouvrir: S,
    pub sauver: S,
    pub relire: S,
    pub creer: S,
    pub dupliquer: S,
    pub exigence: S,
    pub tolerance: S,
    pub propriete: S,
    pub identifiant: S,
    pub composant: S,
    pub exception: S,
    pub revision: S,
    pub invalide: S,
    pub version: S,
    pub exact: S,
    pub tolere: S,
    pub ecart: S,
    pub manque: S,
    pub conflit: S,
    pub absent: S,
    pub decalage: S,
    pub theme: S,
    pub etat: S,
    pub candidat: S,
    pub rapport: S,
    pub revenir: S,
    pub conserver: S,
    pub angle_indice: S,
    pub gauche: S,
    pub haut: S,
    pub a_droite: S,
    pub bas: S,
    pub centre: S,
    pub espacement: S,
    pub methode: S,
    pub source: S,
    pub alerte: S,
    pub ecrit: S,
    pub confirmation: S,
    pub detecter: S,
    pub apercu: S,
    pub varie: S,
}

pub struct Extraction {
    pub titre: S,
    pub texte: S,
    pub tableau: S,
    pub code: S,
    pub journaux: S,
    pub donnees: S,
    pub modele: S,
    pub lecture: S,
    pub source: S,
    pub protege: S,
    pub avant: S,
    pub apres: S,
    pub ajouter: S,
    pub dossier: S,
    pub pause: S,
    pub reprendre: S,
    pub actualiser: S,
    pub fichier: S,
    pub ligne: S,
    pub champ: S,
    pub champs: S,
    pub libelle: S,
    pub fixe: S,
    pub relative: S,
    pub reperes: S,
    pub dessiner: S,
    pub utiliser: S,
    pub nom: S,
    pub colonne: S,
    pub requis: S,
    pub repeter: S,
    pub ajout: S,
    pub dupliquer: S,
    pub retirer: S,
    pub nombre: S,
    pub devise: S,
    pub date: S,
    pub courriel: S,
    pub prefixe: S,
    pub motif: S,
    pub somme: S,
    pub options: S,
    pub importer: S,
    pub sauver: S,
    pub tester: S,
    pub invalide: S,
    pub modifie: S,
    pub selection: S,
    pub zone: S,
    pub tout: S,
    pub extraits: S,
    pub extraire_zone: S,
    pub reunir: S,
    pub monter: S,
    pub descendre: S,
    pub copier: S,
    pub vide: S,
    pub resultat: S,
    pub format: S,
    pub exporter: S,
    pub relire: S,
    pub ecarter: S,
    pub reprendre_source: S,
    pub ecartee: S,
    pub garder: S,
    pub corriger: S,
    pub proposer: S,
    pub annuler: S,
    pub ambigu: S,
    pub incertain: S,
    pub absent: S,
    pub masque: S,
    pub multiple: S,
    pub decalage: S,
    pub calcul: S,
    pub type_incorrect: S,
    pub date_ambigu: S,
    pub manque: S,
    pub doublon: S,
    pub garder_deux: S,
    pub fusion: S,
    pub separer: S,
    pub inserer: S,
    pub supprimer: S,
    pub suivant: S,
    pub changements: S,
    pub confidentiel: S,
    pub bloque: S,
    pub erreur: S,
    pub echec: S,
    pub copie: S,
    pub ecrit: S,
    pub taille: S,
    pub limite: S,
    pub fr: S,
    pub en: S,
    pub brut: S,
    pub langage: S,
    pub resultats: S,
    pub apercu: S,
    pub doute: S,
    pub valeur: S,
    pub horodatage: S,
    pub niveau: S,
    pub lien: S,
    pub message: S,
    pub nature: S,
    pub alias: S,
    pub tester_lot: S,
    pub revision: S,
}

pub struct Studio {
    pub titre: S,
    pub plan: S,
    pub page: S,
    pub format: S,
    pub langue: S,
    pub disposition: S,
    pub grille: S,
    pub avant: S,
    pub libre: S,
    pub superposition: S,
    pub editorial: S,
    pub calques: S,
    pub ajouter: S,
    pub capture: S,
    pub detail: S,
    pub texte: S,
    pub legende: S,
    pub description: S,
    pub forme: S,
    pub logo: S,
    pub fond: S,
    pub papier: S,
    pub transparent: S,
    pub uni: S,
    pub texture: S,
    pub degrade: S,
    pub harmoniser: S,
    pub marges: S,
    pub ombre: S,
    pub coins: S,
    pub bord: S,
    pub ecart: S,
    pub charte: S,
    pub modele: S,
    pub importer: S,
    pub ouvrir: S,
    pub sauver: S,
    pub sauver_modele: S,
    pub sortir: S,
    pub fermer: S,
    pub annuler: S,
    pub retablir: S,
    pub changer: S,
    pub confirmer: S,
    pub commun: S,
    pub universel: S,
    pub masquer: S,
    pub verrouiller: S,
    pub habillage: S,
    pub aucun: S,
    pub navigateur: S,
    pub ordinateur: S,
    pub tablette: S,
    pub telephone: S,
    pub barre: S,
    pub adresse: S,
    pub rogner: S,
    pub origine: S,
    pub mise_en_scene: S,
    pub conserver: S,
    pub valide: S,
    pub accorder: S,
    pub lot: S,
    pub exporter: S,
    pub partiel: S,
    pub apercu: S,
    pub partage: S,
    pub local: S,
    pub reinitialiser: S,
    pub grouper: S,
    pub degrouper: S,
    pub aligner: S,
    pub distribuer: S,
    pub centrer: S,
    pub copier: S,
    pub retirer: S,
    pub haut: S,
    pub bas: S,
    pub guide: S,
    pub lien: S,
    pub alternative: S,
    pub ajuster: S,
    pub accepter: S,
    pub rejeter: S,
    pub source: S,
    pub change: S,
    pub protection: S,
    pub ressource: S,
    pub traduction: S,
    pub langue_erreur: S,
    pub police: S,
    pub cible: S,
    pub debordement: S,
    pub illisible: S,
    pub coupe: S,
    pub collision: S,
    pub relecture: S,
    pub destination: S,
    pub vide: S,
    pub invalide: S,
    pub pret: S,
    pub inchange: S,
    pub ecrit: S,
    pub echec: S,
    pub arrete: S,
    pub prive: S,
    pub non_enregistre: S,
    pub taille: S,
    pub adapter: S,
    pub titre_min: S,
    pub rechercher: S,
    pub nom: S,
    pub autres: S,
    pub choix: S,
    pub correction: S,
    pub telecharger: S,
    pub controle: S,
    pub references: S,
}

pub struct Classement {
    pub projet: S,
    pub date: S,
    pub exemple_couleur: S,

    pub endommage: S,
    pub grille: S,
    pub liste: S,
    pub chrono: S,
    pub taille: S,

    pub apercu: S,
    pub retour: S,
    pub favoris: S,
    pub favori: S,
    pub ajouter: S,
    pub retirer: S,
    pub renommer: S,
    pub etiquettes: S,
    pub note: S,
    pub titre: S,

    pub destination: S,
    pub consultation: S,
    pub toutes: S,
    pub sans: S,
    pub adapter: S,
    pub classement: S,
    pub chercher: S,
    pub restaurer: S,
    pub partiels: S,
    pub attente: S,
    pub perime: S,
    pub echec: S,
    pub indisponible: S,
    pub du: S,
    pub au: S,
    pub application: S,
    pub fenetre: S,
    pub largeur: S,
    pub hauteur: S,
    pub couleur: S,
    pub annotee: S,
    pub vierge: S,
    pub annotation: S,
    pub champs: S,
    pub identite: S,
    pub ocr: S,
    pub textes: S,
    pub notes: S,
    pub collections: S,
    pub nom: S,
    pub enregistrer: S,
    pub effacer: S,
    pub historique: S,
    pub retenir: S,
    pub recherche: S,
    pub aucun: S,
    pub reconstruire: S,
    pub revoir: S,
    pub cibles: S,
    pub mixte: S,
    pub simuler: S,

    pub annuler: S,
    pub refus: S,
    pub conflit: S,
    pub succes: S,
    pub precedent: S,
    pub suggestion: S,
    pub ignorer: S,
    pub corriger: S,
    pub terminal: S,
    pub formulaire: S,
    pub portrait: S,
    pub paysage: S,
    pub annote: S,
    pub indice: S,
    pub pixels: S,
    pub octets: S,
    pub similaire: S,
    pub rafale: S,
    pub forme: S,
    pub regles: S,
    pub nouvelle: S,
    pub activer: S,
    pub desactiver: S,
    pub appliquer: S,
    pub regle_aide: S,
    pub similaires: S,
    pub analyser: S,
    pub par_image: S,
    pub externe: S,
    pub differente: S,
    pub empiler: S,
    pub separer: S,
    pub exclure: S,
    pub couverture: S,
    pub deplier: S,
    pub pile: S,
    pub affiches: S,
    pub comparer: S,
    pub suivi: S,
    pub instantane: S,
    pub retouche: S,
    pub prise: S,
    pub guide: S,
    pub studio: S,
    pub export: S,
    pub ticket: S,
    pub usage: S,
    pub aucune: S,
    pub rompu: S,
    pub ouvrir: S,
    pub approuver: S,
    pub protection: S,
    pub nettoyer: S,
    pub espace: S,
    pub fichiers: S,
    pub partages: S,
    pub attention: S,
    pub corbeille: S,
    pub arrivee: S,

    pub sauver: S,

    pub verrou: S,
    pub analyse: S,

    pub selection: S,
    pub aide_rapide: S,
}

pub struct Espaces {
    pub petit: S,
    pub normal: S,
    pub grand: S,

    pub titre: S,
    pub express: S,
    pub documentation: S,
    pub prive: S,
    pub comparaison: S,
    pub studio: S,
    pub personnalise: S,
    pub navigation: S,
    pub objets: S,
    pub reglages: S,
    pub bibliotheque: S,
    pub masques: S,
    pub reperer: S,
    pub repere: S,
    pub protege: S,
    pub vide: S,
    pub nom: S,
    pub texte: S,
    pub corriger: S,
    pub invalide: S,
    pub verrouiller: S,
    pub deverrouiller: S,
    pub cacher: S,
    pub montrer: S,
    pub caches: S,
    pub verrouilles: S,
    pub selection: S,
    pub choisis: S,
    pub mixte: S,
    pub annotation: S,
    pub outil: S,
    pub tip: S,
    pub couleur: S,
    pub taille: S,
    pub groupe: S,
    pub grouper: S,
    pub dissocier: S,
    pub plan: S,
    pub monter: S,
    pub descendre: S,
    pub premier: S,
    pub dernier: S,
    pub aligner: S,
    pub gauche: S,
    pub droite: S,
    pub milieu: S,
    pub haut: S,
    pub bas: S,
    pub centre: S,
    pub horizontal: S,
    pub vertical: S,
    pub actions: S,
    pub chercher: S,
    pub aucun: S,
    pub indisponible: S,
    pub clavier: S,
    pub ancrer: S,
    pub fermer: S,
    pub reinitialiser: S,
    pub concentration: S,
    pub sortir: S,
    pub ajuster: S,
    pub reel: S,
    pub proteger: S,
    pub ordinaire: S,
    pub precaution: S,
    pub disposition: S,
    pub incident: S,
    pub retablir: S,
    pub annuler: S,
    pub copier: S,
    pub ouvrir: S,
    pub exporter: S,
    pub apercu: S,
    pub supprimer: S,
    pub tout: S,
    pub publier: S,
    pub aide_choix: S,
    pub presentation: S,
    pub desancrer: S,
    pub pas_de_sortie: S,
    pub modifier_profil: S,
    pub reduire: S,
    pub agrandir: S,
    pub zoomer: S,
    pub dezoomer: S,
    pub masque_unique: S,
    pub filtrer: S,
    pub aucun_objet: S,
}

pub struct Maquette {
    pub titre: S,
    pub observer: S,
    pub proposer: S,
    pub nouvelle: S,
    pub variante: S,
    pub creer: S,
    pub supprimer: S,
    pub ouvrir: S,
    pub enregistrer: S,
    pub comparer: S,
    pub controle: S,
    pub quitter: S,
    pub abandonner: S,
    pub gomme: S,
    pub deplacer: S,
    pub copier: S,
    pub libelle: S,
    pub aspect: S,
    pub detecter: S,
    pub analyse: S,
    pub limite: S,
    pub choisir: S,
    pub avertir: S,
    pub effets: S,
    pub origine: S,
    pub cible: S,
    pub fond: S,
    pub gras: S,
    pub adapter: S,
    pub couleur: S,
    pub police: S,
    pub normal: S,
    pub actif: S,
    pub selection: S,
    pub desactive: S,
    pub gauche: S,
    pub centre: S,
    pub droite: S,
    pub aligner: S,
    pub repartir: S,
    pub alerte: S,
    pub valider: S,
    pub approuve: S,

    pub ticket: S,
    pub reperes: S,
    pub apercu: S,
    pub sortie: S,
    pub fermer: S,
    pub ecrit: S,
    pub vide: S,
    pub illisible: S,
    pub autre: S,
    pub conflit: S,
    pub texture: S,
    pub deborde: S,
    pub chevauche: S,
    pub accepter: S,
    pub confidentiel: S,
    pub controle_manuel: S,
    pub explication: S,
    pub notes: S,

    pub reprendre: S,
    pub suite: S,
    pub deja: S,
    pub incertain: S,
    pub masques: S,
    pub garder: S,

    pub original: S,
    pub suivi: S,
    pub auto: S,
    pub absent: S,
    pub ecart: S,
    pub conforme: S,
    pub avant: S,
    pub apres: S,
    pub annuler: S,

    pub lecture: S,
    pub controle_titre: S,
    pub aucun: S,
    pub entrer: S,
    pub distance: S,
    pub reference: S,
    pub format: S,
    pub analyse_erreur: S,
}

pub struct Illustration {
    pub commun: S,
    pub variante: S,
    pub passer: S,
    pub traite: S,
    pub ecarte: S,
    pub echec_lot: S,
    pub nouvel_essai: S,
    pub copie: S,
    pub lot_pause: S,
    pub lot_suite: S,
    pub lot_aide: S,
    pub proposition: S,
    pub trouver: S,

    pub titre: S,
    pub originale: S,
    pub simplifiee: S,
    pub autonome: S,
    pub avis: S,
    pub choisir: S,
    pub barre: S,
    pub aplat: S,
    pub arrondi: S,
    pub disque: S,
    pub image: S,
    pub plus: S,
    pub palette: S,
    pub extraire: S,
    pub proposer: S,
    pub categories: S,
    pub detail: S,
    pub textes: S,
    pub boutons: S,
    pub tableaux: S,
    pub images: S,
    pub entetes: S,
    pub cibles: S,
    pub conflit: S,
    pub tracer: S,
    pub objets: S,
    pub conserver: S,
    pub appliquer: S,
    pub effacer: S,
    pub vider: S,
    pub gauche: S,
    pub haut: S,
    pub centrer: S,
    pub alerte: S,
    pub verifier: S,
    pub accepter: S,
    pub ignorer: S,
    pub ocr: S,
    pub indisponible: S,
    pub aucune: S,
    pub controle: S,
    pub svg: S,
    pub pret: S,
    pub revoir: S,
    pub svg_refus: S,
    pub termine: S,
    pub echec: S,
    pub retour: S,
    pub styles: S,
    pub associer: S,
    pub charger: S,
    pub nom: S,
    pub lot: S,
    pub exclure: S,
    pub serie: S,
}

pub struct Procedure {
    pub pause_action: S,
    pub proposer: S,
    pub libelles: S,
    pub aucun: S,
    pub choix: S,
    pub menu: S,
    pub memoire: S,
    pub protection: S,

    pub titre: S,
    pub autorisation: S,
    pub choisir: S,
    pub demarrer: S,
    pub pause: S,
    pub actif: S,
    pub arret: S,
    pub reprendre: S,
    pub retirer: S,
    pub abandonner: S,
    pub hors_perimetre: S,
    pub indisponible: S,
    pub manuel: S,
    pub geste: S,
    pub groupes: S,
    pub grouper: S,
    pub separer: S,
    pub restaurer: S,
    pub choisir_image: S,
    pub cible: S,
    pub clic: S,
    pub glisser: S,
    pub affecter: S,
    pub sans_suivi: S,
    pub prendre: S,
    pub terminer: S,
    pub meme_image: S,
    pub perimetre: S,
}

pub struct ModeOperatoire {
    pub rapprocher: S,
    pub texte_change: S,
    pub choix_texte: S,
    pub conflit: S,
    pub base: S,
    pub auteur: S,
    pub proposition: S,
    pub fusion: S,
    pub garder: S,
    pub resolu: S,
    pub refuser: S,
    pub conserver: S,
    pub texte_perime: S,

    pub guides: S,
    pub guide_invalide: S,
    pub prive: S,
    pub validee: S,
    pub brouillon: S,
    pub ouvrir: S,
    pub sauver: S,
    pub approuver: S,
    pub revision_requise: S,
    pub enregistre: S,
    pub dupliquer: S,
    pub ajouter: S,
    pub rattacher: S,
    pub masques: S,
    pub valider: S,
    pub revoir: S,
    pub filtre: S,
    pub suivante: S,
    pub ouvrir_confirmer: S,
    pub confirmer: S,
    pub absence: S,
    pub modifiee: S,
    pub apercu_guide: S,
    pub termine: S,
    pub aucune: S,
    pub agrandir: S,
    pub progression: S,
    pub etats: [S; 5],

    /// Le bouton de la barre et l'entrée du menu d'une capture.
    pub exporter: S,
    pub titre_du_dialogue: S,
    pub explication: S,
    pub titre: S,
    /// Le titre, et le nom du dossier, quand on n'en tape pas.
    pub titre_par_defaut: S,
    /// Le mot qui intitule chaque étape dans le texte exporté : `Étape 2`.
    pub etape: S,
    pub invite_de_legende: S,
    pub monter: S,
    pub descendre: S,
    pub retirer: S,
    pub nombre_d_etapes: fn(usize) -> String,
    /// Le bouton qui exporte, et qui demande où.
    pub exporter_vers: S,
    pub en_cours: S,
    pub choisir_le_dossier: S,
    /// Le début du message qui dit l'export fait ; le filigrane et le dossier le suivent.
    pub exporte: S,
    pub echec: fn(&str) -> String,
    pub interrompu: S,
}

pub struct Comparaison {
    pub reperes: S,
    pub essais: S,
    pub version: S,
    pub nom_essai: S,
    pub definir: S,
    pub adopter: S,
    pub confirmation: S,
    pub confirmer: S,
    pub rejouer: S,
    pub restaurer: S,
    pub prive: S,
    pub introuvable: S,
    pub enregistre: S,
    pub rejouer_zone: S,

    pub comparer: S,
    pub autre: S,
    pub coller: S,
    pub reprendre: S,
    pub depot: S,
    pub assembler: S,
    pub ouvrir: S,
    pub avant: S,
    pub apres: S,
    pub inverser: S,
    pub vues: [S; 3],
    pub regles: [S; 3],
    pub calages: [S; 3],
    pub seuil: S,
    pub ajouter: S,
    pub retirer: S,
    pub precedent: S,
    pub suivant: S,
    pub legende: S,
    pub incompatible: S,
    pub attente: S,
    pub verdicts: [S; 4],
    pub erreurs: [S; 9],
    pub exporter: S,
    pub exporte: S,
    pub original: S,
    pub impossible: S,
    pub choisir: S,
    pub remise: S,
    pub position: S,
    pub opacite: S,
    pub invalide: S,
    pub bilan: fn(usize, u64, u64, f64) -> String,
    pub deplacement: fn(i32, i32, u64) -> String,
    pub dimensions: fn(u32, u32) -> String,
    pub densite: fn(f64) -> String,
}

pub struct PartageImage {
    pub confidentiel: S,
    pub memoire: S,
    pub existant: S,
    pub limites: S,
    pub verification_requise: S,
    pub sans_archive: S,
    pub impossible: S,
    pub fermeture: S,
    pub ignorer: S,

    pub titre: S,
    pub retour: S,
    pub copie: S,
    pub png: S,
    pub aucun: S,
    pub ajuster: S,
    pub perso: S,
    pub ticket: S,
    pub message: S,
    pub document: S,
    pub reperes: S,
    pub limite: S,
    pub attente: S,
    pub interrompu: S,
    pub controle: S,
    pub sur_demande: S,
    pub alerte: S,
    pub toujours: S,
    pub regles: S,
    pub risques: [S; 5],
    pub conseils: [S; 5],
    pub bloque: S,
    pub continuer: S,
    pub ok: S,
    pub corriger: S,
    pub ranger_copier: S,
    pub revoir: S,
    pub infos: fn(u32, u32, usize, usize) -> String,
    pub largeur: fn(u32, f32) -> String,
}

pub struct Profils {
    pub titre: S,
    pub complet: S,
    pub autres: S,
    pub personnaliser: S,
    pub nom: S,
    pub nouveau: S,
    pub dupliquer: S,
    pub reinitialiser: S,
    pub avant: S,
    pub apres: S,
    pub retirer: S,
    pub ajouter: S,
    pub visible: S,
    pub masque: S,
    pub aide: S,
    pub invalide: S,
    pub prereglage: S,
    pub dernier: S,
    pub basculer: S,
    pub proprietes: S,
    pub commandes: S,
    pub indisponible: S,
    pub echec: fn(&str) -> String,
}
