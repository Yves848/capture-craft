---
name: Capture-Craft
description: L'application de bureau Capture-Craft — toute de nuit, la même sous macOS, Windows et Linux quel que soit leur thème, avec des tuiles à peine teintées, des icônes d'objets en volume, une seule action pleine par fenêtre, et l'accent du système gardé pour ce qu'on capture.
colors:
  nuit-chrome: "#161a2a"
  nuit-toile: "#101422"
  nuit-bloc: "#1d2131"
  nuit-fenetre: "#1b2032"
  nuit-champ: "#262b3c"
  nuit-groupe: "#262b3c"
  nuit-filet: "#373a48"
  nuit-bord_champ: "#3f4455"
  nuit-bord: "#505466"
  nuit-texte: "#ffffff"
  nuit-texte_second: "#bfc7db"
  nuit-texte_eteint: "#6b7288"
  nuit-accent: "#1679f6"
  nuit-accent_survol: "#2b86f8"
  nuit-accent_presse: "#0866ed"
  nuit-sur_accent: "#ffffff"
  nuit-principal-haut: "#248cff"
  nuit-principal-bas: "#0866ed"
  nuit-choisi: "#1f75e0"
  nuit-bord_du_choisi: "#63bdff"
  nuit-lien: "#63bdff"
  nuit-reussite: "#61e8b5"
  nuit-erreur: "#ff8a8a"
  tuile-bleu: "#63bdff"
  tuile-violet: "#c7a8ff"
  tuile-menthe: "#61e8b5"
  tuile-sarcelle: "#63e8de"
  tuile-gris: "#bfc7db"
  tuile-orange: "#ffb547"
  tuile-rouge: "#ff8a8a"
  tuile-jaune: "#ffe066"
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
  apercu: "8px"
  tuile: "10px"
  rangee: "10px"
  pastille: "10px"
  menu: "10px"
  bloc: "12px"
  fenetre: "14px"
  panneau: "15px"
spacing:
  ecart-tuiles: "5px"
  air-panneau: "8px"
  marge-flottante: "12px"
  entre-rangees: "13px"
  marge-fenetre: "14px"
  entre-groupes: "15px"
  marge-page: "22px"
  rangee: "40px"
  pied: "44px"
  tete-macos: "54px"
  tete: "62px"
components:
  flottant-panneau:
    backgroundColor: "{colors.nuit-chrome}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.panneau}"
    padding: "8px"
  flottant-bouton:
    backgroundColor: "#262a39"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.tuile}"
    width: "38px"
    height: "38px"
  flottant-bouton-choisi:
    backgroundColor: "#1a437c"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.tuile}"
    width: "38px"
    height: "38px"
  flottant-bouton-principal:
    backgroundColor: "{colors.nuit-accent}"
    textColor: "{colors.nuit-sur_accent}"
    rounded: "{rounded.tuile}"
    height: "38px"
  flottant-pastille:
    backgroundColor: "{colors.nuit-chrome}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.pastille}"
    height: "30px"
  bouton-principal:
    backgroundColor: "{colors.nuit-accent}"
    textColor: "{colors.nuit-sur_accent}"
    rounded: "{rounded.controle}"
    height: "30px"
  bouton-secondaire:
    backgroundColor: "{colors.nuit-groupe}"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.controle}"
    height: "30px"
  rangee:
    backgroundColor: "transparent"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.rangee}"
    height: "40px"
  rangee-choisie:
    backgroundColor: "#193968"
    textColor: "{colors.nuit-texte}"
    rounded: "{rounded.rangee}"
    height: "40px"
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
- `app/src/flottant.rs` porte le panneau et ses tuiles, `app/src/composants.rs` les contrôles
  ordinaires, `app/src/formulaire.rs` ceux des réglages, `app/src/icones.rs` les icônes ;
- `app/src/chrome.rs` porte la tête et le pied des fenêtres, l'accueil et les menus ;
- `app/src/plateforme.rs` porte la barre de titre, `app/src/appkit.rs` ce qui reste à AppKit ;
- `app/src/appli.rs`, `gestionnaire.rs`, `reglages.rs`, `carte.rs`, `chaine.rs` et `selection.rs`
  portent les fenêtres.

L'interface est dessinée par egui : il n'y a ni CSS ni page web. Les valeurs en `px` sont des
points d'egui.

Il y a **une seule allure**, de nuit, sous les trois systèmes et quel que soit leur thème
([ADR 0066](../docs/adr/0066-toute-l-application-est-de-nuit-et-egui-dessine-ses-fenetres.md)).
Seuls le texte, les dialogues et la barre de titre changent d'un système à l'autre (voir *Ce qui
reste au système*).

