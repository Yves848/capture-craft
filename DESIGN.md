---
name: Capture-Craft
description: L'éditeur d'annotation de Capture-Craft — le standard de la catégorie, chrome neutre, un seul accent bleu, des icônes dessinées qui font le geste de leur outil.
colors:
  accent-clair: "#0068d6"
  accent_survol-clair: "#005bbf"
  sur_accent-clair: "#ffffff"
  chrome-clair: "#f5f5f6"
  toile-clair: "#dddde0"
  groupe-clair: "#e8e8eb"
  filet-clair: "#d4d4d8"
  texte-clair: "#1d1d1f"
  texte_second-clair: "#5c5c62"
  texte_eteint-clair: "#b2b2b8"
  survol-clair: "rgba(0, 0, 0, 0.063)"
  presse-clair: "rgba(0, 0, 0, 0.11)"
  champ-clair: "#ffffff"
  bouton-clair: "#ffffff"
  bord_bouton-clair: "#c8c8cd"
  erreur-clair: "#d70015"
  bandeau-clair: "rgba(44, 44, 47, 0.96)"
  sur_bandeau-clair: "#f5f5f7"
  ombre_capture-clair: "rgba(0, 0, 0, 0.27)"
  accent-sombre: "#0a6cff"
  accent_survol-sombre: "#005fe0"
  sur_accent-sombre: "#ffffff"
  chrome-sombre: "#28282b"
  toile-sombre: "#19191b"
  groupe-sombre: "#1f1f22"
  filet-sombre: "#3a3a3e"
  texte-sombre: "#ececee"
  texte_second-sombre: "#9e9ea5"
  texte_eteint-sombre: "#5d5d63"
  survol-sombre: "rgba(255, 255, 255, 0.086)"
  presse-sombre: "rgba(255, 255, 255, 0.149)"
  champ-sombre: "#1c1c1f"
  bouton-sombre: "#3a3a3e"
  bord_bouton-sombre: "#4a4a4f"
  erreur-sombre: "#ff6b61"
  bandeau-sombre: "rgba(54, 54, 58, 0.96)"
  sur_bandeau-sombre: "#f5f5f7"
  ombre_capture-sombre: "rgba(0, 0, 0, 0.59)"
  erreur_sur_bandeau: "#ff7a70"
  annotation-rouge: "#e5484d"
  annotation-orange: "#f76b15"
  annotation-jaune: "#ffd60a"
  annotation-vert: "#30a46c"
  annotation-bleu: "#0090ff"
  annotation-noir: "#111111"
  annotation-blanc: "#ffffff"
typography:
  heading:
    fontFamily: "system-ui semibold (SF Pro, Segoe UI), Inter Bold"
    fontSize: "17px"
    fontWeight: 600
  body:
    fontFamily: "system-ui (SF Pro, Segoe UI), Inter"
    fontSize: "13px"
    fontWeight: 400
  button:
    fontFamily: "system-ui (SF Pro, Segoe UI), Inter"
    fontSize: "13px"
    fontWeight: 400
  status:
    fontFamily: "system-ui (SF Pro, Segoe UI), Inter"
    fontSize: "12px"
    fontWeight: 400
  small:
    fontFamily: "system-ui (SF Pro, Segoe UI), Inter"
    fontSize: "11px"
    fontWeight: 400
rounded:
  touche: "4px"
  cadre-selection: "3px"
  arrondi: "7px"
  menu: "9px"
  groupe: "10px"
  fenetre: "12px"
  accueil: "14px"
  bandeau: "18px"
spacing:
  dans-un-groupe: "2px"
  groupe-de-droite: "6px"
  item: "8px"
  bord-barre-outils: "10px"
  bord-barres: "14px"
  marge-menu: "8px"
  marge-fenetre: "18px"
  marge-dialogue: "22px"
