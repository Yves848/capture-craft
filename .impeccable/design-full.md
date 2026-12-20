---
name: Capture-Craft
description: L'application de bureau Capture-Craft — toute de nuit, la même sous macOS, Windows et Linux quel que soit leur thème, avec des icônes au trait d'un seul gris, la couleur gardée pour ce qui est choisi et pour les badges des listes, une seule action pleine par fenêtre, et l'accent du système pour ce qu'on capture.
colors:
  nuit-chrome: "#161a2a"
  nuit-toile: "#0b0e17"
  nuit-bloc: "#141826"
  nuit-fenetre: "#1e2438"
  nuit-champ: "#212536"
  nuit-groupe: "#272c3e"
  nuit-filet: "#282c3c"
  nuit-bord_champ: "#343a4e"
  nuit-bord: "#505466"
  nuit-texte: "#ffffff"
  nuit-texte_second: "#98a2bd"
  nuit-texte_eteint: "#59617a"
  nuit-icone: "#c3cbdf"
  nuit-accent: "#1679f6"
  nuit-accent_survol: "#2b86f8"
  nuit-accent_presse: "#0866ed"
  nuit-sur_accent: "#ffffff"
  nuit-principal-haut: "#3b93ff"
  nuit-principal-bas: "#1468ee"
  nuit-choisi: "#2d74dc"
  nuit-bord_du_choisi: "#3b93ff"
  nuit-lien: "#63bdff"
  nuit-reussite: "#61e8b5"
  nuit-erreur: "#ff8a8a"
  fond-haut: "#1d2338"
  fond-milieu: "#131726"
  fond-bas: "#10131f"
  panneau-haut: "#262d45"
  panneau-bas: "#1e2438"
  panneau-bord: "#646a84"
  badge-bleu: "#7cc4ff"
  badge-violet: "#c7a8ff"
  badge-sarcelle: "#6fe0d6"
  badge-menthe: "#7be3b4"
  badge-gris: "#b4bdd3"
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
  touche: "5px"
  controle: "8px"
  bouton: "9px"
  rangee: "9px"
  image: "9px"
  pastille: "10px"
  menu: "10px"
  bloc: "12px"
  panneau: "13px"
  fenetre: "14px"
spacing:
  ecart-boutons: "2px"
  air-panneau: "5px"
  entre-panneaux: "8px"
  entre-actions: "10px"
  marge-flottante: "12px"
  entre-groupes: "15px"
  marge-page: "22px"
  marge-grille: "24px"
  rangee: "38px"
  pied: "40px"
  etat: "44px"
  tete: "52px"
components:
  bouton-d-outil:
    backgroundColor: "transparent"
    textColor: "{colors.nuit-icone}"
    rounded: "{rounded.bouton}"
    width: "34px"
    height: "34px"
  bouton-d-outil-choisi:
    backgroundColor: "{colors.nuit-choisi}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.bouton}"
    width: "34px"
    height: "34px"
  bouton-d-outil-principal:
    backgroundColor: "{colors.nuit-principal-bas}"
    textColor: "{colors.nuit-sur_accent}"
    rounded: "{rounded.bouton}"
    height: "34px"
  panneau-flottant:
    backgroundColor: "{colors.panneau-bas}"
    textColor: "{colors.nuit-icone}"
    rounded: "{rounded.panneau}"
    height: "44px"
    padding: "5px"
  pastille-sur-l-ecran:
    backgroundColor: "{colors.nuit-chrome}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.pastille}"
    height: "28px"
  bouton-principal:
    backgroundColor: "{colors.nuit-principal-bas}"
    textColor: "{colors.nuit-sur_accent}"
    rounded: "{rounded.controle}"
    height: "30px"
  bouton-secondaire:
    backgroundColor: "{colors.nuit-groupe}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.controle}"
    height: "30px"
  badge:
    textColor: "{colors.badge-bleu}"
    rounded: "7px"
    size: "26px"
  rangee:
    backgroundColor: "transparent"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.rangee}"
    height: "38px"
  rangee-choisie:
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.rangee}"
    height: "38px"
  champ:
    backgroundColor: "{colors.nuit-champ}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.controle}"
    height: "30px"
  bloc:
    backgroundColor: "{colors.nuit-bloc}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.bloc}"
    padding: "9px 12px"
---

# Design System: Capture-Craft

Ce document décrit l'interface telle qu'elle est construite depuis l'issue #89 :
- `app/src/apparence.rs` porte la palette, les mesures et les polices ;
- `app/src/natif.rs` porte ce que le système dit au lancement ;
- `app/src/flottant.rs` porte les fonds, les panneaux, les boutons et les badges,
  `app/src/composants.rs` les contrôles ordinaires, `app/src/formulaire.rs` ceux des réglages ;
- `app/src/icones.rs` porte les échantillons de style, `app/src/icones/masques.rs` les icônes ;
- `app/src/chrome.rs` porte la barre de l'éditeur, les réglages de l'outil, la tête de la
  bibliothèque, l'accueil et les menus ;
- `app/src/plateforme.rs` porte la barre de titre, `app/src/appkit.rs` ce qui reste à AppKit ;
- `app/src/appli.rs`, `gestionnaire.rs`, `reglages.rs`, `carte.rs`, `chaine.rs` et `selection.rs`
  portent les fenêtres.

L'interface est dessinée par egui : il n'y a ni CSS ni page web. Les valeurs en `px` sont des
points d'egui.

Il y a **une seule allure**, de nuit, sous les trois systèmes et quel que soit leur thème
([ADR 0066](../docs/adr/0066-toute-l-application-est-de-nuit-et-egui-dessine-ses-fenetres.md)).
Seuls le texte, les dialogues et la barre de titre changent d'un système à l'autre (voir *Ce qui
reste au système*). Sa forme est celle de l'[ADR
0067](../docs/adr/0067-l-application-suit-relyohub-a-la-lettre-icones-au-trait.md).

## Overview

**Creative North Star: « De nuit, partout »**

Toutes les fenêtres sont de nuit : la bibliothèque, les réglages, l'accueil, l'éditeur avec sa toile
et ses tiroirs, la vignette, les dialogues. Elles n'imitent aucun système. Le fond est un bleu nuit en
dégradé, un peu plus clair en haut à gauche ; la toile et les grilles s'y creusent, plus sombres, un
coin arrondi là où la tête rencontre la colonne.

