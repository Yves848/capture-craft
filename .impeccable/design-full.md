---
name: Capture-Craft
description: L'éditeur d'annotation de Capture-Craft — chez lui sur chaque système, fait des contrôles de macOS sur un Mac, avec l'allure de Windows 11 ou de GNOME ailleurs, l'accent du système, et des icônes dessinées qui font le geste de leur outil.
colors:
  macos-clair-chrome: "#ffffff"
  macos-clair-toile: "#f6f6f6"
  macos-clair-filet: "#e6e6e6"
  macos-clair-texte: "#272727"
  macos-clair-texte_second: "#808080"
  macos-clair-plateau: "#fbfbfb"
  macos-clair-bord_plateau: "#d6d6d6"
  macos-clair-actif: "#cccccc"
  macos-clair-accent: "#007aff"
  macos-clair-bouton: "#e8e8e8"
  macos-clair-fenetre: "#fbfbfb"
  macos-sombre-chrome: "#1e1e1e"
  macos-sombre-toile: "#282828"
  macos-sombre-filet: "#343434"
  macos-sombre-texte: "#dddddd"
  macos-sombre-texte_second: "#9a9a9a"
  macos-sombre-plateau: "#1c1c1c"
  macos-sombre-bord_plateau: "#333333"
  macos-sombre-actif: "#464646"
  macos-sombre-accent: "#007aff"
  macos-sombre-bouton: "#2e2e2e"
  macos-sombre-fenetre: "#1c1c1c"
  windows-clair-chrome: "#f3f3f3"
  windows-clair-toile: "#eeeeee"
  windows-clair-filet: "#e5e5e5"
  windows-clair-texte: "#1a1a1a"
  windows-clair-texte_second: "#5c5c5c"
  windows-clair-accent: "#0067c0"
  windows-clair-bouton: "#fbfbfb"
  windows-clair-bord_bouton_bas: "#cccccc"
  windows-clair-fenetre: "#ffffff"
  windows-clair-pied_dialogue: "#f3f3f3"
  windows-sombre-chrome: "#202020"
  windows-sombre-toile: "#1c1c1c"
  windows-sombre-filet: "#323232"
  windows-sombre-texte: "#ffffff"
  windows-sombre-texte_second: "#cccccc"
  windows-sombre-accent: "#4cc2ff"
  windows-sombre-sur_accent: "#000000"
  windows-sombre-bouton: "#2d2d2d"
  windows-sombre-fenetre: "#2c2c2c"
  linux-clair-chrome: "#ffffff"
  linux-clair-toile: "#fafafb"
  linux-clair-filet: "#e0e0e1"
  linux-clair-texte: "#333338"
  linux-clair-texte_second: "#75757a"
  linux-clair-actif: "#dbdbdc"
  linux-clair-accent: "#3584e4"
  linux-clair-bouton: "#ebebec"
  linux-sombre-chrome: "#2e2e32"
  linux-sombre-toile: "#222226"
  linux-sombre-filet: "#1d1d21"
  linux-sombre-texte: "#ffffff"
  linux-sombre-texte_second: "#a1a1a3"
  linux-sombre-actif: "#4d4d51"
  linux-sombre-accent: "#3584e4"
  linux-sombre-bouton: "#434347"
  linux-sombre-fenetre: "#36363a"
  annotation-rouge: "#e5484d"
  annotation-orange: "#f76b15"
  annotation-jaune: "#ffd60a"
  annotation-vert: "#30a46c"
  annotation-bleu: "#0090ff"
  annotation-noir: "#111111"
  annotation-blanc: "#ffffff"
typography:
  macos-body:
    fontFamily: "SF Pro (SFNS, taille optique 17), Inter à défaut"
    fontSize: "13px"
    fontWeight: 400
  macos-heading:
    fontFamily: "SF Pro (SFNS, taille optique 17)"
    fontSize: "17px"
    fontWeight: 590
  windows-body:
    fontFamily: "Segoe UI Variable (taille optique 10,5), Segoe UI, Inter à défaut"
    fontSize: "14px"
    fontWeight: 400
  windows-heading:
    fontFamily: "Segoe UI Variable"
    fontSize: "20px"
    fontWeight: 600
  linux-body:
    fontFamily: "Inter"
    fontSize: "14.67px"
    fontWeight: 400
  linux-heading:
    fontFamily: "Inter Bold"
    fontSize: "20px"
    fontWeight: 700