components:
  bouton-icone:
    backgroundColor: "transparent"
    textColor: "{colors.texte-clair}"
    rounded: "{rounded.arrondi}"
    width: "30px"
    height: "28px"
  bouton-icone-survol:
    backgroundColor: "{colors.survol-clair}"
    textColor: "{colors.texte-clair}"
    rounded: "{rounded.arrondi}"
  bouton-icone-actif:
    backgroundColor: "{colors.accent-clair}"
    textColor: "{colors.sur_accent-clair}"
    rounded: "{rounded.arrondi}"
    width: "30px"
    height: "28px"
  bouton-icone-desactive:
    backgroundColor: "transparent"
    textColor: "{colors.texte_eteint-clair}"
    rounded: "{rounded.arrondi}"
  bouton-principal:
    backgroundColor: "{colors.accent-clair}"
    textColor: "{colors.sur_accent-clair}"
    typography: "{typography.button}"
    rounded: "{rounded.arrondi}"
    padding: "0 14px"
    height: "28px"
  bouton-principal-survol:
    backgroundColor: "{colors.accent_survol-clair}"
    textColor: "{colors.sur_accent-clair}"
  bouton-principal-desactive:
    backgroundColor: "{colors.groupe-clair}"
    textColor: "{colors.texte_eteint-clair}"
  bouton-secondaire:
    backgroundColor: "{colors.bouton-clair}"
    textColor: "{colors.texte-clair}"
    typography: "{typography.button}"
    rounded: "{rounded.arrondi}"
    padding: "0 14px"
    height: "28px"
  groupe-d-outils:
    backgroundColor: "{colors.groupe-clair}"
    rounded: "{rounded.groupe}"
    padding: "3px"
    height: "34px"
  touche:
    backgroundColor: "{colors.groupe-clair}"
    textColor: "{colors.texte_second-clair}"
    typography: "{typography.small}"
    rounded: "{rounded.touche}"
    padding: "0 5px"
    height: "18px"
  pastille:
    rounded: "50%"
    size: "15px"
  bandeau:
    backgroundColor: "{colors.bandeau-clair}"
    textColor: "{colors.sur_bandeau-clair}"
    typography: "{typography.body}"
    rounded: "{rounded.bandeau}"
    padding: "9px 18px 9px 16px"
  champ:
    backgroundColor: "{colors.champ-clair}"
    textColor: "{colors.texte-clair}"
    typography: "{typography.body}"
    rounded: "{rounded.arrondi}"
    width: "300px"
---

# Design System: Capture-Craft

Ce document décrit l'éditeur tel qu'il est construit (issue #7) : `app/src/apparence.rs`
porte les jetons, `app/src/composants.rs` les contrôles, `app/src/icones.rs` les icônes,
`app/src/appli.rs` la disposition. L'interface est dessinée par egui : il n'y a ni CSS ni
page web. Les valeurs en `px` sont des points d'egui (un point = un pixel à l'échelle 1).

Les jetons existent en deux jeux, `Jetons::CLAIR` et `Jetons::SOMBRE`, aux mêmes noms : le
suffixe `-clair` ou `-sombre` de l'en-tête dit le thème. Les composants de l'en-tête citent
le jeu clair ; en thème sombre, chaque jeton y est remplacé par son homonyme `-sombre`.

## Overview

**Creative North Star: "L'établi silencieux"**

Un outil de la catégorie, joué franchement au niveau de CleanShot X : une barre d'icônes,
une barre de réglages qui suit l'outil, la capture posée sur une toile qui s'efface. Le
chrome est neutre, en gris de macOS, et suit le thème du système, clair ou sombre ; un seul
bleu y parle, pour l'outil en main, la sélection et l'action principale. L'image de
l'utilisateur est la seule chose vive de l'écran.

L'originalité ne se met pas dans le chrome : elle se met dans les icônes. Chacune est tracée
dans le code, au trait, sur une grille de 20 unités, et fait au survol le geste de son
outil — la flèche s'allonge, le rectangle s'étire, le masque se pixellise (ADR 0009).

La densité est celle d'un outil qu'on ouvre plusieurs fois par semaine pour quelques
secondes : deux rangées compactes en haut, une barre d'état fine en bas, tout le reste à la
toile.

**Key Characteristics:**
- Chrome neutre à deux thèmes, qui suivent celui du système.
- Un seul accent bleu, assez sombre pour porter du texte blanc à 4,5:1.
- L'actif en pastille pleine arrondie (7 px), jamais en soulignement ni en bordure.
- Icônes dessinées au trait de 1,5, bouts ronds, animées au survol.
- Séparation par filets d'un pixel et par l'écart de teinte chrome/toile, pas par l'ombre.