Un outil n'est qu'une icône au trait, d'un seul gris clair, sans fond ni bord
([ADR 0067](../docs/adr/0067-l-application-suit-relyohub-a-la-lettre-icones-au-trait.md)). La couleur
est rare, et dit deux choses : un bleu plein dans les barres, « ceci est choisi » ; une teinte claire
sur un **badge**, dans une liste, qui aide à retrouver une rubrique, un projet, une action. Le reste de
la couleur est à l'image de l'utilisateur.

Les icônes sont celles de Fluent, plus un tampon de Phosphor. Fluent les dessine une à une pour chaque
taille : leur trait tombe sur un pixel entier, et reste net sur un écran ordinaire. Au survol, l'icône
s'éclaircit, et ne bouge pas. Un seul geste de plaisir : Copier répond lui-même, son icône devient une
coche.

On ouvre l'outil plusieurs fois par semaine, pour quelques secondes : le chrome reste sombre et
calme, et l'image de l'utilisateur est ce qu'il y a de plus grand et de plus clair à l'écran.

**Key Characteristics:**
- Une seule palette, `Jetons::NUIT`, sous macOS, Windows et Linux, en thème clair comme en sombre.
- Des icônes au trait, d'un seul gris, nues au repos.
- Un bleu plein sous l'outil en main et le style en vigueur, et nulle part ailleurs dans une barre que
  sous l'action principale.
- Un badge teinté devant chaque rubrique, chaque projet, chaque action de l'accueil.
- Les réglages de l'outil en main à découvert, sur la toile : une couleur se prend d'un clic.
- L'accent du système cerne ce qu'on capture ou annote, et rien d'autre.
- La police du système, ses tailles de texte et la forme de ses dialogues.
- La réduction des animations des trois systèmes, suivie.
- `CAPTURE_CRAFT_SYSTEME=macos|windows|linux` impose l'allure d'un autre système, pour la voir sans
  lui : ses tailles de texte, ses dialogues, la place de sa barre de titre. Sa police, elle, n'est
  pas là : le texte est en Inter.

## Ce qui reste au système

- **Sa police et ses tailles de texte** (voir *Typography*).
- **La forme de ses dialogues** et l'ordre de leurs boutons (voir *Dialogue à trois issues*).
- **Le choix d'un fichier**, et les menus de l'icône, d'une épingle et d'une vignette. Sous Linux,
  les menus d'une épingle et d'une vignette sont dessinés par egui.
- **La réduction des animations.**
- **Son accent**, pour ce qu'on capture ou annote.
- **Sa barre de titre**, demandée sombre :
  - sous Windows 11, elle prend la couleur du chrome (`#161a2a`) et son titre celle du texte ;
  - sous macOS, les quatre fenêtres passent dessous, éditeur compris : il n'en reste que les boutons
    de la fenêtre, posés dans la tête de nuit ;
  - ailleurs, elle reste entière.

`natif::lire()` interroge le système une fois, au lancement :

| | Accent | Réduire les animations |
|---|---|---|
| macOS | `controlAccentColor`, tel qu'il vaut en sombre | `accessibilityDisplayShouldReduceMotion` |
| Windows | la couleur même de `AccentPalette`, au registre | `SPI_GETCLIENTAREAANIMATION` |
| GNOME | `accent-color`, par `gsettings` | `enable-animations`, par `gsettings` |

Un accent qui ne se lit pas est celui d'origine du système : `#007aff` sous macOS, `#0078d4` sous
Windows, `#3584e4` sous Linux. Le thème du système et « Augmenter le contraste » ne sont pas lus.

### Ce que garde AppKit
Sous macOS, `appkit.rs` ne pose plus que deux choses
([ADR 0024](../docs/adr/0024-sous-macos-le-chrome-est-fait-de-controles-appkit-egui-garde.md),
amendé par l'ADR 0066) :

- **l'alerte** : `NSAlert`, en feuille sur la fenêtre. *Enregistrer* par défaut, *Annuler* à Échap,
  *Ne pas enregistrer* à ⌘D. Si la fenêtre de macOS reste introuvable, egui dessine l'alerte ;
- **le document** de l'éditeur : le point du bouton de fermeture quand des annotations ne sont pas
  enregistrées, et le fichier que la fenêtre représente. Le titre ne se voit plus : l'état, au bas de
  la toile, dit ce qu'on regarde.

`plateforme.rs` pose aussi une `NSToolbar` vide, au style unifié, sur les fenêtres qui passent sous
leur barre de titre. On ne la voit pas : elle donne 52 points à la barre de titre, la hauteur d'une
tête, et y centre les boutons de la fenêtre.

## Colors

Des bleus nuit pour les fonds, un gris clair pour les icônes, un bleu vif pour ce qui agit et ce qui
est choisi. Les rôles sont dans `Jetons::NUIT` (`apparence.rs`) ; les dégradés des fonds, des panneaux
et de l'action principale, et les teintes des badges, en tête de `flottant.rs`.

### Primary
- **Choisi** (`choisi`, `#2d74dc`) : plein, sans bord, sous l'outil en main, le mode de capture en
  cours, le style ou la taille en vigueur. Un filet de lumière en borde le haut.
- **Bord du choisi** (`bord_du_choisi`, `#3b93ff`) : l'anneau de la capture choisie, le contour du
  contrôle qui a le clavier, le point « non enregistré ».
- **Principal** : l'action principale, en dégradé de `#3b93ff` en haut à `#1468ee` en bas, encre
  blanche, un filet de lumière en haut. Un voile blanc l'éclaire au survol, un voile noir l'assombrit
  à l'appui.
- **Bleu des contrôles** (`accent`, `#1679f6`) : l'interrupteur, la glissière, le bord du champ qui a
  le clavier, le bord du bandeau, la zone de dépôt, le fil de la vignette.
- **Lien** (`lien`, `#63bdff`) : le point du projet où vont les nouvelles captures.

### L'accent du système
`apparence::accent()`, à ne pas confondre avec le jeton `accent` : c'est la couleur choisie dans le
système. Elle ne sert qu'à ce qu'on capture ou annote :
- le pointillé qui cerne la zone et l'image qui sera copiée, et leurs poignées ;
- la fenêtre ou l'écran visés pendant la sélection ;
- l'annotation choisie et ses poignées, et les zones que propose le masquage assisté.

### Neutral
- **Fond d'une fenêtre** : un dégradé du haut gauche au bas droit, `#1d2338`, `#131726`, `#10131f`
  (`flottant::poser_la_fenetre`). La tête, la colonne et le tiroir de la bibliothèque se posent dessus
  sans fond à eux.
- **Toile** (`toile`, `#0b0e17`) : sous la capture, sous la grille de la bibliothèque, sous une page de
  réglages (`flottant::poser_la_toile`). La teinte la plus sombre.
- **Panneau** : ce qui flotte, en dégradé de `#262d45` à `#1e2438`. Son bord, sur l'écran figé, est
  `#646a84`, assez clair pour se voir sur un écran noir.
- **Chrome** (`chrome`, `#161a2a`) : le bandeau, les tiroirs de droite, la barre de titre de Windows,
  une vignette plus grande que son image.
- **Fenêtre** (`fenetre`, `#1e2438`) : les dialogues, les menus, les infobulles.
- **Bloc** (`bloc`, `#141826`) : un bloc de réglages, un avis, une petite image dans sa case.
- **Champ** (`champ`, `#212536`) : un champ, le creux des segments. **Groupe** (`groupe`, `#272c3e`) :
  un bouton ordinaire.
- **Traits** : le filet qui sépare (`filet`, `#282c3c`), le bord d'un champ (`bord_champ`,
  `#343a4e`), celui d'un interrupteur (`bord`, `#505466`).