rounded:
  macos-controle: "7px"
  macos-capsule: "50%"
  macos-menu: "10px"
  macos-fenetre: "22px"
  windows-controle: "4px"
  windows-menu: "8px"
  windows-fenetre: "8px"
  linux-controle: "6px"
  linux-menu: "12px"
  linux-fenetre: "12px"
spacing:
  macos-barre-outils: "52px"
  macos-marge-barre: "8px"
  windows-barre-outils: "48px"
  windows-marge-barre: "10px"
  windows-ecart: "4px"
  linux-barre-outils: "47px"
  linux-marge-barre: "6px"
  linux-ecart: "6px"
components:
  macos-plateau:
    backgroundColor: "{colors.macos-clair-plateau}"
    rounded: "{rounded.macos-capsule}"
    height: "36px"
  macos-outil-actif:
    backgroundColor: "{colors.macos-clair-actif}"
    textColor: "{colors.macos-clair-texte}"
    rounded: "{rounded.macos-capsule}"
    width: "36px"
    height: "28px"
  macos-bouton-principal-de-barre:
    backgroundColor: "{colors.macos-clair-accent}"
    textColor: "#ffffff"
    rounded: "{rounded.macos-capsule}"
    height: "36px"
  windows-bouton-icone:
    backgroundColor: "transparent"
    textColor: "{colors.windows-clair-texte}"
    rounded: "{rounded.windows-controle}"
    width: "36px"
    height: "32px"
  windows-outil-actif:
    backgroundColor: "{colors.windows-clair-accent}"
    textColor: "#ffffff"
    rounded: "{rounded.windows-controle}"
  windows-bouton:
    backgroundColor: "{colors.windows-clair-bouton}"
    textColor: "{colors.windows-clair-texte}"
    rounded: "{rounded.windows-controle}"
    height: "32px"
  linux-bouton-icone:
    backgroundColor: "transparent"
    textColor: "{colors.linux-clair-texte}"
    rounded: "{rounded.linux-controle}"
    width: "34px"
    height: "34px"
  linux-outil-actif:
    backgroundColor: "{colors.linux-clair-actif}"
    textColor: "{colors.linux-clair-texte}"
    rounded: "{rounded.linux-controle}"
---

# Design System: Capture-Craft

Ce document décrit l'interface telle qu'elle est construite depuis l'issue #16 :
- `app/src/apparence.rs` porte les mesures et les jetons de chaque système ;
- `app/src/natif.rs` porte ce que le système en dit au lancement ;
- `app/src/composants.rs` porte les contrôles, `app/src/icones.rs` les icônes ;
- `app/src/plateforme.rs` porte la barre de titre ;
- `app/src/appli.rs`, `gestionnaire.rs`, `chaine.rs` et `selection.rs` portent les fenêtres.

L'interface est dessinée par egui : il n'y a ni CSS ni page web. Les valeurs en `px` sont des
points d'egui.

Il y a **trois allures**, une par système, et chacune existe en thème clair et en thème
sombre ([ADR 0021](../docs/adr/0021-l-application-prend-l-allure-de-chaque-systeme-egui-garde.md)).
L'en-tête donne leurs valeurs relevées, préfixées du système et du thème. Au lancement, le
système remplace une partie de ces valeurs (voir *Ce que le système dit*).

## Overview

**Creative North Star: « Chez soi »**

Sur un Mac, Capture-Craft est fait des contrôles de macOS eux-mêmes : barres, recherche,
alertes et accueil sont ceux d'AppKit, egui ne dessine que le contenu (ADR 0024). Sur un PC,
il a l'air d'une application de Windows 11 ; sous GNOME, d'une application libadwaita.
Chaque système garde :
- ses mesures, sa police et ses coins ;
- son accent et la façon de montrer l'outil en main ;
- l'ordre de ses boutons de dialogue.

L'outil se fond parmi ses voisins : on l'ouvre plusieurs fois par semaine pour quelques
secondes, et rien ne doit y surprendre.

L'originalité ne se met pas dans le chrome, mais dans les icônes. Sous Windows et GNOME, et
dans le contenu sur le Mac, elles sont tracées dans le code au trait, sur une grille de 20
unités ; le chrome de macOS prend les SF Symbols, sauf là où aucun ne dit la chose. Au survol,
chacune fait le geste de son outil : la flèche s'allonge, le rectangle s'étire, le masque
se pixellise (ADR 0009). Un seul geste de plaisir s'y ajoute : Copier répond lui-même, son
icône devient une coche.