## Overview

**Creative North Star: « De nuit, partout »**

Toutes les fenêtres sont de nuit : la bibliothèque, les réglages, l'accueil, l'éditeur avec sa toile
et ses tiroirs, la vignette, les dialogues. Elles n'imitent aucun système. Un bleu nuit presque noir
porte des blocs un ton plus clairs, et ce qui est choisi s'y lit en bleu.

Une même matière sert partout : la **tuile**. Née dans le panneau flottant de l'éditeur et de la
sélection
([ADR 0058](../docs/adr/0058-l-editeur-et-la-selection-ont-la-meme-forme-sous-les-trois-s.md),
[ADR 0065](../docs/adr/0065-les-controles-flottants-sont-un-panneau-de-nuit-a-tuiles-te.md)), elle
se tient aussi devant une rubrique des réglages, un projet de la bibliothèque, une action de
l'accueil. Son icône est l'image d'un petit objet en volume
([ADR 0063](../docs/adr/0063-les-icones-des-boutons-flottants-sont-des-images-d-objets-en.md)), sur
un fond à peine teinté de sa couleur. On vise un outil par son objet.

Ce qui n'a pas d'image est tracé dans le code au trait, sur une grille de 20 unités. Au survol,
l'icône fait le geste de son outil : la flèche s'allonge, le rectangle s'étire, le masque se
pixellise (ADR 0009). Un seul geste de plaisir s'y ajoute : Copier répond lui-même, son icône devient
une coche.

On ouvre l'outil plusieurs fois par semaine, pour quelques secondes : le chrome reste sombre et
calme, et l'image de l'utilisateur est ce qu'il y a de plus grand et de plus clair à l'écran.

**Key Characteristics:**
- Une seule palette, `Jetons::NUIT`, sous macOS, Windows et Linux, en thème clair comme en sombre.
- Une tuile teintée devant chaque outil, chaque rubrique, chaque projet, chaque action.
- Un seul bouton plein par fenêtre, en dégradé bleu.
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
  - sous macOS, la bibliothèque, les réglages et l'accueil passent dessous : il n'en reste que les
    boutons de la fenêtre, posés dans la tête de nuit. L'éditeur garde la sienne ;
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
  enregistrées, et le fichier dans le titre.

`plateforme.rs` pose aussi une `NSToolbar` vide, au style unifié, sur les fenêtres qui passent sous
leur barre de titre. On ne la voit pas : elle ne sert qu'à donner leur place aux boutons de la
fenêtre.

## Colors

Des bleus nuit pour les fonds, un bleu vif pour ce qui agit et ce qui est choisi, et des teintes
claires, très diluées, sous les icônes. Une seule palette : `Jetons::NUIT`, dans `apparence.rs`.

### Primary
- **Bleu des contrôles** (`accent`, `#1679f6`) : l'interrupteur, la glissière, le bord du champ qui a
  le clavier, l'anneau de la pastille choisie, le bord du bandeau, le point « non enregistré », la
  zone de dépôt, le fil de la vignette.
- **Principal** : l'action principale, en dégradé de `#248cff` en haut à `#0866ed` en bas, encre
  blanche. Un voile blanc l'éclaire au survol, un voile noir l'assombrit à l'appui.
- **Choisi** (`choisi`, `#1f75e0`) : jamais posé pur, toujours mêlé au fond.
  - Dans une liste, une grille ou des segments : 34 %, bordé de `bord_du_choisi` à un tiers.
  - Sur une tuile d'outil : 45 %, bordée de `bord_du_choisi` (`#63bdff`), 1,5.
- **Lien** (`lien`, `#63bdff`) : un geste écrit sans bouton, et le point du projet où vont les
  nouvelles captures.

### L'accent du système
`apparence::accent()`, à ne pas confondre avec le jeton `accent` : c'est la couleur choisie dans le
système. Elle ne sert qu'à ce qu'on capture ou annote :
- le pointillé qui cerne la zone et l'image qui sera copiée, et leurs poignées ;
- la fenêtre ou l'écran visés pendant la sélection ;
- l'annotation choisie et ses poignées, et les zones que propose le masquage assisté.

### Neutral
Du plus sombre au plus clair :
- **Toile** (`toile`, `#101422`) : sous la capture, sous la grille de la bibliothèque, sous une page
  de réglages, et le pied d'une fenêtre.