- **Icône** (`icone`, `#c3cbdf`) : toutes celles des boutons, au repos. Elles blanchissent au survol.
- **Encres** : `texte` blanc, `texte_second` (`#98a2bd`), `texte_eteint` (`#59617a`).
- **Voiles** : `survol`, blanc à 7 % ; `presse`, blanc à 14 %.
- **Ombre de la capture** (`ombre_capture`) : noir à 51 %.

### Signal
- **Réussite** (`reussite`, `#61e8b5`) : la coche du bandeau.
- **Échec** (`erreur`, `#ff8a8a`) : une couleur de **graphisme**, pas de texte. L'icône d'alerte la
  porte, et le message s'écrit dans l'encre ordinaire. Elle borde aussi le bandeau d'un échec.

### Couleurs des badges
Cinq teintes, pour les listes seulement (`flottant::badge`) : bleu, violet, sarcelle, menthe, gris
(`badge-*`). L'icône prend la teinte, son carré n'en prend que 17 %.
- **Une rubrique des réglages** a la sienne, donnée dans `reglages.rs`.
- **Un projet** tire la sienne de son nom, entre violet, sarcelle et menthe : elle ne change pas d'un
  jour à l'autre. « Toutes les captures » est bleu, « Sans projet » gris.
- **Une action de l'accueil** : la bibliothèque en bleu, l'éditeur en violet.

### Couleurs d'annotation
Les sept pastilles du menu Couleur (`annotation-*`) sont la matière de l'image, pas celle de
l'interface. Elles ne servent jamais au chrome.

### Named Rules
**The One Night Rule.** L'application n'a qu'une palette, `Jetons::NUIT`. Elle ne suit pas le thème
du système, et aucune fenêtre n'a de version claire.

**The Accent Marks The Capture Rule.** L'accent du système cerne ce qu'on capture ou annote, rien
d'autre. Les contrôles ont le bleu de la nuit, qui dit « principal, choisi, en marche ».

**The Colour Helps Rule.** Dans une barre, la couleur dit une chose, « ceci est choisi » ; ailleurs,
un badge teinté aide à viser dans une liste. Elle ne dit rien à elle seule : le bleu du choisi s'écarte
du fond à 3:1, une rangée choisie est en gras, un badge a son nom à côté.

**The Contrast Floor Rule.** Tout texte vaut au moins 4,5:1 sur son fond.
`chaque_texte_se_lit_sur_son_fond` le vérifie, dans `apparence.rs`, et les tests de `flottant.rs` le
font pour les boutons et les badges, icônes comprises. Une exception à 3:1 : le blanc sur le bleu
plein. Les bords et les icônes d'alerte tiennent 3:1. Le texte des contrôles désactivés est dispensé de contraste. Une couleur nouvelle entre
dans ce test, ou n'entre pas.

**The Named Role Rule.** Le code des fenêtres ne nomme aucune couleur : il les demande à
`apparence::jetons`, et les mesures du système à `apparence::mesures`. Un jeton dit un rôle, pas une
teinte.

## Typography

| Système | Police | Texte | Petit, état | Titre de dialogue | Grand titre |
|---|---|---|---|---|---|
| macOS | SF Pro, dessin « Text » (taille optique 17), 400 et 590 | 13 | 11 | 13 semi-gras | 17 semi-gras |
| Windows | Segoe UI Variable (taille optique 10,5), 400 et 600 ; Segoe UI à défaut | 14 | 12 | 20 semi-gras | 20 semi-gras |
| GNOME | Inter, Inter Bold | 14,67 (11 pt) | 12 | 20 gras | 20 gras |

Le grand titre est celui d'un écran vide : l'éditeur sans capture, une bibliothèque sans image. Deux
titres ont la même taille partout : 19 pour le nom de l'application sur l'accueil et celui de la
fenêtre des réglages, 18 pour celui d'une page de réglages. Deux suivent le texte : un mois de la
bibliothèque, en gras, 2 de plus ; l'action principale de l'accueil, en gras, 3 de plus.

Les lettres gardent leur dessin : leur calage sur les pixels (*hinting*) est coupé dans
`apparence.rs`. À un pixel par point, il étirait un corps de 14 d'un pixel en hauteur, et le serrait.

Inter vient en dernier recours partout. C'est aussi la police du texte des annotations, qui
doit être la même sur toutes les machines (ADR 0006). La police d'un autre système n'est
jamais cherchée : sous `CAPTURE_CRAFT_SYSTEME=windows` sur un Mac, le texte est en Inter.

### Named Rules
**The One Family Rule.** La police du système, deux graisses, ses tailles. Inter seulement à
sa place.

## Layout

### Les fenêtres