L'image de l'utilisateur reste la seule chose vive de l'écran.

**Key Characteristics:**
- L'allure du système qui fait tourner l'application ; `CAPTURE_CRAFT_SYSTEME=macos|windows|linux`
  impose celle d'un autre, pour la voir sans lui. Hors du Mac, `macos` montre l'imitation
  dessinée de l'ADR 0021, qui n'est plus ce que voit le Mac.
- Le thème du système, clair ou sombre ; `CAPTURE_CRAFT_THEME=clair|sombre` l'impose.
- L'accent du système, lu au lancement, avec une encre posée dessus qui reste lisible.
- Le contraste augmenté de macOS et la réduction des animations des trois systèmes, suivis.
- Des icônes dessinées, animées au survol, partout sauf dans le chrome de macOS.

## Sur le Mac : les contrôles du système

Sous macOS, `chrome.rs` décrit les barres, et `appkit.rs` les réalise en AppKit
([ADR 0024](../docs/adr/0024-sous-macos-le-chrome-est-fait-de-controles-appkit-egui-garde.md)) :

- **barre d'outils** : une `NSToolbar` au style unifié, le titre du document à gauche. Le
  début et le bout vont par capsules de boutons ; les outils, au centre, sont un
  `NSToolbarItemGroup` segmenté ; « Copier » est l'action principale, teintée de l'accent
  sous macOS 26 (`NSToolbarItemStyle.prominent`), un bouton ordinaire avant ;
- **barre des réglages** : un accessoire de la barre de titre, sous la barre d'outils, de
  40. Le nom de l'outil en semi-gras, puis des `NSSegmentedControl` — formes, motifs,
  tailles, pastilles de couleur —, et un `NSStepper` pour le numéro de l'étape ;
- **recherche** : le `NSSearchToolbarItem` de la bibliothèque ;
- **alerte** : `NSAlert`, en feuille sur la fenêtre. *Enregistrer* par défaut, *Annuler* à
  Échap, *Ne pas enregistrer* à ⌘D ;
- **document** : le point du bouton de fermeture quand des annotations ne sont pas
  enregistrées, et le fichier dans le titre ;
- **accueil** : des vues AppKit posées sur la fenêtre, dont egui ne peint que le fond. La
  fenêtre grandit quand ses lignes ne tiennent plus.

Le glisser vers une autre application part de la grille de la bibliothèque : AppKit ne sait
pas glisser depuis une barre d'outils. Le reste — toile, tiroir, barre d'état, vignette,
sélection, réglages — est dessiné par egui, aux mesures de macOS ci-dessous.

## Ce que le système dit

`natif::lire()` interroge le système une fois, au lancement :

- **macOS** :
  - ses couleurs dynamiques, lues dans les deux apparences, avec le réglage *Augmenter le
    contraste* : `windowBackgroundColor`, `underPageBackgroundColor`, `separatorColor`,
    `labelColor`, `secondaryLabelColor`, `tertiaryLabelColor`, `controlAccentColor`,
    `selectedContentBackgroundColor`, `systemRedColor`… ;
  - le réglage *Réduire les animations* ;
  - sa version : avant macOS 26, les mesures de macOS 14-15, sans capsules.
- **Windows** :
  - la palette de la couleur d'accentuation (`AccentPalette`, au registre) : Dark1 en
    clair, Light2 en sombre, comme Fluent ;
  - le réglage des animations (`SPI_GETCLIENTAREAANIMATION`).
- **GNOME** : `accent-color` et `enable-animations`, par `gsettings`.

Ce qui est lu remplace le relevé (`Jetons::du_systeme`). L'accent survolé et l'accent pressé
s'en dérivent. L'encre posée sur l'accent est recalculée : blanche ou noire, selon le
contraste. Ce qui ne se lit pas garde la valeur relevée.

## Colors

Un chrome neutre, celui du système. Un accent, celui du système. Un rouge réservé aux icônes
d'échec.

### Accent
- **Accent** (`accent`) :
  - l'action principale (« Copier », le bouton principal d'un dialogue) ;
  - l'anneau de la pastille choisie, le cadre de sélection, le curseur ;
  - le point « non enregistré », la zone de dépôt.

  Sous Windows, c'est aussi l'outil en main. Sous macOS, c'est le survol des menus.
- **Accent survolé / pressé** (`accent_survol`, `accent_presse`) :
  - macOS ne change pas le bouton survolé, et l'assombrit pressé ;
  - Fluent l'éclaircit vers la palette au survol et à l'appui ;
  - libadwaita l'éclaircit au survol et l'assombrit à l'appui.