- **Chrome** (`chrome`, `#161a2a`) : la tête, les colonnes, les tiroirs, l'accueil.
- **Fenêtre** (`fenetre`, `#1b2032`) : les dialogues, les menus, les infobulles.
- **Bloc** (`bloc`, `#1d2131`) : un bloc de réglages, un avis de la bibliothèque.
- **Champ** et **groupe** (`champ`, `groupe`, `#262b3c`) : un champ, le creux des segments, un bouton
  ordinaire, une touche dessinée.
- **Traits** : le filet qui sépare (`filet`, `#373a48`), le bord d'un champ (`bord_champ`,
  `#3f4455`), le bord de ce qui flotte (`bord`, `#505466`), plus clair pour se voir sur un écran
  noir.
- **Encres** : `texte` blanc, `texte_second` (`#bfc7db`), `texte_eteint` (`#6b7288`).
- **Voiles** : `survol`, blanc à 7 % ; `presse`, blanc à 14 %.
- **Ombre de la capture** (`ombre_capture`) : noir à 51 %.

Le panneau flottant va de `chrome` en haut à `toile` en bas.

### Signal
- **Réussite** (`reussite`, `#61e8b5`) : la coche du bandeau, et « prêt » sur l'accueil.
- **Échec** (`erreur`, `#ff8a8a`) : une couleur de **graphisme**, pas de texte. L'icône d'alerte la
  porte, et le message s'écrit dans l'encre ordinaire. Elle borde aussi le bandeau d'un échec.

### Couleurs des tuiles
Chaque icône en volume a la sienne, dans `icones/images.rs` : bleu, violet, menthe, sarcelle, gris,
orange, rouge, jaune (`tuile-*`). La tuile n'en prend que 16 %. Un réglage, au trait, n'a pas de
couleur : sa tuile prend 7 % de blanc.

### Couleurs d'annotation
Les sept pastilles du menu Couleur (`annotation-*`) sont la matière de l'image, pas celle de
l'interface. Elles ne servent jamais au chrome.

### Named Rules
**The One Night Rule.** L'application n'a qu'une palette, `Jetons::NUIT`. Elle ne suit pas le thème
du système, et aucune fenêtre n'a de version claire.

**The Accent Marks The Capture Rule.** L'accent du système cerne ce qu'on capture ou annote, rien
d'autre. Les contrôles ont le bleu de la nuit, qui dit « principal, choisi, en marche ».

**The Colour Helps Rule.** La couleur d'une tuile est celle de son icône, dont elle ne prend qu'un
voile : elle aide à viser, elle ne dit rien à elle seule. Ce qui est choisi se reconnaît aussi à son
bord, un bouton éteint à son icône grise et en retrait.

**The Contrast Floor Rule.** Tout texte vaut au moins 4,5:1 sur son fond.
`chaque_texte_se_lit_sur_son_fond` le vérifie, dans `apparence.rs`, et les tests de `flottant.rs` le
font pour les tuiles. Une exception à 3:1 : le blanc sur le bleu plein. Les icônes et les bords
tiennent 3:1. Le texte des contrôles désactivés est dispensé de contraste. Une couleur nouvelle entre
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
fenêtre des réglages, 18 pour celui d'une page de réglages.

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
| Éditeur | 1280 × 820 | 920 × 420 sous macOS, 860 sous Windows, 840 sous Linux |
| Bibliothèque | 1000 × 700 sous macOS, 1080 × 720 ailleurs | 620 × 400 |
| Réglages | 1060 × 700 | 940 × 580 |
| Accueil | 520 × 384 sous macOS, 560 × 354 sous Windows, 580 × 354 sous Linux | sa taille |

### Tête, colonne et pied
- **Tête** de la bibliothèque : 62 de haut, 54 sous macOS, où elle est aussi la barre de titre. On y
  déplace la fenêtre, et un double-clic fait ce que le système demande. Marge de 14 à droite ; à
  gauche, 18, ou la place des boutons de la fenêtre sous macOS.
- **Colonne de navigation**, à gauche, sur le chrome : 236 sous macOS et 260 ailleurs pour les
  projets ; 240 et 264 pour les rubriques des réglages. Air de 10 de part et d'autre, rangées de 40, à
  2 l'une de l'autre.
- **Clavier** : avec Tab, le contrôle atteint est cerné de `bord_du_choisi`, 2 px, coins de 8, dans
  toutes les fenêtres ; un clic efface ce contour. `apparence.rs` le pose, un contrôle nouveau n'a
  rien à faire pour l'avoir.