## Colors

Des gris neutres à peine bleutés, un bleu, et un rouge réservé à l'échec.

### Primary
- **Bleu d'action** (`accent`) : l'outil en main, l'action principale (« Copier », «
  Enregistrer » dans un dialogue), l'anneau de la pastille choisie, le cadre de sélection,
  le curseur de saisie, le point « non enregistré », la zone de dépôt. Il est plus sombre
  que le bleu système pour qu'un texte blanc s'y lise.
- **Bleu d'action appuyé** (`accent_survol`) : le même bouton survolé. Il s'assombrit au
  survol au lieu de s'éclaircir, pour garder le contraste.
- **Encre sur l'accent** (`sur_accent`) : blanc, dans les deux thèmes.

### Neutral
- **Chrome** (`chrome`) : le fond des trois barres, des dialogues et des menus.
- **Toile** (`toile`) : le fond sous la capture, en retrait du chrome — plus sombre en thème
  sombre, plus sombre aussi en thème clair, pour que l'image s'en détache.
- **Creux de groupe** (`groupe`) : le fond du groupe des outils, des touches dessinées, et du
  bouton principal désactivé.
- **Filet** (`filet`) : les séparateurs d'un pixel, le cadre des fenêtres et des touches.
- **Encre** (`texte`), **encre seconde** (`texte_second`), **encre éteinte**
  (`texte_eteint`) : texte et icônes ; la seconde pour les détails et les légendes ;
  l'éteinte pour les contrôles désactivés, seuls dispensés du contraste de 4,5:1.
- **Voile de survol** (`survol`) et **voile d'appui** (`presse`) : translucides, posés sur ce
  qui est dessous — blancs en thème sombre, noirs en thème clair.
- **Bouton** (`bouton`), **bord de bouton** (`bord_bouton`) : le bouton secondaire des
  dialogues ; le bord cerne aussi une pastille trop proche du chrome.
- **Champ** (`champ`) : le fond des champs de saisie.
- **Bandeau** (`bandeau`, `sur_bandeau`) : les messages flottants, sombres dans les deux
  thèmes.
- **Ombre de la capture** (`ombre_capture`) : seule ombre portée de la toile.

### Signal
- **Échec** (`erreur`) : un message d'échec sur le chrome ; `erreur_sur_bandeau` sur le
  bandeau sombre, quel que soit le thème.

### Couleurs d'annotation
Les sept pastilles de la barre de réglages (`annotation-*`) sont la matière de l'image, pas
celle de l'interface : elles ne servent jamais au chrome.

### Named Rules
**The Single Blue Rule.** Le bleu `accent` est la seule couleur saturée du chrome ; il dit «
en main, choisi, ou principal », rien d'autre. Une seule action principale pleine par barre.

**The Contrast Floor Rule.** Toute paire texte/fond vaut 4,5:1 au moins dans les deux
thèmes, et un test de `apparence.rs` le vérifie ; une couleur nouvelle entre dans ce test
ou n'entre pas. Seul le texte des contrôles désactivés en est dispensé.

**The Named Role Rule.** Le code de l'interface ne nomme aucune couleur : il demande ses
jetons à `apparence::jetons`. Un jeton dit un rôle, pas une teinte, et existe dans les deux
thèmes.

## Typography

**Body Font:** la police de l'interface du système — SF Pro sous macOS, en dessin « Text »
(taille optique 17, graisse 400), Segoe UI sous Windows —, Inter Regular à défaut ; les
polices d'egui derrière, pour les signes qu'aucune n'a.
**Display Font:** la même en semi-gras — SF Pro 590, Segoe UI Semibold —, Inter Bold à
défaut ; famille `gras`.