- **Encre sur l'accent** (`sur_accent`) : blanche, sauf sur un accent clair. C'est le cas de
  Windows sombre, dont l'encre est noire.
- **Sélection** (`selection`) : une case choisie de la bibliothèque.
  - macOS : `selectedContentBackgroundColor`, plus sombre que l'accent.
  - Ailleurs : l'accent.

### Neutral
- **Chrome** (`chrome`) : le fond des barres.
  - macOS : la fenêtre blanche, ou `#1e1e1e` en sombre.
  - Windows : Mica sans transparence, `#f3f3f3` / `#202020`.
  - GNOME : la barre d'en-tête.
- **Toile** (`toile`) : le fond sous la capture. Elle reste en retrait du chrome.
- **Plateau** (`plateau`, `bord_plateau`) : macOS 26 seulement, la capsule qui groupe des
  boutons de la barre.
- **Actif** (`actif`, `sur_actif`) : l'outil en main.
  - macOS : une pastille grise, `#cccccc` / `#464646`.
  - Windows : l'accent.
  - GNOME : un gris de bouton coché.
- **Filet** (`filet`) : les séparateurs d'un pixel.
- **Encre** (`texte`), **seconde** (`texte_second`), **éteinte** (`texte_eteint`).
- **Voiles** (`survol`, `presse`) : noirs en clair, blancs en sombre, d'une opacité propre à
  chaque système.
- **Bouton** (`bouton`, `bord_bouton`, `bord_bouton_bas`) : le bouton de texte ordinaire.
  - macOS : un gris plein, sans bord.
  - Windows : blanc à bord fin, plus sombre en bas, pour l'élévation de Fluent.
  - GNOME : un gris plein.
- **Fenêtre** (`fenetre`) : le fond des dialogues, des menus et des infobulles.
- **Pied de dialogue** (`pied_dialogue`) : Windows, la bande des boutons du `ContentDialog`.
- **Champ** (`champ`, `bord_champ`), **creux** (`groupe`), **bandeau** (`bandeau`,
  `sur_bandeau`), **ombre de la capture** (`ombre_capture`).

### Signal
- **Échec** (`erreur`) : une couleur de **graphisme**, pas de texte. L'icône d'alerte la
  porte, et le message s'écrit dans l'encre ordinaire. `erreur_sur_bandeau` vaut sur le
  bandeau.

### Couleurs d'annotation
Les sept pastilles de la barre de réglages (`annotation-*`) sont la matière de l'image, pas
celle de l'interface. Elles ne changent pas d'un système à l'autre et ne servent jamais au
chrome.

### Named Rules
**The System Accent Rule.** L'accent est celui du système, et c'est la seule couleur
saturée du chrome. Il dit « principal, choisi, en main », rien d'autre. Une seule action
principale pleine par barre.

**The Contrast Floor Rule.** Toute paire texte/fond vaut au moins 4,5:1, dans les six jeux.
`chaque_texte_se_lit_sur_son_fond` le vérifie, dans `apparence.rs`. Les exceptions sont
nommées à 3:1, et seulement là où le système lui-même descend plus bas :
- le texte second de macOS clair et de GNOME ;
- le texte sur l'accent sous macOS et GNOME ;
- l'accent pressé sous Windows.

Le texte des contrôles désactivés est dispensé de contraste. Une couleur nouvelle entre dans
ce test, ou n'entre pas.

**The Named Role Rule.** Le code des fenêtres ne nomme aucune couleur ni aucune mesure : il
les demande à `apparence::jetons` et à `apparence::mesures`. Un jeton nouveau reçoit sa
valeur dans les six jeux.

## Typography

| Système | Police | Texte | Petit, état | Titre | Grand titre |
|---|---|---|---|---|---|
| macOS | SF Pro, dessin « Text » (taille optique 17), 400 et 590 | 13 | 11 | 13 semi-gras | 17 semi-gras |
| Windows | Segoe UI Variable (taille optique 10,5), 400 et 600 ; Segoe UI à défaut | 14 | 12 | 20 semi-gras | 20 semi-gras |
| GNOME | Inter, Inter Bold | 14,67 (11 pt) | 12 | 20 gras | 20 gras |

Inter vient en dernier recours partout. C'est aussi la police du texte des annotations, qui
doit être la même sur toutes les machines (ADR 0006). La police d'un autre système n'est
jamais cherchée : sous `CAPTURE_CRAFT_SYSTEME=windows` sur un Mac, le texte est en Inter.