- **Pied** de la bibliothèque et de l'accueil : 44, sur la toile, sous un filet.

### Éditeur
Une toile d'un bord à l'autre, sans bande : la barre flotte en haut, l'état en bas (`flottant.rs`,
ADR 0058). Les mesures sont les mêmes sous les trois systèmes.

| | |
|---|---|
| Haut de l'éditeur | 123 : le panneau, et 9 de part et d'autre |
| Panneau | 105, coins de 15, 8 d'air ; deux rangées à 13 l'une de l'autre, un filet au milieu |
| Rangée de l'état | 50, sa pastille 30 |
| Tuile | 38 × 38, icône 26, coins de 10, 5 d'écart ; 10 de plus pour le chevron d'un menu |
| Entre deux groupes | 15, un filet au milieu |
| Marge | 12 |

- **Panneau**, au milieu du haut :
  - **première rangée** : le tiroir de la bibliothèque, et les outils ;
  - **seconde, à gauche** : Ouvrir et Enregistrer ; Annuler et Rétablir ; les menus des réglages de
    l'outil ; Supprimer quand une annotation est choisie ;
  - **seconde, à droite** : Exporter, « Copier et fermer », puis « Copier », seul plein, écrit en
    toutes lettres avec sa touche.

  Sa largeur garde la place de l'outil le plus chargé : elle ne change pas d'un outil à l'autre. Dans
  une fenêtre plus étroite que lui, les outils se replient en un menu (ADR 0041) et « Copier » perd
  son nom. Les largeurs sont connues d'avance : rien ne se mesure d'une passe sur l'autre.
- **État** : une pastille au milieu de la toile — nom, dimensions, annotations, ce qui n'est
  pas enregistré —, qui s'écarte vers la gauche quand la place manque ; à droite, les règles,
  la grille, l'aimant et le zoom, en boutons de texte sur leur propre panneau.
- **Image** : cernée d'un pointillé de l'accent du système, au-dehors : c'est ce qui sera copié. Ses
  poignées ne viennent qu'avec l'outil « Recadrer » : tirées, elles ôtent.
- **Recadrer** (`X`, ADR 0059) : l'outil montre l'image d'origine entière, sans son cadre. Ce
  qu'on ôte est sous le voile de la sélection, ce qu'on garde est cerné, huit poignées de 12 en
  dehors. La pastille dit la taille gardée, et suit la poignée. Deux boutons à la place des
  menus : « Garder toute l'image » et la coche, qui rend la capture recadrée.