| Fenêtre | À l'ouverture | Au moins |
|---|---|---|
| Éditeur | 1280 × 820 | 1050 × 420 sous macOS, 970 × 420 ailleurs |
| Bibliothèque | 1000 × 700 sous macOS, 1080 × 720 ailleurs | 620 × 400 |
| Réglages | 1060 × 700 | 940 × 580 |
| Accueil | 520 × 420 sous macOS, 520 × 388 ailleurs | sa taille |

### Tête, colonne et pied
- **Tête** de l'éditeur et de la bibliothèque : 52 de haut. Sous macOS, elle est aussi la barre de
  titre : on y déplace la fenêtre, un double-clic fait ce que le système demande, et ce qu'elle porte
  commence après les boutons de la fenêtre. Ailleurs, elle est sous la barre de titre du système. 10 à
  droite ; à gauche, 10 dans l'éditeur, et le bord de la grille pour la recherche de la bibliothèque.
- **Colonne de navigation**, à gauche, sur le fond de la fenêtre : 236 sous macOS et 254 ailleurs pour
  les projets ; 240 et 264 pour les rubriques des réglages. Air de 10 de part et d'autre, rangées de
  38, à 2 l'une de l'autre.
- **Toile** : ce qui reste, plus sombre, cerné d'un filet blanc à 7 %. Son coin haut gauche est arrondi
  de 12 quand une tête et une colonne s'y rencontrent.
- **Clavier** : avec Tab, le contrôle atteint est cerné de `bord_du_choisi`, 2 px, coins de 8, dans
  toutes les fenêtres ; un clic efface ce contour. `apparence.rs` le pose, un contrôle nouveau n'a
  rien à faire pour l'avoir.
- **Pied** de la bibliothèque, sous la grille seule, et de l'accueil : 40.

### Éditeur
Une barre dans la tête de la fenêtre, les réglages de l'outil qui flottent en haut de la toile, l'état
au bas (`chrome.rs`, `flottant.rs`). Les mesures sont les mêmes sous les trois systèmes.

| | |
|---|---|
| Barre | 52, sur le fond de la fenêtre, sans panneau |
| Bouton | 34 × 34, icône 24, coins de 9, 2 d'écart ; 10 de plus pour le chevron d'un menu |
| Entre deux groupes | 15, un filet au milieu |
| Panneau des réglages | 44 de haut, coins de 13, 5 d'air, à 14 du haut de la toile |
| Rangée de l'état | 44, ses boutons 28 |
| Marge de ce qui flotte | 12 |

- **Barre**, toutes les largeurs connues d'avance :
  - **à gauche** : le tiroir de la bibliothèque, Ouvrir ;
  - **au milieu de la fenêtre** : les seize outils, par familles — choisir ; tracer ; écrire ; cacher et
    montrer ; habiller l'image —, un filet entre elles ;
  - **à droite** : Annuler et Rétablir ; Exporter ; puis « Copier », seul plein, écrit en toutes lettres
    avec sa touche, et accolé à lui un chevron : Enregistrer, Copier et fermer.

  Elle ne change pas d'un outil à l'autre. Faute de place (`chrome::Forme`), « Copier » perd son nom,
  puis les outils se replient en un menu. La largeur minimale de la fenêtre évite ce repli.