### Named Rules
**The One Family Rule.** La police du système, deux graisses, ses tailles. Inter seulement à
sa place.

## Layout

L'éditeur empile quatre zones, de hauteur fixe sauf la toile :

| | macOS 26 | Windows 11 | GNOME |
|---|---|---|---|
| Barre d'outils | 52, fondue avec la barre de titre | 48, sous la barre de titre du système | 47 |
| Barre de réglages | 36 | 40 | 40 |
| Barre d'état | 26 | 28 | 30 |
| Bouton d'icône | 36 × 28, icône 18, sans écart | 36 × 32, icône 20, 4 d'écart | 34 × 34, icône 16, 6 d'écart |
| Marge de la barre | 8, et les boutons de la fenêtre à gauche | 10 | 6 |
| Largeur minimale | 920 | 860 | 840 |

- **Barre d'outils** :
  - **à gauche** : le tiroir de la bibliothèque ; Ouvrir et Enregistrer ; Annuler et
    Rétablir. Chaque groupe est dans sa capsule sous macOS 26, et les groupes sont séparés
    par un filet ailleurs ;
  - **au centre** : les treize outils, Projecteur, Loupe et Cadre compris, centrés tant que
    les côtés le permettent ;
  - **à droite** : Exporter, puis « Copier », l'action principale de la barre.

  Sous macOS, la barre commence après les boutons de la fenêtre (x = 79 + 13) ; ses vides
  déplacent la fenêtre, et un double-clic y fait ce que le Dock demande
  (`AppleActionOnDoubleClick`). La largeur minimale est vérifiée avec la barre entière, dans
  les trois allures.