**Character:** Une seule famille à l'écran, celle du système : l'outil s'y lit comme les
applications voisines (issue #9). Inter reste celle du texte des annotations, qui doit être
le même sur toutes les machines (ADR 0006). La hiérarchie tient à la taille et à la
graisse, pas à un contraste de familles.

### Hierarchy
- **Heading** (semi-gras — 590 en SF Pro, 700 en Inter —, 17 px) : le titre d'un dialogue, celui de l'écran d'accueil.
- **Body** (400, 13 px) : libellés, noms d'outil, messages du bandeau, texte des dialogues.
- **Button** (400, 13 px) : texte des boutons principal et secondaire.
- **Status** (400, 12 px) : la barre d'état.
- **Small** (400, 11 px) : touches dessinées, aide sous le champ de saisie.

Hors échelle, une fois : « Dépose pour ouvrir cette capture » sur la toile, Inter Bold
15 px.

### Named Rules
**The One Family Rule.** La police du système, deux graisses, cinq tailles de 11 à 17 px ;
Inter seulement à sa place. Aucune autre famille.

## Layout

Une fenêtre en quatre zones empilées, toutes de hauteur fixe sauf la toile :

- **Barre d'outils** (46 px) : à gauche Ouvrir, Enregistrer, un filet, Annuler, Rétablir ;
  au centre les dix outils dans leur groupe, centrés dans la fenêtre tant que les deux
  autres groupes le permettent (16 px d'écart au moins) ; à droite Exporter puis «
  Copier », le bouton plein. Retrait de 10 px aux bords.
- **Barre de réglages** (36 px) : le nom de l'outil et sa touche — ou « Annotation choisie »
  —, dans une colonne fixe de 132 px pour que les pastilles ne bougent pas d'un outil à
  l'autre ; puis, séparés par des filets, les sept pastilles, le motif du masque ou la forme
  de l'étape, les trois tailles, et pour l'étape son numéro — « Suivant », ou « Numéro »
  quand une étape est choisie — dans un compteur ; Supprimer à droite quand une annotation
  est choisie. Ce qu'elle montre suit l'outil, ou l'annotation choisie (`Reglable` : Trait,
  Texte, Masque, Etape). Retrait de 14 px. La fenêtre ne descend pas sous 760 px de large :
  la barre d'une étape choisie y tient, Supprimer compris.
- **Toile** : le reste. La capture y est centrée avec une marge de 4 % du petit côté (de 8
  à 28 px), jamais agrandie au-delà d'un pixel d'image par pixel d'écran, son coin calé sur
  la grille des pixels.
- **Barre d'état** (26 px) : seulement quand une capture est ouverte. À gauche le nom, les
  dimensions, le nombre d'annotations ; à droite l'échelle d'affichage et « Non
  enregistré » avec un point d'accent. Retrait de 14 px, 14 px entre les éléments.

Rythme : 2 px entre les boutons d'un groupe, 6 px dans le groupe de droite, 8 px entre les
éléments ordinaires, 6 px verticalement ; filets verticaux de 18 px de haut dans une case de
9 px. Contrôles de 28 px de haut.

Pas de point de rupture : la fenêtre se réduit, les outils se décentrent pour ne pas
chevaucher les groupes latéraux, le bandeau se limite à 620 px de large.

### Named Rules
**The Canvas Owns The Window Rule.** Le chrome a une hauteur fixe ; tout ce qui reste est à
la toile, et la barre d'état disparaît quand elle n'a rien à dire.

## Elevation & Depth

Le chrome est plat : les barres se séparent par un filet d'un pixel et par l'écart de
teinte entre chrome et toile. Les ombres sont réservées à ce qui flotte au-dessus — la
capture sur la toile, les dialogues, les menus, le bandeau.

### Shadow Vocabulary
- **Capture** (`0 6px 26px`, `ombre_capture`) : sous l'image ; un filet extérieur d'un pixel
  l'accompagne (blanc à 7 % en thème sombre, noir à 10 % en thème clair).
- **Fenêtre / dialogue** (`0 10px 32px`, noir à 47 % en sombre, 20 % en clair).
- **Menu / infobulle / champ de saisie** (`0 4px 14px`, noir à 43 % en sombre, 16 % en
  clair).
- **Bandeau** (`0 4px 16px`, noir à 27 %, fondu avec le bandeau).

### Named Rules
**The Flat Chrome Rule.** Aucune ombre dans les barres ; une ombre dit « ceci flotte », et
seul ce qui flotte en porte.

## Shapes

Un rayon de base de 7 px (`ARRONDI`) pour tout contrôle : bouton d'icône, bouton principal
et secondaire, champs. Les contenants prennent un rayon plus grand à mesure qu'ils
englobent : groupe des outils 10 px (le rayon de base plus sa marge de 3 px, pour des
courbes concentriques), menus 9 px, dialogues et zone de dépôt 12 px, carte d'accueil
14 px. Les petites pièces restent serrées : touche 4 px, cadre de sélection 3 px. Le
bandeau est une gélule (moitié de sa hauteur, 18 px au plus). La capture garde ses angles
droits : c'est l'image de l'utilisateur. Les pastilles de couleur sont des disques.

## Components

### Buttons
- **Bouton d'icône** : 30 × 28 px, icône de 20 px au centre, sans fond au repos. Survolé, un
  voile (`survol`) monte en 180 ms (cubic-out) et redescend en 140 ms ; appuyé, le voile
  passe à `presse` et l'icône rétrécit de 8 % en 70 ms. L'icône fait son geste pendant ce
  temps. Désactivé : encre éteinte, ni voile ni geste. Infobulle : le nom, et la touche
  dessinée s'il y en a une (délai 350 ms).
- **Actif** (l'outil en main, la taille ou le motif choisis) : pastille pleine `accent`,
  icône `sur_accent` ; survolé, il glisse vers `accent_survol`.
- **Principal** : plein `accent`, 28 px de haut, 14 px de part et d'autre, icône facultative
  de 16 px suivie de 6 px, texte 13 px blanc ; survolé `accent_survol`. Désactivé : fond
  `groupe`, encre éteinte.
- **Secondaire** (dialogues) : fond `bouton`, filet `bord_bouton` à l'intérieur, texte seul,
  même voile au survol que le bouton d'icône.

### Groupe d'outils
Le creux `groupe`, rayon 10 px, 3 px de marge, dix boutons d'icône à 2 px d'écart. C'est
l'unique conteneur visible de la barre d'outils.

### Compteur
Un bouton d'icône « un de moins », le nombre dans un champ de 48 × 24 px — il se tape, ou se
tire de côté —, un bouton « un de plus », à 2 px d'écart. Les deux boutons dispensent de
taper des chiffres, qui demandent ⇧ sur la rangée du haut d'un clavier AZERTY. Le champ n'a
d'autre borne que celles de son type : une borne plus étroite ramènerait, à l'affichage et
sans le dire, un numéro plus grand déjà dans le document.

### Pastille de couleur
Un disque de 15 px dans une case de 24 × 28 ; au survol il grossit de 0,8 px de rayon et un
anneau fin `texte_second` paraît ; appuyé, il rétrécit d'un pixel. Choisie, un anneau
`accent` de 2 px l'entoure à distance, le chrome entre les deux. Une pastille trop proche du
chrome (le blanc en thème clair, le noir en thème sombre) reçoit un cerne `bord_bouton`.

### Touche dessinée
18 px de haut, 18 px de large au moins, fond `groupe`, filet `filet`, rayon 4, texte 11 px
`texte_second`. Elle donne le raccourci à côté du nom de l'outil, dans les infobulles et sur
l'écran d'accueil.

### Inputs / Fields
- **Champ de saisie du texte** : sous le texte en cours, dans un cadre flottant ; fond
  `champ`, 300 px de large, deux lignes, aide en 11 px dessous, erreur en `erreur`. Curseur
  de 1,5 px `accent`, sélection de texte en `accent` à 55 % (sombre) ou 30 % (clair).

### Toile et sélection
L'annotation choisie est cernée d'un double trait : 3,5 px blanc dessous, 1,5 px `accent`
dessus, rayon 3, à 3 px de sa boîte — lisible sur n'importe quelle image. Un fichier tenu
au-dessus de la toile y fait paraître une zone `accent` à 10 %, bordée de 2 px, en 160 ms.

### Accueil
Une carte de 440 × 270 px au plus, rayon 14, au centre de la toile : fond `chrome` à 55 %,
bord en pointillés de 1,5 px `filet`. Une icône d'image de 44 px, le titre, une ligne
d'explication, puis le bouton principal « Ouvrir une image… » et « ou coller » avec sa
touche. Au survol d'un fichier, en 180 ms, le fond devient plein, le pointillé et l'icône
passent à l'accent, et le soleil de l'icône se lève.

### Bandeau des messages
Une gélule `bandeau` flottant à 20 px du bas de la toile, centrée, 620 px au plus ; une
icône de 18 px (coche, ou alerte en `erreur_sur_bandeau`), 10 px, le message en 13 px.
Elle monte de 8 px en fondu (180 ms à l'entrée, 240 ms à la sortie, cubic-out), reste 4 s,
10 s pour un échec, et se ferme d'un clic.

### Dialogue de confirmation
Modal de 420 px, marge 22 px, rayon 12 : titre en Heading, explication en `texte_second`,
18 px, puis « Ne pas enregistrer » (secondaire) à gauche, « Annuler » (secondaire) et «
Enregistrer » (principal) à droite.

### Icônes (signature)
Tracées par `icones::dessiner` sur une grille de 20 unités, trait de 1,5, bouts et angles
ronds, une seule couleur — l'encre de leur contrôle. `t`, de 0 à 1, est l'avancement du
survol ; à 0 toutes sont immobiles. Les outils, le fichier, l'historique, Supprimer, le
compteur et l'image d'accueil font un geste : le pointeur s'enfonce, la flèche s'allonge, la
ligne montre ses poignées, le rectangle s'étire, l'ellipse pivote, le crayon écrit, le
surligneur étend sa bande, le texte montre son curseur, le masque se pixellise, le numéro
monte et cède la place au suivant, le dossier s'ouvre, la flèche entre dans le bac ou en
sort, le demi-tour tourne, la copie se détache, le couvercle de la corbeille se soulève, le
moins se resserre et le plus s'étend. Les icônes de réglage (épaisseur, taille de texte,
grain, forme et taille de l'étape) montrent ce qu'elles donnent, sans geste ; la loupe du champ de recherche non plus,
qui ne désigne pas une action. Deux tests tiennent le jeu : chaque icône
reste dans son carré tout au long de son geste, et chaque icône animée change entre le repos
et le survol.

### Named Rules
**The Drawn Icon Rule.** Une icône nouvelle se dessine dans `app/src/icones.rs`, sur la
grille de 20, au trait de 1,5, avec son geste si elle désigne une action ; ni police
d'icônes, ni bibliothèque, ni glyphe Unicode (ADR 0009). Une étiquette de touche dans une
touche dessinée — « ⌫ », « Ctrl+V » — n'est pas une icône.

**The Gesture Not Decoration Rule.** Au survol, une icône fait le geste de son outil, en
180 ms ; elle ne tourne pas, ne zoome pas, ne change pas de couleur pour elle-même.

## Do's and Don'ts

### Do:
- **Do** demander chaque couleur à `apparence::jetons`, et donner à tout jeton nouveau sa
  valeur dans `CLAIR` et dans `SOMBRE`.
- **Do** ajouter toute paire texte/fond nouvelle au test de contraste de `apparence.rs`
  (4,5:1 dans les deux thèmes).
- **Do** marquer l'élément actif d'une pastille pleine `accent`, rayon 7 px, icône blanche.
- **Do** animer le survol en 180 ms cubic-out à l'entrée, 140 ms à la sortie, et appeler
  `composants::relancer` pour qu'une animation partie du repos avance sans attendre la
  souris.
- **Do** caler sur la grille des pixels ce qui doit être net : coin de la capture, filets
  verticaux, carré des icônes.
- **Do** donner un nom et, s'il y en a une, une touche à chaque bouton d'icône (infobulle
  et accessibilité).

### Don't:
- **Don't** introduire une seconde couleur d'accent, ni employer les couleurs d'annotation
  dans le chrome.
- **Don't** éclaircir l'accent au survol : il s'assombrit (`accent_survol`), pour garder le
  texte blanc lisible.
- **Don't** poser d'ombre dans les barres ; l'ombre est réservée à ce qui flotte.
- **Don't** remplacer une icône dessinée par une police d'icônes, une bibliothèque ou un
  glyphe Unicode.
- **Don't** revenir à l'interface egui par défaut : boutons texte sur deux rangées, gris
  uniformes, toile de la couleur du chrome.
- **Don't** arrondir la capture ni la recadrer pour l'interface : c'est l'image de
  l'utilisateur.

### Barre des modes
Dans la sélection, en bas de l'écran du pointeur, centrée, 96 px au-dessus du bord : une
gélule de 40 px de haut, rayon 12, fond presque noir à 92 % et filet blanc à 13 %, dans les
deux thèmes — elle se pose sur une image, pas sur le chrome. Deux boutons, « Zone » (viseur)
et « Fenêtre » (icône `Fenetre`), le mode en cours sur une pastille blanche à 20 %, puis un
filet et la consigne en 12 px. La fenêtre visée s'éclaire en `accent` à 22 %, bordée de 2 px
`accent`, le reste de l'écran voilé.

### Icône de l'application
Tracée dans le code (`app/src/icone_application.rs`) : un carreau au dégradé bleu, de
`#4C9DFF` à `#0A54D6`, rayon de 22,5 % ; le viseur blanc ; la flèche jaune `#FFCC2E` de
l'annotation. Aux petites tailles, sous 48 px, le viseur seul, plus épais. Sous macOS, le
carreau tient dans la grille d'Apple — 824 sur 1024, ombre portée — ; ailleurs, il occupe le
carré. L'accueil la montre en tête, à 52 px.

### Bibliothèque
La fenêtre des captures (issue #10), 1000 × 700 px, 560 × 400 au moins. En haut, la barre
d'outils de l'éditeur : à gauche le champ de recherche — fond `champ`, filet `bord_bouton`,
rayon 7, 28 px de haut, jusqu'à 320 px de large, loupe de 16 px `texte_second`, une croix
pour l'effacer — ; à droite, de droite à gauche, `Copier` en principal, Glisser, Annoter,
un filet, la corbeille, et le dossier. Au repos, rien n'est choisi : les actions sont
éteintes, sauf le dossier, qui montre alors la bibliothèque. En bas, la barre d'état : la
capture choisie — nom, dimensions, application et fenêtre, annotations —, ou le compte.

La toile porte la grille, 20 px de marge. Chaque mois a son en-tête, le mois en 14 px gras
`texte`, le compte en 12 px `texte_second`, puis ses captures en cases de 188 × 160, à 8 px
d'écart en largeur et 10 en hauteur. L'aperçu tient dans 172 × 108, entier, jamais agrandi
au-delà d'un pixel d'écran par pixel d'image, calé sur les pixels, ombré comme la capture
de l'éditeur. Dessous, l'application en 12,5 px `texte`, puis la date — « 19 nov. · 14:02 »
— et les annotations en 11 px `texte_second`. Survolée, la case reçoit un voile `survol`,
rayon 9 ; choisie, le voile `presse`, et l'application passe sur une pastille `accent`,
rayon 5. Un document illisible se dit par l'icône d'alerte en `erreur`, à 12 px, devant la
légende : en texte, le rouge ne tient pas 4,5:1 sur la toile claire.

En tête de grille, un avis — carte `chrome`, filet `filet`, rayon 10, alerte de 20 px en
`erreur` — dit ce qui ne se lit pas et les originaux restés sans leur image, avec deux
boutons secondaires. Sans capture, ou sans réponse à la recherche, une icône de 44 px, un
titre et une phrase tiennent lieu de grille, au centre.

## Écarts connus

Ce que le système ne tient pas encore, constaté dans le code :

- **Vignette** : une fenêtre carrée au chrome gris, pas encore la carte flottante, arrondie
  et ombrée, qu'on attend sur un Mac (A-17).
- **Barre de titre de macOS** : elle n'est pas encore fondue dans la barre d'outils ; la
  fenêtre garde sa barre de titre séparée.
- **Mouvement réduit** : aucun. egui ne lit pas le réglage du système ; les gestes des
  icônes, les fondus du bandeau et de l'accueil jouent toujours.
- **Bibliothèque** : une capture à la fois ; ni sélection multiple, ni anneau de focus pour
  le clavier sur la case choisie.
- **Icônes à l'échelle 1** : seul le coin de leur carré est calé sur les pixels ; leurs traits
  ne le sont pas, et un trait de 1,5 px peut baver sur deux pixels.