- **Réglages de l'outil en main** : un panneau au milieu du haut de la toile. Les choix y sont **à
  découvert**, sans menu : le style, les bascules, les couleurs, la taille, puis le thème. Faute de
  place, chaque réglage montre d'abord sa première section, puis la suivante, tant qu'elles tiennent ;
  le reste va dans un menu (`chrome::place_des_reglages`, `sections_montrees`). Ajustée, l'image
  commence sous ce panneau.
  - Pour le masque et la sélection, la forme de la zone : rectangle, ellipse, lasso, main levée, en
    pointillé (issue #20).
  - Les pastilles ; pour le fond du cadre, des pastilles dégradées, au bord adouci comme les autres.
  - Le motif, la forme ou les tailles ; pour le projecteur et la loupe, rectangle ou ellipse, puis la
    densité du voile ou le grossissement.
  - Pour l'étape, son numéro dans un compteur.
  - Une liste de noms — les thèmes — est toujours dans un menu, dont le bouton écrit le nom en vigueur.
  - Quand une annotation est choisie, la Disposition et Supprimer, après le thème.

  La sélection sans rien de choisi ne montre que la forme de sa zone, et le thème : une couleur ou une
  taille n'y agiraient sur rien.
- **État**, au bas de la toile, sans pastille : à gauche, l'application capturée en gras, ou le nom du
  fichier, puis ses dimensions, ses annotations, et un point bleu devant « Non enregistré ». À droite,
  les règles, la grille, l'aimant et l'échelle.
- **Image** : cernée d'un filet blanc à 8 %, au-dehors : sombre, elle se perdrait dans la toile. Ses
  poignées ne viennent qu'avec l'outil « Recadrer » : tirées, elles ôtent.
- **Recadrer** (`X`, ADR 0059) : l'outil montre l'image d'origine entière, sans son cadre. Ce
  qu'on ôte est sous le voile de la sélection, ce qu'on garde est cerné d'un pointillé de l'accent du
  système, huit poignées de 12 en dehors. L'état dit la taille gardée, et suit la poignée. Deux boutons
  dans les réglages : « Garder toute l'image » et la coche, qui rend la capture recadrée.
- **Loupe choisie** : sur la toile, le détail qu'elle agrandit, cerné d'un pointillé blanc
  sur un trait d'accent — sa lentille peut être loin de lui (issue #44).
- **Zone en cours** : sur la toile, le bord de la zone qu'on trace, blanc cerné de sombre
  pour se voir sur toute image ; les sommets du lasso en pastilles, le premier plus gros —
  un clic dessus le referme.
- **Tiroirs**, sous la barre : à gauche, la bibliothèque, sur le fond de la fenêtre, 220 de large, une
  à trois captures de front (issue #15) ; à droite, sur le même fond, les tampons, 248, et le masquage
  assisté, 300.
- **Toile** : la capture, centrée, jamais agrandie au-delà d'un pixel d'image par pixel
  d'écran, son coin calé sur la grille des pixels.

### Grille de la bibliothèque
Les captures par mois, la plus récente en tête, sur la toile.

| | Fenêtre | Tiroir |
|---|---|---|
| Marge | 24 | 12 |
| Entre deux colonnes, deux rangées | 26, 20 | 14, 12 |
| En-tête d'un mois | 40, en gras, 2 de plus que le texte | 28, petit, en encre seconde |
| Légende | deux lignes | une ligne, la date au bout |

- **Colonnes** : autant qu'il en tient de 196 de large ; une image ne dépasse pas 240.
- **Case** : l'image, toujours de forme 16:10, puis sa légende, à 8. Aucun cadre autour des deux.

### Accueil
Une tête, l'action principale, deux autres côte à côte, les quatre dernières captures, ce qui a à se
dire, une note. Marge de 20, 10 entre les actions. Il grandit quand ses lignes — une mise à jour, un
échec — ne laissent plus 12 points au-dessus de la note, et revient à sa taille quand elles partent.

### Réglages
Dix rubriques à gauche, une page à la fois à droite. Une page a 560 de large au plus et 22 de marge ;
celle du filigrane a 374, et laisse la place de son aperçu.

### Named Rules
**The Canvas Owns The Window Rule.** Le chrome a une hauteur fixe ; tout le reste revient à
la toile.

**The Floating Controls Rule.** Une barre qui a une tête de fenêtre y vit, sans panneau. Ce qui se pose
sur l'image — les réglages de l'éditeur, tout sur l'écran figé — flotte sur un panneau opaque, large de
ce qu'il porte, jamais d'un bord à l'autre.

**The Open Settings Rule.** Ce que règle l'outil en main se voit et se prend d'un clic, à découvert. Un
menu ne garde que ce qui ne tient pas, et les listes de noms.

**The One Filled Button Rule.** Une seule action est pleine par fenêtre : Copier, dans l'éditeur et la
bibliothèque ; Capturer une zone, sur l'accueil. Un dialogue, et un tiroir qui mène une tâche à son terme
— le masquage assisté —, ont la leur. C'est aussi la seule écrite en toutes lettres dans une
barre. L'outil en main est plein lui aussi, mais d'un bleu uni et sans nom : il dit un état, pas une
action.

## Elevation & Depth

La profondeur vient des tons : la toile creusée dans le fond de la fenêtre, les panneaux et les
dialogues plus clairs au-dessus. Un filet de lumière en haut de ce qui est en relief — un panneau,
l'outil en main, l'action principale — dit d'où vient le jour. Les ombres sont réservées à ce qui se
détache : les panneaux, les images, les dialogues, les menus, le bandeau.

- **Panneau sur la toile** : `0 8px 24px`, noir à 51 %, et un bord noir à 59 % au-dehors, qui le découpe
  d'une capture claire.
- **Panneau sur l'écran figé** : `0 14px 44px`, noir à 59 %, et `0 2px 12px`, noir à 35 % ; un bord
  clair (`#646a84`), sans filet de lumière.
- **Capture dans l'éditeur** : `0 18px 48px`, `ombre_capture`.
- **Capture dans une grille** : `0 2px 8px`, noir à 47 % ; à 43 % sur l'accueil.
- **Action principale de l'accueil** : un halo bleu, `0 8px 24px`, `#0b4bbd` à 40 %.
- **Dialogue** :
  - macOS : `0 12px 40px`, noir à 55 % ;
  - Windows, élévation 128 de Fluent : `0 32px 64px`, noir à 37 % ;
  - GNOME : `0 4px 24px`, noir à 43 %.
- **Menu, infobulle** : `0 4px 16px`, noir à 43 % ; sous Windows, `0 8px 16px`, noir à 26 %.
- **Bandeau** : `0 4px 16px`, noir à 43 %.

## Shapes

Les mêmes coins sous les trois systèmes :

| | Rayon |
|---|---|
| Touche dessinée | 5 |
| Dernière capture de l'accueil, bascule de l'état | 7 |
| Bouton de texte, petit bouton d'icône, champ, segments | 8 |
| Bouton d'une barre, rangée d'une colonne, capture d'une grille | 9 |
| Pastille de texte, bandeau, menu | 10 |
| Bloc, action de l'accueil, coin de la toile | 12 |
| Panneau flottant | 13 |
| Dialogue, action principale de l'accueil | 14 |

Un badge garde la même proportion à toute taille : 27 % de son côté. Les boutons des dialogues de
macOS et de GNOME sont des capsules, bornées à la demi-hauteur de ce qu'elles arrondissent
(`arrondi_de`). Dans l'éditeur, la capture garde ses angles droits : c'est l'image de l'utilisateur.

## Components

### Boutons et panneau flottant
La barre de l'éditeur, ses réglages, la sélection, l'annotation sur l'écran et la tête de la
bibliothèque (`flottant.rs`) ont le même bouton (`flottant::teinte`). Aucun état n'a de contour :

| | Fond | Icône |
|---|---|---|
| Au repos | aucun | `icone`, gris clair |
| Survolé | un voile blanc à 8 % | blanche |
| Pressé | 6 points de plus | blanche |
| Choisi | `choisi`, plein ; plus sombre de 8 % au survol, de 14 % à l'appui | blanche |
| Éteint | aucun | `texte_eteint` |
| Principal | un dégradé de `#3b93ff` à `#1468ee` ; éteint, un voile blanc à 5 % | blanche, de 20 |

- **Panneau** (`poser_le_panneau`) : opaque, en dégradé. Voir *Elevation & Depth* pour son bord et son
  ombre, qui changent entre la toile et l'écran figé.
- **Touche** : le raccourci d'un mode ou de « Copier », dans un petit cadre blanc à 13 %, de 18.
- **Menu** : ce qui est en vigueur — une icône, une pastille, un nom —, puis un chevron. Ouvert, il
  reste comme survolé. Quand une part de ses sections est à découvert, son bouton montre l'icône des
  réglages : il dit qu'il y en a plus.
- **Bascule de l'état** (`bascule`) : 28 × 28, icône de 20 en encre seconde. Enclenchée, un fond blanc à
  11 %, pas le bleu : ce n'est pas elle qu'on cherche des yeux.
- **Pointillé** (`cerner`) : 1 px de l'accent du système au-dehors de ce qu'il cerne, sur un filet
  sombre. Il cerne la zone de la sélection, celle de l'annotation sur l'écran et celle qu'on recadre.
- **Poignée** : un carré blanc de 12 aux coins doux, bordé de l'accent du système, à 7 du bord.

Des tests tiennent ces teintes dans chaque état : l'encre à 4,5:1 sur tous les fonds qui la portent, le
bleu du choix à 3:1 de ces fonds, le panneau ou son bord à 1,5:1 de tout gris de l'écran figé, aucun
contour, aucun fond au repos.

Survol en 180 ms (cubic-out), retour en 140 ms ; appui en 70 ms. `apparence::duree` rend 0 quand le
système demande moins d'animations.

### Badge
`flottant::badge` : l'icône de ce que nomme une rangée, sur un carré à peine teinté de sa couleur. Ce
n'est pas un bouton ; la rangée qui le porte l'est. 26 de côté devant une rubrique, un projet ou une
action de l'accueil, icône de 20 ; 44 en tête d'une page de réglages, icône de 24.

### Rangée
`composants::rangee` : une rubrique, un projet. Toute la largeur se clique.
- **Au repos** : sans fond. **Survolée** : un voile. **Choisie** : un fond plus clair de 10 %, sans
  couleur ni bord, et son nom en gras. Le bleu plein reste aux outils.
- **Dans une colonne** : 38 de haut, coins de 9, un badge de 26, le nom. Un projet ajoute son nombre de
  captures, et un point bleu si les nouvelles captures y vont.

### Boutons ordinaires
- **Bouton de texte** (`bouton_principal`, `bouton_secondaire`) : 30 de haut, coins de 8, sans bord.
  Le principal est en dégradé bleu, l'ordinaire sur `groupe`.
- **Case** (`formulaire::case`) : ce qu'on retient dans une liste ; un réglage est un interrupteur. Un
  carré de 18, coins de 5, bordé de `texte_second` ; cochée, pleine d'`accent`, coche blanche. Toute sa
  ligne se clique.
- **Petit bouton d'icône** (`bouton_icone`) : 30 × 30, icône de 20, sans fond au repos.

### Copier répond
La copie réussie, qu'elle vienne du bouton ou du clavier, change l'icône de Copier en
coche :
- elle paraît en 0,22 s, en fondu, à sa taille ;
- elle reste 1,4 s en tout ;
- elle repart en 0,2 s.

Il en va de même dans l'éditeur et la bibliothèque. `composants::cle(nom)`
désigne le bouton, et `composants::confirmer(ctx, cle)` le fait répondre. Avec moins
d'animations, la coche paraît et disparaît sans mouvement.

### Formulaire
Les contrôles des réglages (`formulaire.rs`), les mêmes sous les trois systèmes :
- **Tête de page** : un badge de 44, le nom de la page en gras, une phrase dessous.
- **Titre de bloc** : en gras, petit, en encre seconde, au-dessus du bloc.
- **Bloc** : fond `bloc`, filet, coins de 12. Un filet sépare deux lignes.
- **Ligne** : 30 de haut, le nom du réglage dans une colonne de 78, puis ses contrôles.
- **Interrupteur** : une piste de 36 × 21 au bout de la ligne, bleue en marche, son bouton blanc.
  Toute la ligne se clique, avec la phrase qui l'explique. Un oui qu'on ne change pas reste bleu, en
  retrait.
- **Segments** : des choix exclusifs côte à côte dans un creux `champ` ; celui en vigueur est plus
  clair, et en gras, comme une rangée choisie. La place est comptée pour le gras : choisir n'élargit
  rien.
- **Glissière** : une piste de 5, remplie de bleu jusqu'à un bouton blanc de 16. Sa valeur est au
  bout, et peut se taper.
- **Champ** : fond `champ`, coins de 8, bord bleu quand il a le clavier.
- **Liste** : un champ qui se déroule.
- **Note** : une phrase en petit, en encre seconde. **Avertissement** : l'icône d'alerte, et le texte
  dans l'encre ordinaire.

### Dialogue à trois issues
`composants::dialogue` garde la forme du système, aux couleurs de la nuit. Sous macOS, c'est
`NSAlert` ; l'alerte dessinée la remplace quand elle ne peut pas se poser.

| | macOS (dessinée) | Windows | GNOME |
|---|---|---|---|
| Forme | alerte de 260 de large, icône de l'application de 56, titre puis texte, boutons empilés de 28, en capsule | 520 de large, titre de 20, boutons de 30 côte à côte dans une bande `chrome` de 80 | 440 de large, titre et texte centrés, boutons de 40 en capsule, côte à côte, ou empilés à l'envers s'ils ne tiennent pas |
| Ordre | principale, Annuler, autre | principale, autre, Annuler | Annuler, autre, principale |

Dans les trois formes :
- ↩ choisit la principale ;
- Échap, ou un clic hors du dialogue, annule ;
- la fenêtre derrière est sous un voile noir à 47 %.

### Recherche
`composants::saisie_de_recherche` : une loupe de 20, la saisie, et une croix quand il y a du texte.
Échap l'efface aussi.
- **Dans la tête de la bibliothèque** : sans cadre, au-dessus de la grille, un texte plus grand de 2.
- **Dans le tiroir** : dans un champ de 32, dont le bord ne paraît qu'avec le clavier.

### Bandeau des messages
Une pastille, la même partout : fond `chrome`, coins de 10, à 8 du bas de la toile. Elle est bordée de
bleu, ou de `erreur` pour un échec. 620 de large au plus. Une icône de 18, coche ou alerte, puis le
message. Il reste 4 s, 10 s pour un échec, et se ferme d'un clic.

### Compteur
Un bouton « un de moins », le nombre dans un champ de 48 × 24, et un bouton « un de plus ». Les deux
boutons évitent de taper des chiffres, qui demandent ⇧ sur la rangée du haut d'un clavier AZERTY.

### Pastille de couleur, touche dessinée
- **Pastille** : un disque de 18, cerné d'un filet blanc à 22 % : sans lui, le noir se perdrait sur la
  nuit. Choisie, un anneau blanc de 2 l'entoure, séparé d'elle par le fond : il se voit autour de toute
  couleur, le bleu compris. Dans les menus comme à découvert.
- **Touche** : le raccourci, sur un fond blanc à 10 %, sans bord, coins de 5.

### Barre de la sélection
Une seule barre, sous les trois systèmes, sur l'écran du pointeur : au raccourci, celui où il était ;
ensuite, celui où il passe.
- **En haut de l'écran**, à 48 du bord — sous l'encoche d'un MacBook — : les quatre modes, leur
  nom et leur touche, celui en cours d'un bleu plein, et le menu des proportions en mode zone, sur un
  panneau de 44. Une zone posée, la barre se tient contre elle.
- **En bas**, à 42 : la consigne du mode dans sa pastille. Elle ne se clique pas, et s'efface
  dès que le bouton est tenu ou que le pointeur est à moins de 24 points.
- **La zone** : cernée d'un pointillé de l'accent du système, l'écran autour sous un voile. Posée,
  elle a huit poignées ; un rapport imposé n'en garde que les coins, une taille imposée aucune.
- **La fenêtre visée** s'éclaire de l'accent du système, et le reste de l'écran est voilé.

### Annotation sur l'écran
Après le tracé, dans la même fenêtre plein écran (`appli/sur_l_ecran.rs`, ADR 0060) :
- **La zone** ne bouge pas, et garde sa taille. Le voile, le pointillé et les huit poignées sont
  ceux de la sélection ; les poignées servent avec tous les outils.
- **Deux panneaux** l'un sous l'autre, à 8, sur le même milieu : la barre, puis les réglages de
  l'outil, à découvert tant qu'ils tiennent. Ensemble, ils se tiennent contre la zone : dessous, dessus
  si le bas manque, en haut de l'écran si la zone en prend la hauteur (ADR 0064). La barre ne bouge pas
  d'un outil à l'autre.
- **La barre** : les outils, sans « Recadrer », dont les poignées sont toujours là ; Annuler et
  Rétablir ; Épingler, Enregistrer, Fermer ; puis « Copier », seul plein, et sa touche ↵.
- **L'état** dans sa pastille à 42 du bas, ou en haut quand la barre est en bas : taille,
  annotations, et les trois touches qui finissent.
- **Opaques** : les deux panneaux, comme celui de la sélection.
- **Translucide** : la pastille de l'état, à 82 %, comme la consigne de la sélection. Les menus et
  le tiroir des tampons sont opaques : on y lit.
- **Espace** tenu efface les panneaux et la pastille, et le glisser déplace la zone.

Deux tests tiennent cela : le panneau se détache de tout gris que l'écran peut montrer, et la
pastille se lit sur le plus clair comme sur le plus sombre.

### Bibliothèque
La fenêtre des captures (`gestionnaire.rs`).
- **Tête** : la recherche, alignée sur la grille. À droite, trois boutons — la corbeille, annoter,
  exporter —, puis « Copier », seul plein. Quand il reste moins de 170 à la recherche, « Copier » perd
  son nom. Montrer une capture dans le gestionnaire de fichiers est au clic droit ; elle se glisse par
  son image.
- **Colonne des projets** : toutes les captures, celles sans projet, puis chaque projet. En bas, où
  vont les nouvelles captures.
- **Capture de la grille** : son image aux coins de 9, sous une ombre courte, cernée d'un filet blanc à
  10 %, puis son application en gras, et sa date avec son nombre d'annotations. Choisie, un anneau
  `bord_du_choisi` de 2 l'entoure, séparé d'elle par le fond : il se voit autour de toute image. Au
  survol, le même, fin et blanc. Une petite image n'est pas agrandie : elle se centre sur un fond
  `bloc`.
- **Plusieurs captures** se choisissent à la fois, pour exporter un mode opératoire : Copier,
  Annoter et la corbeille sont alors éteints.
- **Pied**, sous la grille : à gauche, la capture choisie et ce qu'on en sait, ou le nombre de captures
  et leur dossier ; à droite, les touches qui servent à choisir et à annoter, si elles tiennent.
- **Avis** : un bloc en tête de la grille, avec l'icône d'alerte, pour ce qui ne se lit pas.
- **Tiroir de l'éditeur** : la même grille, plus serrée, sur le fond de la fenêtre, une recherche en
  tête et un pied de 28. Un clic ouvre la capture. Celle de l'éditeur est choisie. Il ne jette rien.

### Accueil
- **Tête** : l'icône de l'application, de 44, son nom, et « Prêt à capturer » quand le raccourci répond.
  Le bouton des réglages est à droite, en face des boutons de la fenêtre sous macOS.
- **Action principale** : capturer une zone. Pleine, en dégradé bleu, 88 de haut, toute la largeur :
  une icône dans un carré clair de 48, son nom, ce qu'elle fait, et sa touche au bout.
- **Deux actions** côte à côte, de 54, sur un voile blanc à 7 % : la bibliothèque, avec son nombre de
  captures, et l'éditeur. Un badge de 26, un nom en gras ; ce qu'elle ouvre est dans sa bulle.
- **Dernières captures** : quatre images de 110 × 69. Un clic en ouvre une dans l'éditeur. Sans
  capture, une phrase le dit à leur place.
- **Lignes** : une mise à jour, un échec, une épingle. Une icône et une phrase entière, avec un
  bouton s'il y a quelque chose à faire. L'icône d'un échec est de la couleur `erreur`.
- **Note**, tout en bas, au milieu : ce que devient l'application, la fenêtre fermée.

### Réglages
Dix rubriques (`reglages.rs`) : Langue, Mises à jour, Captures, Cadre de chaque capture, Après la
capture, Préréglages, Thèmes, Vignette, Filigrane, Texte reconnu.
- **À gauche**, la colonne des rubriques, chacune avec son badge. En bas, où les réglages sont
  enregistrés.
- **À droite**, la page de la rubrique : sa tête, puis ses blocs. Ce qui empêche un réglage de
  s'appliquer ou de s'enregistrer se lit en tête, quelle que soit la page.
- **Filigrane** : le seul à avoir un aperçu, à droite, rendu par le cœur sur une capture inventée.
  « Aucun liseré » est une pastille barrée. Sa place se choisit dans une grille de neuf cases.

### Vignette
La carte qui suit une capture (`app/src/carte.rs`, ADR 0030) : l'image seule, sans barre ni
légende permanente. Sa fenêtre a sa taille.
- **Ses coins et son ombre** sont ceux du système : DWM sous Windows 11 ; sous macOS, le
  calque de la vue, à 12 points, en courbe continue, avec un liseré gris d'un pixel ; angles
  droits sous Linux.
- **Sa taille** : l'image réduite dans 280 × 172 points, jamais agrandie ; la carte jamais
  plus petite que 208 × 132, une image plus petite centrée sur le chrome.
- **Au survol**, un voile noir à 45 % couvre l'image, en 0,12 s. Il porte des pilules blanches à
  20 %, de 28 de haut : *Copier* et *Copier et fermer* côte à côte, *Annoter* dessous. Un rond sombre
  de 22 ferme, dans le coin haut gauche ; le même, à la punaise, épingle, dans le coin haut droit ;
  *Tout fermer* se pose à sa gauche. Les boutons prennent aussi les glissers : aucun ne part d'eux.
- **En bas**, une bande sombre arrondie porte le message — une confirmation, ou un échec avec
  l'icône d'alerte —, survolée ou non ; à défaut, au survol, les dimensions de l'image.
- **Faite pour le presse-papiers seulement**, elle propose *Annoter* et *Enregistrer* à la place de
  *Copier* et d'*Annoter*. Un fil bleu de 3, au ras du bas, dit le temps qu'il lui reste.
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

### Icônes (signature)
**Au trait, d'un seul gris.** Ce qui nomme une action, un outil ou une chose vient d'un jeu publié :
Fluent UI System Icons 1.1.348, de Microsoft, et pour le seul tampon Phosphor 2.1.1, tous deux sous
licence MIT. 56 icônes, en 16, 20 et 24 points, dans `app/icones/trait/`.

Ce ne sont pas des images à montrer mais des **masques**, huit fois plus fins que leur taille : la part
d'encre de chaque pixel. `icones/masques.rs` les réduit à l'une des trois tailles, la plus proche de
celle qu'on demande, les pose sur un pixel entier, et leur donne leur couleur à la peinture. Entre deux
pixels, sur un écran ordinaire, le trait pâlirait. Deux tests le tiennent : chaque masque est net à une
fois sa taille ; une icône se pose sur les pixels.

**Les échantillons** — une épaisseur, une pointe de flèche, une taille, un grain, une forme de bulle —
restent dessinés dans `icones.rs`, sur une grille de 20 unités, au trait de 1,5, bouts et angles ronds :
ils montrent la valeur qu'ils règlent. Un style de flèche est plus large que haut, 34 sur 20.

Les masques se refont par `scripts/icones/au-trait.py`, jamais à la main. Pour en ajouter une :
[`app/icones/README.md`](../app/icones/README.md). Les objets en volume (`sombre/`, `clair/`,
`planches/`) ne servent plus à l'application ; ils restent pour le site (issue #88).

### Icône de l'application
Elle est tracée dans le code (`app/src/icone_application.rs`) :
- un carreau au dégradé bleu ;
- le viseur blanc ;
- la flèche jaune de l'annotation.

Sous macOS, elle tient dans la grille d'Apple. L'accueil la montre à 44, l'alerte dessinée à 56.

### Named Rules
**The Drawn Icon Rule.** Une icône nouvelle vient de Fluent, en trois tailles, par
`scripts/icones/au-trait.py`, et se pose sur un pixel entier (ADR 0067). Seul un échantillon de style se
dessine dans `app/src/icones.rs`. Elle n'a qu'une couleur, celle qu'on lui donne, et n'est jamais une
icône du système.

**The Gesture Not Decoration Rule.** Au survol, une icône s'éclaircit, du gris au blanc, et un voile
paraît dessous. Elle ne bouge pas, ne grandit pas, ne change pas de teinte. Un seul mouvement veut dire
quelque chose : la coche de Copier, en fondu.

**The True Pixel Rule.** Un rendu se juge à un pixel par point : `scripts/captures/capturer.mjs --echelle
1`. Une capture à deux pixels par point cache une icône floue et un trait pâle.

## Do's and Don'ts

### Do:
- **Do** demander chaque couleur à `apparence::jetons`, et les mesures du système à
  `apparence::mesures`.
- **Do** reprendre un bouton, un badge, une rangée ou un bloc de formulaire avant de dessiner un
  contrôle nouveau.
- **Do** ajouter toute paire texte/fond nouvelle au test de contraste.
- **Do** regarder une fenêtre nouvelle dans les trois allures, avec `CAPTURE_CRAFT_SYSTEME` : le texte
  est plus grand sous Windows et GNOME, et la tête change sous macOS.
- **Do** juger un rendu à un pixel par point.
- **Do** passer toute durée d'animation par `apparence::duree`.
- **Do** écrire un échec dans l'encre ordinaire, avec l'icône d'alerte.

### Don't:
- **Don't** nommer un bleu dans une fenêtre : celui des contrôles est dans `Jetons::NUIT`, celui du
  système dans `apparence::accent()`.
- **Don't** donner l'accent du système à un contrôle.
- **Don't** employer `erreur` pour du texte.
- **Don't** faire une version claire d'une fenêtre, ni suivre le thème du système.
- **Don't** imiter les contrôles d'un système : hors des dialogues, la forme est la même partout.
- **Don't** mettre une seconde action pleine dans une fenêtre, ni un fond ou un contour sous un bouton
  au repos.
- **Don't** teinter l'icône d'un outil : les teintes des badges sont pour les listes.
- **Don't** poser une bande d'un bord à l'autre sur l'image ou sur l'écran figé.
- **Don't** chercher la police d'un autre système.
- **Don't** mêler au jeu une icône du système, une police d'icônes ou un glyphe Unicode.
- **Don't** montrer une icône entre deux tailles, ni retoucher un masque à la main.
- **Don't** arrondir la capture ni la recadrer pour l'interface, dans l'éditeur.

## Écarts connus

- **Images de contrôle** : celles de l'issue #89 sont prises sous Linux, où le texte est en Inter. Ni
  SF Pro, ni Segoe UI, ni les boutons de la fenêtre de macOS n'y paraissent.
- **Échelles d'écran entre deux** (125 %, 150 %) : l'icône est posée sur un pixel entier, mais son trait
  ne vaut plus un nombre entier de pixels.
- **Matériaux** : pas de verre sous macOS, ni Mica ni Acrylic sous Windows ; un dégradé peint les
  remplace.
- **GNOME** :
  - pas de lecture de la police de l'interface : Inter, pas Adwaita Sans ;
  - la barre de titre reste celle du gestionnaire de fenêtres, pas une barre d'en-tête
    fondue.