- **Barre de réglages** : le nom de l'outil et sa touche, dans une colonne fixe — ou
  « Annotation choisie », « 3 annotations choisies » —, puis :
  - pour le masque et la sélection, la forme de la zone : rectangle, ellipse, lasso, main
    levée, en pointillé (issue #20) ;
  - les pastilles — pour le fond du cadre, des pastilles dégradées, au bord adouci comme
    celui des pastilles unies ;
  - le motif, la forme ou les tailles ; pour le projecteur et la loupe, rectangle ou
    ellipse, puis la densité du voile ou le grossissement ;
  - pour l'étape, son numéro dans un compteur.

  Supprimer est à droite quand une annotation au moins est choisie. La sélection sans rien
  de choisi ne montre que la forme de sa zone : une couleur ou une taille n'y agiraient sur
  rien.
- **Loupe choisie** : sur la toile, le détail qu'elle agrandit, cerné d'un pointillé blanc
  sur un trait d'accent — sa lentille peut être loin de lui (issue #44).
- **Zone en cours** : sur la toile, le bord de la zone qu'on trace, blanc cerné de sombre
  pour se voir sur toute image ; les sommets du lasso en pastilles, le premier plus gros —
  un clic dessus le referme.
- **Tiroir de la bibliothèque** (issue #15) : à gauche, sous les barres. Il porte en tête le
  champ de recherche du système.
- **Toile** : la capture, centrée, jamais agrandie au-delà d'un pixel d'image par pixel
  d'écran, son coin calé sur la grille des pixels.

**Accueil** : 520 × 330 sous macOS, 580 × 350 sous Windows, 600 × 360 sous GNOME. Les
textes y sont plus longs sous Windows et GNOME, à cause des polices plus grandes. Dessiné par
egui, il grandit quand ses lignes — une mise à jour, un message — ne laissent plus 12 points
au-dessus du pied, et revient à sa taille quand elles partent ; AppKit mesure ses vues.

### Named Rules
**The Canvas Owns The Window Rule.** Le chrome a une hauteur fixe ; tout le reste revient à
la toile. La barre d'état disparaît quand elle n'a rien à dire.

## Elevation & Depth

Le chrome est plat. Les ombres sont réservées à ce qui flotte au-dessus : la capture, les
dialogues, les menus, le bandeau, et sous macOS 26 les capsules de la barre, d'une ombre à
peine visible.

- **Dialogue** :
  - alerte de macOS : `0 12px 40px` ;
  - `ContentDialog` (élévation 128 de Fluent) : `0 32px 64px` ;
  - libadwaita : `0 4px 24px`.
- **Bandeau** :
  - gélule : `0 4px` ;
  - carte Fluent : `0 8px`.
- **Capture** : `ombre_capture`, avec un filet extérieur d'un pixel.

## Shapes

| | macOS 26 | Windows 11 | GNOME |
|---|---|---|---|
| Contrôle | 7 ; outil en main et boutons de barre en capsule | 4 | 6 |
| Menu, infobulle | 10 | 8 | 12 |
| Dialogue | 22 | 8 | 12 |
| Touche dessinée | 5 | 4 | 5 |

Sous macOS 14-15, il n'y a pas de capsules : contrôles et outil en main à 6, fenêtres à 10.
Une capsule est bornée à la demi-hauteur de ce qu'elle arrondit (`arrondi_de`). La capture
garde ses angles droits : c'est l'image de l'utilisateur.

## Components

### Boutons de barre
- **macOS 26** :
  - les boutons se groupent dans des capsules de verre (`plateau`, 36 de haut, liseré
    `bord_plateau`, ombre d'un point) ;
  - un groupe exclusif, celui des outils, est un contrôle segmenté : des filets de segment
    entre les boutons et l'outil en main sur une pastille `actif` en capsule ;
  - « Copier » est une capsule pleine d'accent, de la hauteur des plateaux.
- **Windows 11** :
  - des boutons nus de 36 × 32, voile de survol, coins de 4 ;
  - l'outil en main est plein d'accent, comme un `ToggleButton` coché ;
  - « Copier » est un bouton d'accent de 32.
- **GNOME** :
  - des boutons plats de 34, voile au survol ;
  - l'outil en main est sur un gris de bouton coché ;
  - « Copier » est un bouton `suggested-action`.

Survol en 180 ms (cubic-out), retour en 140 ms ; appui en 70 ms. Tout passe par
`apparence::duree`, qui rend 0 quand le système demande moins d'animations.

### Copier répond
La copie réussie, qu'elle vienne du bouton ou du clavier, change l'icône de Copier en
coche :
- elle entre en 0,22 s, en `back_out` ;
- elle reste 1,4 s ;
- elle repart en 0,2 s.

Il en va de même dans l'éditeur, la bibliothèque et la vignette. `composants::cle(nom)`
désigne le bouton, et `composants::confirmer(ctx, cle)` le fait répondre. Avec moins
d'animations, la coche paraît et disparaît sans mouvement.

### Dialogue à trois issues
`composants::dialogue` prend la forme du système :

| | macOS | Windows 11 | GNOME |
|---|---|---|---|
| Forme | alerte de 260 de large, icône de l'application de 56, titre et texte centrés, boutons empilés de 28 | `ContentDialog` de 520, titre de 20, boutons côte à côte dans une bande `pied_dialogue` | `AdwAlertDialog` de 440, titre et texte centrés, boutons côte à côte, ou empilés à l'envers s'ils ne tiennent pas |
| Ordre | principale, Annuler, autre | principale, autre, Annuler | Annuler, autre, principale |

Dans les trois formes :
- ↩ choisit la principale ;
- Échap, ou un clic hors du dialogue, annule ;
- les guillemets d'un nom de fichier portent des espaces insécables.

### Champ de recherche
`composants::champ_de_recherche` dessine, selon le système :
- macOS 26 : une capsule de plateau, loupe à gauche ;
- macOS 14-15 : un champ arrondi bordé ;
- Windows : un champ Fluent, souligné d'accent au focus ;
- GNOME : une entrée grise, anneau d'accent au focus.

Une croix efface la recherche, et Échap aussi.

### Bandeau des messages
- **macOS et GNOME** : une gélule `bandeau`, sombre, flottant à 20 du bas de la toile.
- **Windows** : une carte Fluent, qui suit le thème.

620 de large au plus. Une icône de 18, coche ou alerte, puis le message. Il reste 4 s, 10 s
pour un échec, et se ferme d'un clic.

### Compteur
Un bouton « un de moins », le nombre dans un champ de 48 de large, à la hauteur des
boutons du système moins 6, et un bouton « un de plus ». Les deux boutons évitent de taper
des chiffres, qui demandent ⇧ sur la rangée du haut d'un clavier AZERTY.

### Pastille de couleur, touche dessinée
- **Pastille** : un disque de 15. Choisie, elle porte un anneau d'accent de 2. Elle est
  cernée si elle est trop proche du chrome.
- **Touche** : le raccourci, dans un creux `groupe`, au rayon de touche du système.

### Bibliothèque
La fenêtre des captures, 620 de large au moins. Sa barre se comporte comme celle de
l'éditeur : barre de titre fondue sous macOS, « Copier » en action principale, deux groupes
[Annoter, Glisser] et [Afficher dans le dossier, Supprimer], le champ de recherche.

Une case choisie se marque selon le système :
- **macOS** : comme dans le Finder, l'aperçu sur un voile, le nom sur une pastille
  `selection` ;
- **Windows et GNOME** : la case entière se teinte d'accent, bordée d'accent sous Windows.

### Vignette
La carte qui suit une capture (`app/src/carte.rs`, ADR 0030) : l'image seule, sans barre ni
légende permanente. Sa fenêtre a sa taille.
- **Ses coins et son ombre** sont ceux du système : DWM sous Windows 11 ; sous macOS, le
  calque de la vue, à 12 points, en courbe continue, avec un liseré gris d'un pixel ; angles
  droits sous Linux.
- **Sa taille** : l'image réduite dans 280 × 172 points, jamais agrandie ; la carte jamais
  plus petite que 208 × 132, une image plus petite centrée sur le fond de la fenêtre.
- **Au survol**, un voile noir à 45 % couvre l'image, en 0,12 s. Il porte deux pilules
  blanches à 20 %, *Copier* et *Annoter*, l'une sous l'autre au centre, 116 × 28, un rond
  sombre de 22 qui ferme, dans le coin haut gauche, et le même rond à la punaise qui épingle,
  dans le coin haut droit ; *Tout fermer* se pose à sa gauche. Les boutons prennent aussi les
  glissers : aucun ne part d'eux.
- **En bas**, une bande sombre arrondie porte le message — une confirmation, ou un échec avec
  l'icône d'alerte —, survolée ou non ; à défaut, au survol, les dimensions de l'image.
- **Pas d'infobulle** : dans une fenêtre de sa taille, elle couvrirait la carte. Le raccourci
  de *Copier* est dans l'étiquette d'accessibilité.
- **Elle entre** en glissant depuis le bord de son côté, 0,24 s, ralentie vers la fin ; pas
  si son chemin passe sur un autre écran, ni si le système réduit les animations.

### Image épinglée
Une fenêtre à la taille de l'image, au-dessus de tout (`app/src/epingle.rs`, ADR 0038).
- **Sa taille** : celle de la capture sur son écran, réduite à 80 % de la zone utile s'il le
  faut ; jamais un côté sous 24 points, ni au-delà de 4 096.
- **Ses coins, sa bordure, son ombre** sont ceux de la vignette, posés par le système : coins
  arrondis et ombre d'office, la bordure — un gris moyen d'un pixel — au choix. Sous Linux,
  angles droits, sans ombre, la bordure dessinée par egui.
- **Au survol**, seul le rond qui ferme, dans le coin haut gauche, si elle a 48 points de
  côté ; pas de voile : l'image est ce qu'on regarde.
- **Ce que la molette règle** — taille, opacité — et le message d'une copie se lisent sur la
  bande sombre du bas de la vignette.
- **Son menu** est celui du système sous macOS et Windows ; sous Linux, celui d'egui, où ce
  qui se coche est une case.

### Réglages
La fenêtre du filigrane (`app/src/reglages.rs`) : 1060 × 700, 820 × 560 au moins, sous la
barre de titre du système.
- **À gauche**, le formulaire, en sections titrées en gras. Le nom de chaque réglage tient
  dans une colonne de 72, et les contrôles s'alignent derrière.
- **Les choix exclusifs** — graisse, hauteur, disposition — sont un contrôle segmenté de
  texte : un creux `groupe`, le choix en vigueur sur `actif`, écrit en `sur_actif`, tenu à
  4,5:1 comme un texte.
- **Le texte du filigrane** est dans un champ à l'allure du système, comme le champ de
  recherche : bordé sous macOS, souligné sous Windows, gris sous GNOME.
- **Les couleurs** sont des pastilles ; « aucun liseré » est une pastille barrée.
- **Les mises à jour**, sous la langue : le mode en contrôle segmenté et ce qu'il fait, la
  version installée, où en est la recherche — un échec avec l'icône d'alerte —, et ses
  boutons secondaires : *Rechercher maintenant*, *Installer*, *Relancer*.
- **À droite**, l'aperçu, rendu par le cœur sur une capture inventée.
- **En bas**, une barre d'état dit où les réglages sont enregistrés. Un échec s'y écrit dans
  l'encre ordinaire, avec l'icône d'alerte.

### Barre des modes de la sélection
- **Windows** : en haut de l'écran, une carte Fluent qui suit le thème.
- **macOS** : en bas, un HUD sombre de rayon 14.
- **GNOME** : en bas, une gélule sombre.

Une seule barre, sur l'écran du pointeur : au raccourci, celui où il était ; ensuite, celui
où il passe.

La fenêtre visée s'éclaire d'accent, et le reste de l'écran est voilé.

### Icônes (signature)
Tracées par `icones::dessiner` sur une grille de 20 unités, au trait de 1,5, bouts et angles
ronds, d'une seule couleur : l'encre de leur contrôle. Elles sont mises à la taille d'icône
du système (18, 20 ou 16). `t`, de 0 à 1, est l'avancement du survol. Deux tests tiennent le
jeu :
- chaque icône reste dans son carré ;
- chaque icône animée change entre le repos et le survol.

### Icône de l'application
Elle est tracée dans le code (`app/src/icone_application.rs`) :
- un carreau au dégradé bleu ;
- le viseur blanc ;
- la flèche jaune de l'annotation.

Sous macOS, elle tient dans la grille d'Apple. L'alerte de macOS la montre à 56.

### Named Rules
**The Drawn Icon Rule.** Une icône nouvelle se dessine dans `app/src/icones.rs`, sur la
grille de 20, au trait de 1,5, avec son geste si elle désigne une action (ADR 0009). Elle
n'est jamais une icône du système.

**The Gesture Not Decoration Rule.** Au survol, une icône fait le geste de son outil ; elle
ne tourne pas, ne zoome pas, ne change pas de couleur pour elle-même.

## Do's and Don'ts

### Do:
- **Do** demander chaque couleur à `apparence::jetons`, et chaque mesure à
  `apparence::mesures`.
- **Do** donner à un jeton nouveau sa valeur dans les six jeux, et à une mesure nouvelle sa
  valeur pour les trois systèmes et pour macOS 14-15.
- **Do** ajouter toute paire texte/fond nouvelle au test de contraste.
- **Do** dessiner un contrôle nouveau dans la forme de chaque système, et le regarder dans
  les trois allures et les deux thèmes : `CAPTURE_CRAFT_SYSTEME` et `CAPTURE_CRAFT_THEME`.
- **Do** passer toute durée d'animation par `apparence::duree`.
- **Do** écrire un échec dans l'encre ordinaire, avec l'icône d'alerte.

### Don't:
- **Don't** nommer un bleu : l'accent est celui du système.
- **Don't** employer `erreur` pour du texte.
- **Don't** poser l'allure d'un système sur un autre : pas de capsules sous Windows, pas de
  soulignement Fluent sous macOS.
- **Don't** chercher la police d'un autre système.
- **Don't** remplacer une icône dessinée par une icône du système, une police d'icônes ou un
  glyphe Unicode — hors du chrome de macOS, qui prend les SF Symbols (ADR 0024).
- **Don't** arrondir la capture ni la recadrer pour l'interface.

## Écarts connus

Ce qui n'est pas encore à l'image du système, ou pas encore vu :

- **Jamais vu sur un vrai écran** :
  - le chrome d'AppKit sur le Mac : ses essais passent sur des fenêtres jamais montrées,
    l'allure reste à voir ;
  - la barre de titre teintée par DWM sous Windows 11.

  Les tests et les sondes passent ; l'essai revient à Yves.
- **macOS, encore dessiné** : la fenêtre des réglages, la barre des menus, le bandeau de la
  sélection, la vignette et le tiroir, avec son champ de recherche.
- **Matériaux** :
  - sous macOS, hors du chrome d'AppKit, pas de verre réel ;
  - ni Mica ni Acrylic sous Windows : le chrome en prend la couleur unie
    ([ADR 0021](../docs/adr/0021-l-application-prend-l-allure-de-chaque-systeme-egui-garde.md)).
- **GNOME** :
  - pas de lecture de la police de l'interface : Inter, pas Adwaita Sans ;
  - la barre de titre reste celle du gestionnaire de fenêtres, pas une barre d'en-tête
    fondue.
- **Bibliothèque** : une capture à la fois ; ni sélection multiple, ni anneau de focus pour
  le clavier sur la case choisie.
- **Réglages** : une seule page, sans la barre d'onglets d'une fenêtre de réglages de macOS
  ni la navigation des Paramètres de Windows.
- **Icônes à l'échelle 1** : seul le coin de leur carré est calé sur les pixels.