- **Menus des réglages** — Thème, Couleur, Style, Taille ou Texte, Disposition —, le bouton de
  chacun montrant sa valeur :
  - pour le masque et la sélection, la forme de la zone : rectangle, ellipse, lasso, main
    levée, en pointillé (issue #20) ;
  - les pastilles — pour le fond du cadre, des pastilles dégradées, au bord adouci comme
    celui des pastilles unies ;
  - le motif, la forme ou les tailles ; pour le projecteur et la loupe, rectangle ou
    ellipse, puis la densité du voile ou le grossissement ;
  - pour l'étape, son numéro dans un compteur.

  La sélection sans rien
  de choisi ne montre que la forme de sa zone : une couleur ou une taille n'y agiraient sur
  rien.
- **Loupe choisie** : sur la toile, le détail qu'elle agrandit, cerné d'un pointillé blanc
  sur un trait d'accent — sa lentille peut être loin de lui (issue #44).
- **Zone en cours** : sur la toile, le bord de la zone qu'on trace, blanc cerné de sombre
  pour se voir sur toute image ; les sommets du lasso en pastilles, le premier plus gros —
  un clic dessus le referme.
- **Tiroirs**, sous le panneau, sur le chrome : à gauche, la bibliothèque, 228 de large, de 200 à 680
  (issue #15) ; à droite, les tampons, 248, et le masquage assisté, 300.
- **Toile** : la capture, centrée, jamais agrandie au-delà d'un pixel d'image par pixel
  d'écran, son coin calé sur la grille des pixels.

### Grille de la bibliothèque
Les captures par mois, la plus récente en tête, sur la toile. Marge de 16, 12 dans le tiroir.
- **Colonnes** : autant qu'il en tient de 176 de large, 190 là où le petit texte est à 12. Une case
  ne dépasse pas 216. Écart de 4 entre les colonnes, de 6 entre les rangées.
- **Case** : 8 d'air autour de l'image, qui a toujours la forme 16:10, puis deux lignes de texte.
- **En-tête d'un mois** : 42 de haut, son nom en gras, le nombre de captures à côté, en encre seconde.

### Accueil
Une tête, trois actions l'une sous l'autre, ce qui a à se dire, un pied. Il grandit quand ses
lignes — une mise à jour, un échec — ne laissent plus 12 points au-dessus du pied, et revient à sa
taille quand elles partent.

### Réglages
Dix rubriques à gauche, une page à la fois à droite. Une page a 560 de large au plus et 22 de marge ;
celle du filigrane a 374, et laisse la place de son aperçu.

### Named Rules
**The Canvas Owns The Window Rule.** Le chrome a une hauteur fixe ; tout le reste revient à
la toile.

**The Floating Controls Rule.** L'éditeur et la sélection n'ont pas de bande d'un bord à l'autre :
un panneau de nuit flotte sur la toile ou sur l'écran figé, et porte des tuiles sans contour. La
bibliothèque pose les mêmes tuiles dans sa tête, sans panneau.

**The One Filled Button Rule.** Un seul contrôle est plein par fenêtre, l'action principale :
Copier, dans l'éditeur et la bibliothèque. C'est aussi le seul bouton d'icône écrit en toutes
lettres.

## Elevation & Depth

La profondeur vient des tons : toile, chrome, bloc, champ, du plus sombre au plus clair, séparés
d'un filet. Les ombres sont réservées à ce qui flotte au-dessus : le panneau, la capture, les
dialogues, les menus, le bandeau.

- **Panneau flottant** : `0 2px 12px`, noir à 35 %. Sur l'écran figé, une seconde le soulève :
  `0 14px 44px`, noir à 59 %.
- **Dialogue** :
  - macOS : `0 12px 40px`, noir à 55 % ;
  - Windows, élévation 128 de Fluent : `0 32px 64px`, noir à 37 % ;
  - GNOME : `0 4px 24px`, noir à 43 %.
- **Menu, infobulle** : `0 4px 16px`, noir à 43 % ; sous Windows, `0 8px 16px`, noir à 26 %.
- **Bandeau** : `0 4px 16px`, noir à 43 %.
- **Capture** : `0 6px 26px`, `ombre_capture`.

## Shapes

Les mêmes coins sous les trois systèmes :

| | Rayon |
|---|---|
| Touche dessinée | 5 ; 4 sur une tuile |
| Bouton de texte, champ, segments | 8 |
| Image d'une capture dans la grille | 8 |
| Tuile d'outil, pastille de texte, rangée d'une colonne, menu | 10 |
| Bloc, capture de la grille, action de l'accueil | 12 |
| Dialogue | 14 |
| Panneau flottant | 15 |

Une tuile posée devant ce qu'elle nomme garde la même proportion : un quart de son côté, plus un.
Les boutons des dialogues de macOS et de GNOME sont des capsules, bornées à la demi-hauteur de ce
qu'elles arrondissent (`arrondi_de`). Dans l'éditeur, la capture garde ses angles droits : c'est
l'image de l'utilisateur.

## Components

### Tuiles et panneau flottant
L'éditeur, la sélection et la tête de la bibliothèque (`flottant.rs`). Dans l'éditeur et la
sélection, un panneau opaque porte les tuiles (`flottant::teinte`) ; sur l'écran figé, une grande
ombre le soulève, sur la toile de l'éditeur une courte :

| | Fond, sur le chrome | Bord |
|---|---|---|
| Au repos | 16 % de la couleur de l'icône ; 7 % de blanc pour un réglage | aucun |
| Survolé | 8 points de plus | aucun |
| Pressé | 6 de plus encore | aucun |
| Choisi | `#1f75e0` à 45 % | `#63bdff`, 1,5 |
| Éteint | deux fois et demie moins qu'au repos | aucun |
| Principal | un dégradé de `#248cff` à `#0866ed` | aucun |

- **Touche** : le raccourci d'un mode ou de « Copier », dans un petit cadre blanc à 9 %, de 18.
- **Pastille** : le fond du chrome et le bord de ce qui flotte, coins de 10.
- **Pointillé** : 1 px de l'accent du système au-dehors de ce qu'il cerne, sur un filet sombre quand
  il passe sur une image.
- **Poignée** : un carré blanc de 12 aux coins doux, bordé de l'accent du système, à 7 du bord.

Des tests tiennent ces teintes dans chaque état : le texte à 4,5:1 sur sa tuile, le bord du choix à
3:1, le panneau ou son bord à 1,5:1 de tout gris de l'écran figé.

Survol en 180 ms (cubic-out), retour en 140 ms ; appui en 70 ms. `apparence::duree` rend 0 quand le
système demande moins d'animations.

### Tuile devant un nom
`flottant::tuile` : la même tuile, qui n'est pas un bouton. La rangée qui la porte l'est. 28 de côté
devant une rubrique ou un projet, 44 devant une action de l'accueil et en tête d'une page de
réglages. Dans une rangée choisie, elle est d'un bleu un peu plus clair que la rangée.

### Rangée
`composants::rangee` : une rubrique, un projet, une action. Toute la largeur se clique.
- **Au repos** : sans fond. **Survolée** : un voile. **Choisie** : un fond et un bord bleus.
- **Dans une colonne** : 40 de haut, une tuile de 28, le nom, en gras si elle est choisie. Un projet
  ajoute son nombre de captures, et un point bleu si les nouvelles captures y vont.

### Boutons ordinaires
- **Bouton de texte** (`bouton_principal`, `bouton_secondaire`) : 30 de haut, coins de 8, sans bord.
  Le principal est en dégradé bleu, l'ordinaire sur `groupe`.
- **Petit bouton d'icône** (`bouton_icone`) : 30 × 30, icône au trait de 18, sans fond au repos.
- **Lien** (`lien`) : un geste écrit en gras, de la couleur du lien, souligné au survol.

### Copier répond
La copie réussie, qu'elle vienne du bouton ou du clavier, change l'icône de Copier en
coche :
- elle entre en 0,22 s, en `back_out` ;
- elle reste 1,4 s en tout ;
- elle repart en 0,2 s.

Il en va de même dans l'éditeur et la bibliothèque. `composants::cle(nom)`
désigne le bouton, et `composants::confirmer(ctx, cle)` le fait répondre. Avec moins
d'animations, la coche paraît et disparaît sans mouvement.

### Formulaire
Les contrôles des réglages (`formulaire.rs`), les mêmes sous les trois systèmes :
- **Tête de page** : une tuile de 44, le nom de la page en gras, une phrase dessous.
- **Titre de bloc** : en gras, petit, en encre seconde, au-dessus du bloc.
- **Bloc** : fond `bloc`, filet, coins de 12. Un filet sépare deux lignes.
- **Ligne** : 30 de haut, le nom du réglage dans une colonne de 78, puis ses contrôles.
- **Interrupteur** : une piste de 36 × 21 au bout de la ligne, bleue en marche, son bouton blanc.
  Toute la ligne se clique, avec la phrase qui l'explique. Un oui qu'on ne change pas reste bleu, en
  retrait.
- **Segments** : des choix exclusifs côte à côte dans un creux `champ` ; celui en vigueur est bleu,
  bordé et en gras. La place est comptée pour le gras : choisir n'élargit rien.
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
`composants::saisie_de_recherche` : une loupe, la saisie, et une croix quand il y a du texte. Échap
l'efface aussi.
- **Dans la tête de la bibliothèque** : sans cadre, une loupe de 20 et un texte plus grand de 3.
- **Dans le tiroir** : dans un champ de 30, une loupe de 16.

### Bandeau des messages
Une pastille, la même partout : fond `chrome`, coins de 10, à 8 du bas de la toile. Elle est bordée de
bleu, ou de `erreur` pour un échec. 620 de large au plus. Une icône de 18, coche ou alerte, puis le
message. Il reste 4 s, 10 s pour un échec, et se ferme d'un clic.

### Compteur
Un bouton « un de moins », le nombre dans un champ de 48 × 24, et un bouton « un de plus ». Les deux
boutons évitent de taper des chiffres, qui demandent ⇧ sur la rangée du haut d'un clavier AZERTY.

### Pastille de couleur, touche dessinée
- **Pastille** : un disque de 15. Choisie, elle porte un anneau bleu de 2. Elle est
  cernée si elle est trop proche du chrome.
- **Touche** : le raccourci, dans un creux `groupe` bordé d'un filet, coins de 5.

### Barre de la sélection
Une seule barre, sous les trois systèmes, sur l'écran du pointeur : au raccourci, celui où il était ;
ensuite, celui où il passe.
- **En haut de l'écran**, à 48 du bord — sous l'encoche d'un MacBook — : les quatre modes, leur
  nom et leur touche, et le menu des proportions en mode zone, sur un panneau d'une rangée. Une zone
  posée, la barre se tient contre elle.
- **En bas**, à 42 : la consigne du mode dans sa pastille. Elle ne se clique pas, et s'efface
  dès que le bouton est tenu ou que le pointeur est à moins de 24 points.
- **La zone** : cernée d'un pointillé de l'accent du système, l'écran autour sous un voile. Posée,
  elle a huit poignées ; un rapport imposé n'en garde que les coins, une taille imposée aucune.
- **La fenêtre visée** s'éclaire de l'accent du système, et le reste de l'écran est voilé.

### Annotation sur l'écran
Après le tracé, dans la même fenêtre plein écran (`appli/sur_l_ecran.rs`, ADR 0060) :
- **La zone** ne bouge pas, et garde sa taille. Le voile, le pointillé et les huit poignées sont
  ceux de la sélection ; les poignées servent avec tous les outils.
- **Le panneau de l'éditeur**, sans ce qui touche aux fichiers, contre la zone : dessous, dessus si
  le bas manque, en haut de l'écran si la zone en prend la hauteur (ADR 0064). À droite de la seconde
  rangée : Épingler, Enregistrer, Fermer, puis « Copier », seul plein.
- **L'état** dans sa pastille à 42 du bas, ou en haut quand la barre est en bas : taille,
  annotations, et les trois touches qui finissent.
- **Opaques** : le panneau et ses tuiles, comme ceux de la sélection.
- **Translucide** : la pastille de l'état, à 82 %, comme la consigne de la sélection. Les menus et
  le tiroir des tampons sont opaques : on y lit.
- **Espace** tenu efface le panneau et la pastille, et le glisser déplace la zone.

Deux tests tiennent cela : le panneau se détache de tout gris que l'écran peut montrer, et la
pastille se lit sur le plus clair comme sur le plus sombre.

### Bibliothèque
La fenêtre des captures (`gestionnaire.rs`).
- **Tête** : la recherche prend la gauche. À droite, des tuiles en trois groupes — le dossier et la
  corbeille ; annoter et glisser ; exporter —, puis « Copier », seul plein. Quand il reste moins de
  170 à la recherche, « Copier » perd son nom.
- **Colonne des projets** : toutes les captures, celles sans projet, puis chaque projet. En bas, où
  vont les nouvelles captures.
- **Capture de la grille** : son image aux coins de 8, cernée d'un filet blanc à 10 %, puis son
  application en gras, et sa date avec son nombre d'annotations. Choisie, sa case a un fond et un bord
  bleus. Une petite image n'est pas agrandie : elle se centre sur un fond `bloc`.
- **Plusieurs captures** se choisissent à la fois, pour exporter un mode opératoire : Copier,
  Annoter, Glisser et la corbeille sont alors éteints.
- **Pied** : à gauche, les touches de la bibliothèque, si elles tiennent ; à droite, la capture
  choisie et un lien pour l'annoter, ou le nombre de captures et leur dossier.
- **Avis** : un bloc en tête de la grille, avec l'icône d'alerte, pour ce qui ne se lit pas.
- **Tiroir de l'éditeur** : la même grille sur le chrome, une recherche en tête et un pied de 28. Un
  clic ouvre la capture. Celle de l'éditeur est choisie. Il ne jette rien.

### Accueil
- **Tête** : l'icône de l'application, de 48, son nom, une phrase, et la tuile des réglages à droite.
- **Trois actions**, en rangées de 66 : capturer une zone, ouvrir la bibliothèque, ouvrir l'éditeur.
  Chacune a sa tuile de 44, son nom en gras, ce qu'elle fait, et au bout sa touche ou un chevron. La
  première, qu'on vient chercher, paraît choisie.
- **Lignes** : une mise à jour, un échec, une épingle. Une icône de 18 et une phrase entière, avec un
  bouton s'il y a quelque chose à faire. L'icône d'un échec est de la couleur `erreur`.
- **Pied** : à gauche, un point vert et le raccourci, quand il répond ; à droite, ce que devient
  l'application, la fenêtre fermée.

### Réglages
Dix rubriques (`reglages.rs`) : Langue, Mises à jour, Captures, Cadre de chaque capture, Après la
capture, Préréglages, Thèmes, Vignette, Filigrane, Texte reconnu.
- **À gauche**, la colonne des rubriques, chacune avec sa tuile. En bas, où les réglages sont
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
**Au trait**, tracées par `icones::dessiner` sur une grille de 20 unités, au trait de 1,5, bouts et
angles ronds, d'une seule couleur : l'encre de leur contrôle. `t`, de 0 à 1, est l'avancement du
survol. Deux tests tiennent le jeu :
- chaque icône reste dans son carré ;
- chaque icône animée change entre le repos et le survol.

**Sur une tuile, une image** (`icones/images.rs`, ADR 0063) : les outils, les modes, le
fichier, l'historique et les sorties y sont de petits objets en volume, à 26 dans une tuile de
38 — un crayon, un dossier jaune, un tampon de bois. Les rubriques, les projets et les actions de
l'accueil prennent les mêmes. Chacune est une image de 128 × 128, réduite à la taille exacte de
l'écran, et a une couleur, celle de sa tuile. Éteinte, l'image est grise, à 38 %. Un réglage —
épaisseur, style, forme — garde son dessin au trait, à 21, dans l'encre. Pour en ajouter une :
[`app/icones/README.md`](../app/icones/README.md).

### Icône de l'application
Elle est tracée dans le code (`app/src/icone_application.rs`) :
- un carreau au dégradé bleu ;
- le viseur blanc ;
- la flèche jaune de l'annotation.

Sous macOS, elle tient dans la grille d'Apple. L'accueil la montre à 48, l'alerte dessinée à 56.

### Named Rules
**The Drawn Icon Rule.** Une icône nouvelle se dessine dans `app/src/icones.rs`, sur la
grille de 20, au trait de 1,5, avec son geste si elle désigne une action (ADR 0009). Si une tuile
la montre, elle a aussi son image dans `app/icones/` (ADR 0063), et la couleur de sa tuile. Elle
n'est jamais une icône du système.

**The Gesture Not Decoration Rule.** Au survol, une icône au trait fait le geste de son outil ; elle
ne tourne pas, ne zoome pas, ne change pas de couleur pour elle-même. L'image d'une tuile
n'a pas ce geste : elle se soulève d'un point et grandit de 8 %.

## Do's and Don'ts

### Do:
- **Do** demander chaque couleur à `apparence::jetons`, et les mesures du système à
  `apparence::mesures`.
- **Do** reprendre une tuile, une rangée ou un bloc de formulaire avant de dessiner un contrôle
  nouveau.
- **Do** ajouter toute paire texte/fond nouvelle au test de contraste.
- **Do** regarder une fenêtre nouvelle dans les trois allures, avec `CAPTURE_CRAFT_SYSTEME` : le texte
  est plus grand sous Windows et GNOME, et la tête change sous macOS.
- **Do** passer toute durée d'animation par `apparence::duree`.
- **Do** écrire un échec dans l'encre ordinaire, avec l'icône d'alerte.

### Don't:
- **Don't** nommer un bleu dans une fenêtre : celui des contrôles est dans `Jetons::NUIT`, celui du
  système dans `apparence::accent()`.
- **Don't** donner l'accent du système à un contrôle.
- **Don't** employer `erreur` pour du texte.
- **Don't** faire une version claire d'une fenêtre, ni suivre le thème du système.
- **Don't** imiter les contrôles d'un système : hors des dialogues, la forme est la même partout.
- **Don't** mettre un second bouton plein dans une fenêtre, ni un contour autour de chaque tuile.
- **Don't** remettre une bande d'un bord à l'autre dans l'éditeur ou la sélection.
- **Don't** chercher la police d'un autre système.
- **Don't** remplacer une icône dessinée par une icône du système, une police d'icônes ou un
  glyphe Unicode.
- **Don't** arrondir la capture ni la recadrer pour l'interface, dans l'éditeur.

## Écarts connus

- **Images de contrôle** : celles de l'issue #89 sont prises sous Linux, où le texte est en Inter. Ni
  SF Pro, ni Segoe UI, ni les boutons de la fenêtre de macOS n'y paraissent.
- **Animations** : les trois fondus du dépôt d'un fichier sur l'éditeur ne passent pas par
  `apparence::duree`, et restent quand le système demande moins d'animations.
- **Bouton plein** : le masquage assisté et le détourage en cours en posent un second dans leur
  tiroir, à côté de « Copier ».
- **Échec en couleur** : le refus du nom d'un thème et l'échec d'un mode opératoire, dans leurs
  dialogues, s'écrivent encore en `erreur`.
- **Détourage d'une image** : sa glissière et sa case sont celles d'egui, pas celles du formulaire.
- **Matériaux** : pas de verre sous macOS, ni Mica ni Acrylic sous Windows ; les fonds sont unis.
- **GNOME** :
  - pas de lecture de la police de l'interface : Inter, pas Adwaita Sans ;
  - la barre de titre reste celle du gestionnaire de fenêtres, pas une barre d'en-tête
    fondue.
- **Icônes à l'échelle 1** : seul le coin de leur carré est calé sur les pixels.
