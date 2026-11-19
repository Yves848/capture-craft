---
name: Capture-Craft, le site
description: La notice de Capture-Craft, un mode opératoire imprimé, numéroté, annoté avec les outils mêmes de l'application.
colors:
  papier: "#ffffff"
  papier-2: "#f2f4f8"
  papier-3: "#e4e9f1"
  encre: "#0f1724"
  encre-2: "#4b5568"
  encre-3: "#8a93a6"
  filet: "#d6dce6"
  bleu: "#1662e0"
  bleu-fonce: "#0d4fbf"
  bleu-nuit: "#082a66"
  jaune: "#ffd60a"
  rouge: "#e5484d"
  rose-jamais: "#fff1f1"
  code-texte: "#e8edf6"
  code-commentaire: "#9fb0c8"
typography:
  affiche:
    fontFamily: "Archivo, system-ui, sans-serif"
    fontSize: "clamp(2.5rem, 0.9rem + 4.2vw, 5.4rem)"
    fontWeight: 790
    lineHeight: 0.93
    letterSpacing: "-0.04em"
    fontVariation: "'wdth' 125"
  titre:
    fontFamily: "Archivo, system-ui, sans-serif"
    fontSize: "clamp(2.05rem, 1.2rem + 2.7vw, 3.75rem)"
    fontWeight: 760
    lineHeight: 1
    letterSpacing: "-0.03em"
    fontVariation: "'wdth' 118"
  sous-titre:
    fontFamily: "Archivo, system-ui, sans-serif"
    fontSize: "clamp(1.3rem, 1.12rem + 0.6vw, 1.6rem)"
    fontWeight: 700
    lineHeight: 1.15
    letterSpacing: "-0.012em"
    fontVariation: "'wdth' 110"
  chapeau:
    fontFamily: "Archivo, system-ui, sans-serif"
    fontSize: "clamp(1.1rem, 1rem + 0.45vw, 1.3rem)"
    fontWeight: 400
    lineHeight: 1.5
  texte:
    fontFamily: "Archivo, system-ui, sans-serif"
    fontSize: "clamp(1rem, 0.96rem + 0.2vw, 1.0875rem)"
    fontWeight: 400
    lineHeight: 1.6
    letterSpacing: "0"
  petit:
    fontFamily: "Archivo, system-ui, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 400
    lineHeight: 1.6
  etiquette:
    fontFamily: "Archivo, system-ui, sans-serif"
    fontSize: "0.8125rem"
    fontWeight: 650
    letterSpacing: "0.03em"
    fontVariation: "'wdth' 112"
  mono:
    fontFamily: "ui-monospace, SF Mono, Cascadia Mono, Menlo, Consolas, monospace"
    fontSize: "0.9em"
    fontFeature: "'tnum'"
rounded:
  touche: "6px"
  bouton: "8px"
  fenetre: "12px"
  vignette: "14px"
  pastille: "50%"
spacing:
  gouttiere: "clamp(16px, 4.4vw, 64px)"
  section: "clamp(4.5rem, 9vw, 9.5rem)"
  largeur: "84rem"
components:
  bouton-principal:
    backgroundColor: "{colors.bleu}"
    textColor: "{colors.papier}"
    rounded: "{rounded.bouton}"
    padding: "0 1.15em"
    height: "46px"
  bouton-principal-hover:
    backgroundColor: "{colors.bleu-fonce}"
  bouton-second:
    backgroundColor: "{colors.papier}"
    textColor: "{colors.encre}"
    rounded: "{rounded.bouton}"
    padding: "0 1.15em"
    height: "46px"
  bouton-second-hover:
    backgroundColor: "{colors.papier-2}"
  bouton-inverse:
    backgroundColor: "{colors.papier}"
    textColor: "{colors.bleu-fonce}"
    rounded: "{rounded.bouton}"
    padding: "0 1.15em"
    height: "46px"
  bouton-inverse-hover:
    backgroundColor: "{colors.papier-2}"
  pastille:
    backgroundColor: "{colors.bleu}"
    textColor: "{colors.papier}"
    rounded: "{rounded.pastille}"
    size: "2rem"
  pastille-grande:
    backgroundColor: "{colors.bleu}"
    textColor: "{colors.papier}"
    rounded: "{rounded.pastille}"
    size: "2.75rem"
  pastille-renvoi:
    backgroundColor: "{colors.jaune}"
    textColor: "{colors.encre}"
    rounded: "{rounded.pastille}"
    size: "1.7rem"
  touche:
    backgroundColor: "{colors.papier}"
    textColor: "{colors.encre}"
    rounded: "{rounded.touche}"
    height: "1.85em"
    padding: "0 0.45em"
  cote:
    backgroundColor: "{colors.encre}"
    textColor: "{colors.papier}"
    typography: "{typography.mono}"
    rounded: "{rounded.touche}"
    padding: "3px 9px"
  vignette:
    backgroundColor: "{colors.papier}"
    textColor: "{colors.encre}"
    rounded: "{rounded.vignette}"
    padding: "12px"
  avis:
    backgroundColor: "{colors.papier-2}"
    textColor: "{colors.encre-2}"
    rounded: "10px"
    padding: "14px 16px"
  avis-jamais:
    backgroundColor: "{colors.rose-jamais}"
    textColor: "{colors.encre-2}"
    rounded: "10px"
    padding: "14px 16px"
  bloc-code:
    backgroundColor: "{colors.encre}"
    textColor: "{colors.code-texte}"
    typography: "{typography.mono}"
    rounded: "10px"
    padding: "16px 18px"
  mentions:
    backgroundColor: "{colors.encre}"
    textColor: "{colors.papier}"
    typography: "{typography.petit}"
    padding: "40px 0 36px"
---

# Design System: Capture-Craft, le site

Ce document décrit le système visuel du site public de Capture-Craft (`site/`), tel qu'il est
livré le 2026-11-19 (issue #12). Il est tiré de `site/actifs/site.css`, `site/actifs/site.js`,
des gabarits et de `site/langues/fr.json`, et vérifié sur l'aperçu `/fr/`. L'éditeur de
l'application a son propre système, dans le [DESIGN.md](../DESIGN.md) de la racine ; ce
document ne le remplace pas. La direction d'origine est le contrat « La notice »
(`.impeccable/surfaces/site-gabarits-accueil-html.md`) ; le parcours de l'accueil est dans
[BRIEF.md](BRIEF.md). Là où le contrat et le site livré divergent, c'est le site livré qui
est décrit ici, et l'écart est dit.

Les titres des huit sections restent en anglais : c'est la forme canonique du format
DESIGN.md, que les outils lisent.

## Overview

**Creative North Star : « La notice »**

Le site est la notice de Capture-Craft : un mode opératoire imprimé, numéroté, annoté avec
les outils mêmes de l'application. Chaque étape a un numéro, et ce numéro est son adresse
(`#etape-3` sur l'accueil, `#annoter` dans le guide, avec la pastille 5). Les figures sont
dessinées au trait, légendées, cotées en pixels. Le site refuse la page de catégorie : pas
de titre centré, pas de grande capture flottante sur dégradé, pas de grille de fonctions.

La matière est celle d'un imprimé technique. Papier blanc franc, encre bleu-noir, et le bleu
de l'icône en aplats qui possèdent des régions entières : la couverture, la plaque de fin,
l'en-tête de Télécharger. Le jaune est celui de l'annotation (flèche, surligneur, pastilles
de renvoi, sélection de texte). Le rouge, sur le papier du site, dit « jamais ». Le trait
est celui des icônes de l'application : rond, sur une grille de 20 unités, transcrit de
`app/src/icones.rs` par `site/actifs/icones.js`.

Les écrans dessinés à l'intérieur de la notice (la scène de la chaîne, l'éditeur, la
bibliothèque, la vignette, la surface de l'essai) ne sont pas en couleurs de site : ils
citent la palette de l'application (`#0068d6`, `#f5f5f6`, `#e8e8eb`, `#d4d4d8`, `#1d1d1f`,
`#5c5c62`, et les sept couleurs d'annotation). Une notice montre l'appareil tel qu'il est.

**Key Characteristics:**
- Des aplats bleus pleins, sans dégradé, qui tiennent une région entière.
- Des numéros partout : pastilles d'étape, renvois, sommaire, index de marge.
- Le vocabulaire de l'outil comme ornement : cadre de sélection à quatre coins, cote en
  pixels, touches dessinées, loupe à pixels.
- Archivo large et grasse pour les titres, Archivo pour le texte, mono système pour les
  cotes, chemins et noms de fichiers.
- Des surfaces de papier plates, séparées par des filets ; l'ombre est réservée aux objets
  d'écran.
- Un mouvement de cran : ça claque, dépasse et se pose ; rien ne glisse mollement, rien ne
  fond.

## Colors

Un papier, une encre, un bleu qui possède des régions, et deux couleurs d'annotation.

### Primary
- **Bleu de l'icône** (`bleu`) : aplat de la couverture, de la plaque, de l'en-tête de
  Télécharger, de l'aperçu de la vignette ; fond du bouton principal ; pastille d'étape
  pleine et pastille courante du sommaire et de l'index ; contour de focus
  (`outline: 2.5px`). Aussi la `theme-color` des pages.
- **Bleu foncé** (`bleu-fonce`) : survol du bouton principal ; texte du bouton inversé posé
  sur le bleu.
- **Bleu nuit** (`bleu-nuit`) : fond de l'acte « Des fichiers, pas un service » ; bord des
  touches de la couverture.

### Secondary
- **Jaune de surligneur** (`jaune`) : pastilles de renvoi (1, 2, 3 de la couverture), flèche
  de la couverture, surligneur des scènes, `::selection` du texte. Jamais en fond de
  région.

### Tertiary
- **Rouge d'interdit** (`rouge`) : anneau et barre des quatre pictogrammes « Ce qu'il n'y a
  pas ». Sur le papier du site, il ne sert qu'à dire « jamais » ; son pendant clair, le
  **rose de l'avis** (`rose-jamais`), est le fond de l'avis du guide qui dit que le masque
  n'est jamais un flou. Dans les écrans dessinés, le même rouge est la couleur d'annotation
  par défaut de l'application (cadre, flèche, texte de la scène, couleur de départ de
  l'essai) et le carré central de la loupe : c'est la palette de l'outil, pas un « jamais ».

### Neutral
- **Papier** (`papier`) : fond des pages et des actes clairs ; texte et traits posés sur le
  bleu.
- **Papier 2** (`papier-2`) : fond de la chaîne, de « Pourquoi » sur Télécharger, de l'avis
  ordinaire, du survol des boutons seconds, du bouton désactivé, du `code` en ligne.
- **Papier 3** (`papier-3`) : fond de l'écran de la chaîne et de la surface de l'essai ;
  gris des moniteurs dans le dessin « avant ».
- **Encre** (`encre`) : texte des titres, bord des touches, filet fort de 2 px, fond de la
  cote, des mentions, des blocs de code, des étiquettes de l'index.
- **Encre 2** (`encre-2`) : texte courant, chapeaux, légendes.
- **Encre 3** (`encre-3`) : traits secondaires des dessins ; bord du bouton second au
  survol ; texte du bouton désactivé.
- **Filet** (`filet`) : filets de 1 px entre lignes de table, entre sections, sous l'en-tête.
- **Texte de code** (`code-texte`) et **commentaire** (`code-commentaire`) : sur le fond
  d'encre des blocs de code.

Sur le bleu et sur le bleu nuit, le texte est blanc, à pleine opacité pour le titre et la
phrase ; les textes seconds descendent à `rgb(255 255 255 / 0.86)` puis `0.72` (mentions)
et `0.68` (intitulés des légendes du rail).

### Named Rules
**La règle de l'aplat plein.** Un bleu possède sa région d'un bord à l'autre, sans dégradé,
sans texture, sans halo. Les seuls tracés qui s'y posent sont blancs, à opacité réduite
(`0.34`, `0.30`, `0.16`, `0.06` pour le bureau dessiné), et le jaune de la flèche.

**La règle des deux palettes.** Les couleurs de site habillent le papier ; les écrans
dessinés gardent la palette de l'application. On ne repeint pas l'éditeur aux couleurs du
site, et on ne pose pas `#0068d6` sur le papier.

## Typography

**Display Font :** Archivo (police variable auto-hébergée, `polices/archivo.woff2`, graisses
400 à 800, chasse 100 % à 125 %), repli `system-ui, sans-serif`.
**Body Font :** Archivo, chasse normale (100 %).
**Label/Mono Font :** mono du système (`ui-monospace, "SF Mono", "Cascadia Mono", Menlo,
Consolas, monospace`), pour cotes, chemins, noms de fichiers, blocs de code.

**Character :** une seule famille, tenue par sa chasse. Large et très grasse, elle fait
l'affiche ; normale, elle fait le texte d'une notice. La mono n'apparaît que là où un
chiffre ou un chemin doit être lu à l'identique.

### Hierarchy
- **Affiche** (790, chasse 125 %, `--t-affiche`, interligne 0,93, approche -0,04em) : le
  titre de la couverture, en deux lignes qui ne coupent pas au-dessus de 860 px. Les
  titres de page du guide, de Télécharger et de la 404 reprennent la même graisse, la même
  chasse et la même approche, avec leur propre `clamp` (jusqu'à 5,2 et 5,6rem).
- **Titre** (760, chasse 118 %, `--t-titre`, interligne 1, approche -0,03em) : les titres
  d'acte. La plaque le pousse à 122 % et `clamp(2.3rem, …, 4.6rem)`.
- **Titre d'étape** (760, chasse 116 %, `clamp(1.45rem, 1.1rem + 1.2vw, 2.2rem)`,
  interligne 1,02) : les cinq étapes de la chaîne. Les étapes du guide sont des titres à
  `clamp(1.7rem, …, 2.6rem)`.
- **Sous-titre** (700, chasse 110 %, `--t-sous-titre`, interligne 1,15) : les `h3`. Les
  colonnes de l'état les ramènent à 1,15rem.
- **Chapeau** (400, `encre-2`, interligne 1,5, 40ch par défaut) : la phrase qui suit un
  titre. La phrase de couverture est un chapeau plus grand (jusqu'à 1,45rem, 34ch).
- **Texte** (400, `--t-texte`, interligne 1,6, 62ch) : le corps. Le gras de mise en relief
  est à 650, en `encre`.
- **Petit** (`--t-petit`, 0,875rem) : légendes de figure, notes, mentions.
- **Étiquette** (650, chasse 112 %, `--t-etiquette`, approche 0,03em, capitales) : en-têtes
  de colonnes des tables, intitulé du sommaire, noms « macOS » et « Windows » dans le bloc
  à deux systèmes, intitulé « Mentions ».
- **Interface** (600 à 700, chasse 105 % à 112 %) : boutons (650, 105 %, 1rem), liens de
  l'en-tête (600), marque (760, 112 %), sélecteur de langue (700, 112 %, capitales).

Les chiffres des pastilles, des cotes et des barres d'état sont en chiffres tabulaires.
Titres en `text-wrap: balance`, paragraphes en `text-wrap: pretty`.

### Named Rules
**La règle de la chasse.** La hiérarchie se fait par la chasse autant que par le corps :
125 % pour l'affiche, 118 % pour les titres, 110 % à 116 % pour les intertitres, 100 % pour
le texte. Une nouvelle surface reprend ces paliers au lieu d'en inventer un.

**La règle de la mono utile.** La mono sert ce qui se recopie ou se mesure : cote, chemin,
nom de fichier, commande. Elle ne sert pas d'ornement.

## Layout

**Boîte et gouttière.** Le contenu tient dans une boîte de `largeur` (84rem) centrée, avec
une gouttière de `clamp(16px, 4.4vw, 64px)` de chaque côté. Les actes ont un rythme vertical
de `section` (`clamp(4.5rem, 9vw, 9.5rem)`) en haut et en bas. La couverture et la chaîne
sortent de la boîte : la couverture va d'un bord à l'autre, la scène de la chaîne s'étend à
`largeur + 120px` et laisse 56 px de plus à gauche pour l'index de marge.

**Grilles.** La couverture est une grille de 12 colonnes (gouttière de colonne
`clamp(12px, 2vw, 32px)`) : le cadre sur 8 colonnes, la vignette sur les 4 dernières, les
touches sur 6. Les actes de lecture sont à deux colonnes asymétriques : 5/7 (avant),
4/8 (fiche, sources, pourquoi), 6/5 (tête des fichiers), 7/5 (plaque), 3/9 (guide :
sommaire et notice), avec des écarts en `clamp(24px … 28px, 5vw, 80px … 88px)`. L'état et
les systèmes de Télécharger sont en trois colonnes séparées par des filets verticaux.

**Hauteurs.** La couverture prend `max(100svh, 640px)`. Le silence tient `92svh`, centré.
La scène de la chaîne tient `100svh` pendant l'épinglage. L'écran de la chaîne est en
16/10, limité à `100svh - 150px`.

**Densité.** Une notice aérée dans les actes de lecture, dense dans les mentions et la
fiche technique (lignes de 14 px de marge, filets de 1 px).

### Responsive
- **Au-dessous de 1180 px** (`max-width: 1179px`) : l'index de marge disparaît ; cinq traits
  de 26 × 4 px sous l'étape de la chaîne (`.chaine__compteur`) en tiennent lieu : fait en
  encre, courant en bleu, à venir en filet. Au-dessus, ils ne sont pas montrés.
- **Au-dessous de 1080 px** (`max-width: 1079px`) : sur la couverture, le cadre prend les
  12 colonnes ; la vignette passe en deuxième rangée, colonnes 7 à 12, à côté des touches.
  La chaîne passe en une colonne : texte de l'étape au-dessus, écran dessous, limité à
  `100svh - 300px` ; le texte des étapes s'élargit à 60ch.
- **Au-dessous de 861 px** (`max-width: 860px`) : la couverture perd sa hauteur minimale et
  passe en une colonne (cadre, puis touches, puis vignette pleine largeur) ; la flèche jaune
  disparaît ; les deux lignes du titre peuvent couper. Toutes les grilles à deux colonnes
  s'empilent ; « Ce qu'il n'y a pas » passe à deux colonnes ; l'état et les systèmes
  s'empilent avec un filet horizontal ; la fiche met chaque intitulé au-dessus de sa valeur ;
  le sommaire du guide n'est plus collant ; le bloc à deux systèmes s'empile ; la surface de
  l'essai passe en 4/3 ; les captures du rail font 74vw et l'arborescence 82vw.
- **Au-dessous de 601 px** (`max-width: 600px`) : le bureau dessiné de la couverture
  disparaît ; rogné, il ne laisserait que des traits.
- **Au-dessous de 521 px** (`max-width: 520px`) : la marque de l'en-tête perd son nom et
  garde l'icône ; les touches de l'étape 4 disparaissent ; les titres d'étape tombent à
  1,4rem ; les tables d'outils resserrent leurs marges et gardent leurs quatre colonnes.

Choix tranchés à la construction, à garder : pas de ligne de renvoi qui traverse la page
(à 390 px la gouttière fait 16 px, le trait passerait sur le texte) ; l'index des étapes ne
va pas dans l'en-tête, qui porte les trois parties du site ; la chaîne reste une miniature
sur téléphone, parce que grossir l'écran rognerait l'éditeur et la bibliothèque.

## Elevation & Depth

Le papier est plat. Les surfaces du site se séparent par des filets (1 px `filet`, 2 px
`encre` en tête d'un bloc) et par les aplats, jamais par une ombre. L'ombre est réservée
aux objets d'écran, qui flottent au-dessus de leur fond comme sur un vrai bureau : la
vignette, l'écran de la chaîne, les fenêtres dessinées, les captures du rail. Les ombres
sont teintées du bleu nuit (`rgb(8 30 80 / …)`), sauf celles du rail sur fond bleu nuit,
en noir.

### Shadow Vocabulary
- **Vignette** (`box-shadow: 0 2px 4px rgb(8 30 80 / 0.18), 0 22px 48px -10px rgb(8 30 80 / 0.5)`) :
  la vignette de la couverture.
- **Écran** (`box-shadow: 0 0 0 2.5px var(--encre), 0 30px 60px -24px rgb(8 30 80 / 0.45)`) :
  l'écran de la chaîne, contour d'encre compris.
- **Fenêtre dessinée** (`box-shadow: 0 0 0 1px rgb(10 18 32 / 0.18), 0 26px 50px -16px rgb(8 30 80 / 0.6)`) :
  l'éditeur et la bibliothèque posés sur l'écran.
- **Mini-vignette** (`box-shadow: 0 2px 4px rgb(8 30 80 / 0.2), 0 18px 34px -10px rgb(8 30 80 / 0.55)`) :
  la vignette qui paraît dans l'écran de la chaîne.
- **Capture du rail** (`box-shadow: 0 18px 36px -16px rgb(0 0 0 / 0.6)`) : les aperçus sur
  le bleu nuit.
- **Bulle d'aide** (`box-shadow: 0 10px 24px -8px rgb(8 30 80 / 0.5)`) : « Tracez une zone »
  au centre de la surface de l'essai.
- **Capture dans l'éditeur** (`filter: drop-shadow(0 6px 13px rgb(0 0 0 / 0.27))`) : reprise
  de l'ombre de capture de l'application.

### Named Rules
**La règle du papier plat.** Ce qui est imprimé ne flotte pas. Une ombre ne se pose que sous
un objet qui est un écran ou une fenêtre de l'application.

## Shapes

Le trait est rond (`stroke-linecap` et `stroke-linejoin` à `round`), à épaisseur constante
quel que soit l'agrandissement (`vector-effect: non-scaling-stroke`). Les icônes sont sur une
grille de 20 unités, à 20 px par défaut, 26 px dans les tables et les avis.

Rayons : `touche` (6 px) pour les touches, la cote et les étiquettes de l'index ;
`bouton` (8 px) pour les boutons et le sélecteur de langue ; `fenetre` (12 px) pour les
fenêtres dessinées, l'arborescence et le bloc à deux systèmes ; `vignette` (14 px) pour la
vignette et l'écran de la chaîne. Hors jetons : 5 px pour le `code` en ligne, 10 px pour
l'avis, les blocs de code et les captures du rail, 16 px pour la surface de l'essai,
999 px pour la bulle d'aide. Pastilles, marques d'état et puces de couleur sont des disques.

Bords : 1,5 px d'encre pour les touches (3 px en bas) et les contours dessinés ; 2 px
d'encre pour le filet de tête d'un bloc ; 2,5 px pour le contour de l'écran et de la
surface ; 6 px blancs pour les coins du cadre de sélection.

## Components

### Cadre de sélection à quatre coins
Le titre de la couverture est tenu comme une sélection. Quatre équerres blanches de
`clamp(28px, 3.4vw, 46px)`, trait de 6 px, angle arrondi à 10 px, aux quatre coins d'une
boîte ajustée au titre et à sa phrase. Le renvoi 2 (« la zone ») est posé au-dessus du coin
haut gauche. La flèche jaune entre par le coin haut droit, trait de 15 unités, à bouts ronds.
L'aperçu de la vignette reprend les mêmes équerres en petit.

### Cote
Une étiquette d'encre, texte blanc en mono tabulaire (0,78rem), rayon 6 px, posée sur le bord
bas du cadre, à droite. Elle donne la taille réelle du cadre en pixels du visiteur
(`largeur × hauteur`, multipliées par `devicePixelRatio`) et se met à jour au
redimensionnement. Dans la chaîne et l'essai, la même étiquette, dessinée en SVG, suit la
zone tracée et donne sa taille en pixels de l'écran dessiné (un point de scène vaut deux
pixels).

### Pastilles et renvois
- **Pastille d'étape** : disque bleu plein, chiffre blanc à 750, 2rem ; 2,75rem en grande
  (tête des étapes de la chaîne, de l'essai, du guide). Son numéro est l'adresse de
  l'étape.
- **Pastille creuse** : disque de papier cerclé d'encre (2 px, en ombre intérieure), pour
  les étapes à venir du sommaire et de l'index. L'étape courante passe au bleu plein ;
  dans l'index, les étapes passées passent à l'encre pleine et la courante grossit à 1,12.
- **Renvoi** : une pastille jaune de 1,7rem (chiffre d'encre), un trait de 2 px de
  `clamp(18px, 2.4vw, 36px)`, un mot à 650. Les trois renvois de la couverture désignent
  les touches (1), la zone (2), la vignette (3). Ils sont masqués aux lecteurs d'écran.
- **Index de marge** : la colonne des six pastilles creuses, reliées par un trait d'encre
  de 2 px, fixée au bord gauche. Elle paraît quand la chaîne atteint le milieu de l'écran et
  s'en va après l'essai. Le nom de l'étape sort au survol ou au focus, dans une étiquette
  d'encre.
- **Sommaire du guide** : même vocabulaire, trait de liaison en `filet`, collant à 24 px du
  haut, étape courante suivie à la lecture.
- **Sous-étapes du guide** : lettres a, b, c dans un cercle d'encre de 26 px, trait de
  1,5 px, sans remplissage. Elles ne remplacent pas les pastilles numérotées.

### Touches `kbd`
Une touche dessinée : fond de papier, bord d'encre de 1,5 px, rebord de 3 px en bas, rayon
6 px, Archivo à 650 (pas la mono), 1,85em de haut. Sur la couverture, le bord passe au bleu
nuit. Dans le silence, elles deviennent énormes (`clamp(1.9rem, 1rem + 4vw, 4.4rem)`, bord de
3 px, rebord jusqu'à 11 px). Dans la barre d'outils de l'essai et dans les réglages de
l'éditeur dessiné, elles s'aplatissent (bord de 1 px partout) et prennent la couleur de leur
bouton. La plateforme du visiteur décide quelles touches montrer (`data-plateforme` posé par
le script, `mac` par défaut, `win` si le système le dit) ; sans script, les deux jeux sont
visibles.

### Vignette
La vignette de l'application, en grand : papier, rayon 14 px, 12 px de marge intérieure,
ombre « vignette ». Elle porte un aperçu 16/9 sur le bleu (coins de sélection blancs,
lignes blanches, flèche jaune) et les deux actions de l'accueil empilées pleine largeur :
« Suivre la première version » (principal) et « Lire le guide » (second). Le renvoi 3 est
posé au-dessus, en blanc sur le bleu.

### Boutons
- **Forme** : rayon `bouton` (8 px), 46 px de haut au moins, `0 1.15em` de marge, bord de
  1,5 px, Archivo 650 chasse 105 %, 1rem.
- **Principal** : bleu plein, texte blanc ; survol bleu foncé.
- **Second** : papier, texte d'encre, bord `filet` ; survol bord `encre-3` et fond
  `papier-2`.
- **Inversé** (sur le bleu) : blanc, texte bleu foncé ; survol `papier-2`.
- **Sur bleu** : transparent, texte blanc, bord blanc à 55 % ; survol bord blanc plein et
  voile blanc à 8 %.
- **Désactivé** (Télécharger, tant qu'aucune version n'est publiée) : bouton second en
  `aria-disabled`, fond `papier-2`, texte `encre-3`, sans pointeur.
- **Appui** : `translateY(1px) scale(0.985)` en 120 ms.
- **Focus** : contour bleu de 2,5 px décalé de 3 px ; blanc sur la couverture, la plaque,
  l'en-tête de Télécharger et les mentions.

### Filets
Le filet fort (2 px d'encre) ouvre un bloc de référence : « Ce qu'il n'y a pas », la fiche
technique, l'état, les systèmes de Télécharger, le titre des pages, l'en-tête des tables.
Le filet fin (1 px `filet`) sépare les lignes et les colonnes à l'intérieur. Sur le bleu
nuit, le filet est blanc à 50 % ; dans les mentions, blanc à 20 %.

### Avis du guide
Une note encadrée par sa couleur de fond, sans bord : grille icône de 30 px et texte,
`14px 16px` de marge, rayon 10 px, 66ch au plus, texte `encre-2` avec le gras en encre.
Fond `papier-2` pour un avis ; fond rose pour un « jamais » (le masque n'est jamais un
flou). L'icône est l'alerte de l'application, au trait.

### Table des outils
Pleine largeur jusqu'à 66rem, sans cadre. En-tête en étiquette (capitales, 112 %), filet
d'encre de 2 px dessous ; lignes séparées par un filet fin. Première colonne de 44 px pour
l'icône de l'outil à 26 px, au trait d'encre ; nom de l'outil en gras d'encre ; la lettre en
touche ; l'usage en `encre-2`. Au survol ou au focus d'une ligne, l'icône fait le geste de
son outil, comme dans l'application. La table des raccourcis de l'éditeur suit le même
modèle.

### État « fait / à l'essai / prévu »
Trois colonnes sous un filet d'encre, chacune titrée par une marque de 14 px : disque
d'encre plein pour **Fait**, disque de papier cerclé d'encre pour **À l'essai**, disque
hachuré à 45° (`repeating-linear-gradient`, encre 2 px, vide 3 px) pour **Prévu**. Les
listes sont en `encre-2`. Tout ce qui n'est pas fait est dans « À l'essai » ou « Prévu »,
jamais ailleurs. La page Télécharger reprend le principe pour l'état de chaque système, avec
un disque cerclé de 12 px.

### Interdits
Quatre pictogrammes de 42 px : un objet au trait d'encre (2,4 unités) barré d'un anneau et
d'une barre rouges (4,5 unités, bouts ronds), suivis de leur mot à 650. « Pas de compte »,
« Pas de nuage », « Pas d'abonnement », « Pas de vidéo ». Grille de quatre colonnes à la
taille du contenu, deux sous 861 px.

### Plaque
La plaque du constructeur ferme l'accueil : aplat bleu plein, deux colonnes 7/5. À gauche,
l'état réel en titre de 122 % (« La première version n'est pas encore publiée. ») et son
chapeau ; à droite, le bouton inversé « Suivre la première version », le bouton sur bleu
« Construire depuis les sources », et une note en petit. L'en-tête de Télécharger est la
même plaque, en tête de page.

### Mentions
Le pied de page est un bloc de mentions d'affiche : fond d'encre, texte blanc à 86 %,
0,875rem. Une rangée tête (marque et résumé d'une phrase), une rangée de liens à 600 entre
deux filets blancs à 20 %, puis le bloc des mentions en 0,8125rem, blanc à 72 % : trois
paragraphes sur une grille (`repeat(auto-fit, minmax(min(100%, 16em), 1fr))`), chacun
limité à 62ch, si bien qu'aucune phrase ne passe d'une colonne à l'autre. Le premier s'ouvre
sur l'intitulé « MENTIONS » en capitales (0,75rem, 700, chasse 112 %). Dans l'ordre : licence
et absence de traceurs ; scènes inventées et crédits ; état de la version et langue de
l'application.

### En-tête
Une rangée de 72 px : la marque (icône de 34 px et nom), puis à droite Guide, Télécharger et
le sélecteur FR · EN (deux cases cerclées, la langue courante en plein). La page courante
est soulignée de 2 px. Sur l'accueil, l'en-tête est imprimé sur l'aplat de la couverture :
transparent, blanc, sans filet.

### Écran dessiné, éditeur, bibliothèque, essai
Les scènes sont des SVG en 1600 × 1000 (`fragments/symboles.html`) : une barre des menus
avec son horloge, un navigateur ouvert sur un ticket, une roue qui tourne. L'éditeur et la
bibliothèque dessinés reprennent la barre d'outils, les couleurs et les états de
l'application (outil actif en `#0068d6`, groupe en `#e8e8eb`). La surface de l'essai est le
même écran figé, encadré d'encre (2,5 px, rayon 16 px), avec une barre d'outils réelle :
Zone, Flèche, Rectangle, Surligneur, Masque, trois couleurs, Annuler, Recommencer. Le masque
y est une vraie mosaïque par filtre SVG, sur une grille de 20 unités, comme celui de la
chaîne. Chaque capture montrée porte sa provenance : application, fenêtre, date, nom de
fichier daté ; la capture faite par la chaîne prend l'heure du gel et la donne au rail et à
l'arborescence.

### Le mouvement
**Grammaire.** Les étapes claquent d'un cran, dépassent et se posent. Deux courbes :
`ressort` (`cubic-bezier(0.34, 1.45, 0.5, 1)`, qui dépasse) pour ce qui arrive, `sortie`
(`cubic-bezier(0.23, 1, 0.32, 1)`) pour les transitions d'état. Durées employées : 90 ms
(appui d'une touche, bouton Copier de l'éditeur), 120 ms (appui d'un bouton, retrait d'une
fenêtre dessinée), 140 à 160 ms (survols, couleurs, nom de l'index), 180 ms à l'aller et
140 ms au retour pour le geste des icônes, 200 ms (index de marge), 220 ms (cran d'étape),
340 ms (arrivée d'une fenêtre dessinée, en ressort).

**Comment le site se sert de ScrollCraft.** Le moteur est vendu tel quel sous
`actifs/vendor/scrollcraft/`. Le site redéfinit ses jetons sur `:root` (`--sc-canvas`,
`--sc-surface`, `--sc-ink`, `--sc-ink-soft`, `--sc-accent`, `--sc-accent-ink`, les trois
familles `--sc-font-*`, `--sc-shadow-color`) et ne pose que ces attributs :
`data-sc-act` (`flow`, `pin`, `pan`), `data-sc-span`, `data-sc-stage`, `data-sc-parallax`,
`data-sc-reveal` et `data-sc-reveal-at`, `data-sc-pan`. Le reste de la chaîne est écrit dans
`site.js`.

- **Couverture, trois plans** : l'acte est en `flow` ; le bureau dessiné se déplace en
  parallaxe (`data-sc-parallax="2.4"`), la flèche jaune en sens contraire (`-2`), le titre,
  le cadre et la vignette restent au plan du texte. Le moteur traduit un taux en
  `taux × (p - 0,5) × 100` px sur la course de l'acte.
- **Avant** : le calque « après » balaie le dessin « avant » de gauche à droite
  (`data-sc-reveal="left"`, entre 0,3 et 0,58 de l'acte).
- **Silence** : pas un acte du moteur. Les touches s'enfoncent une fois (4 px, rebord
  ramené à 3 px, 90 ms) quand elles passent au milieu de l'écran, puis remontent à 260 ms.
- **La chaîne, épinglée** : `data-sc-act="pin"`, `data-sc-span="5.6"`. Le moteur tient la
  scène collante ; `site.js` calcule lui-même l'avancement `p` et rend tout en fonction de
  `p`, si bien que remonter la page rejoue la chaîne à l'envers, à l'image près. Étapes aux
  bornes 0 ; 0,2 ; 0,38 ; 0,56 ; 0,8.
  - **Le gel net** (de 0,1 à 0,37) : le pointeur va au raccourci, puis tout s'arrête d'un
    coup, sans fondu : l'horloge de la barre des menus, qui marquait les secondes, se fige
    sur l'heure du gel ; la roue s'arrête ; le voile (`rgb(10 18 32 / 0.5)`) tombe.
    L'horloge repart quand la zone est prise (0,37). L'instant de la capture est pris dès
    que le défilement passe 0,1, même s'il saute le gel (lien de la marge, défilement
    rapide) : il nomme le fichier dans l'éditeur, dans la première carte du rail et dans
    l'arborescence, et date la vignette.
  - **La zone** (de 0,14 à 0,34) : tracée du coin haut gauche au coin bas droit, cadre
    blanc et ombre, réticule, cote qui suit.
  - **La loupe** : un disque de 78 unités, bord blanc, qui grossit quatre fois la scène sous
    le pointeur à travers un filtre de pixels, avec la grille des pixels et le pixel visé
    cerclé de rouge. Elle suit le glissé et ne paraît que pendant le tracé.
  - **La vignette, l'éditeur, la bibliothèque** : chacun arrive en ressort (340 ms) et
    repart en 120 ms. Dans l'éditeur, un outil par lettre : surligneur, rectangle, flèche,
    masque, texte, puis Copier s'enfonce.
  - **Le cran** : l'étape courante entre par un cran de 14 px en 220 ms (`ressort`), sans
    fondu ; l'étape qui sort coupe net.
- **L'essai** : aucune animation de défilement ; une surface vivante, au pointeur et au
  clavier.
- **Les fichiers, en travers** : `data-sc-act="pan"`, `data-sc-span="2.6"` ; le rail des
  captures et l'arborescence défilent latéralement (`data-sc-pan="0.35"`).
- **Les icônes** : au survol ou au focus de leur bouton, de leur ligne ou de leur avis, les
  icônes font le geste de leur outil (180 ms à l'aller, 140 ms au retour).

**Sous `prefers-reduced-motion`.**
- La couverture ne bouge plus : la parallaxe est annulée par le moteur.
- Les deux dessins d'« Avant » se suivent, l'avant puis l'après, au lieu de se recouvrir.
  Le recouvrement attend la classe `sc-ready` que le moteur pose sur `<html>` : sans script,
  les dessins se suivent aussi.
- Les touches du silence ne s'enfoncent pas.
- La chaîne n'est pas épinglée (le script retire `data-sc-act`) : les cinq étapes se lisent
  à la suite, l'écran reste collant à 24 px à son état final (l'éditeur, annotations
  posées) ; le gel, le pointeur, la vignette et la bibliothèque ne sont pas montrés ; la roue
  ne tourne pas. C'est aussi l'état sans script. La provenance porte l'heure du chargement.
- Le rail des fichiers ne défile pas en travers : le script retire l'acte et le rail se pose
  en grille (`minmax(min(100%, 240px), 1fr)`), toutes les captures visibles.
- Les icônes passent directement à leur état ; les boutons, les pastilles de l'index et les
  outils de l'essai n'ont plus de transition.
- L'essai reste entier.

### Named Rules
**La règle du cran.** Ce qui arrive claque, dépasse et se pose. Ce qui part coupe net. Pas
de fondu enchaîné entre deux étapes, pas de glissement long.

**La règle du réversible.** Tout ce qui est joué au défilement est une fonction de la
position. Remonter défait, image par image.

## Do's and Don'ts

### Do:
- **Do** donner à chaque étape un numéro, et faire de ce numéro son adresse (une ancre).
- **Do** poser le bleu en aplat plein sur une région entière, ou ne pas le poser.
- **Do** coter en pixels réels ce qui se présente comme une sélection.
- **Do** montrer les touches de la plateforme du visiteur, et les deux sans script.
- **Do** donner sa provenance (application, fenêtre, date, nom de fichier) à chaque capture
  montrée.
- **Do** dire l'état réel : ce qui n'est pas fait va dans « À l'essai » ou « Prévu ».
- **Do** poser les styles calculés par le script par CSSOM (`style.setProperty`) ou par
  attribut SVG, jamais par un attribut `style`.
- **Do** donner à chaque animation son équivalent sous `prefers-reduced-motion` et sans
  script : le contenu est complet sans mouvement.

### Don't:
- **Don't** écrire de style ni de script en ligne. La CSP du site
  (`default-src 'self'; img-src 'self' data:; base-uri 'self'; form-action 'none'; frame-ancestors 'none'`,
  la même dans `servir.mjs` et dans le Caddy) n'autorise ni `<style>`, ni attribut `style`,
  ni `<script>` en ligne, ni gestionnaire `on…`. Les attributs de présentation SVG (`fill`,
  `stroke`) restent permis.
- **Don't** écrire de tiret cadratin, ni dans les gabarits, ni dans les fichiers de langue,
  ni dans la feuille ou le script.
- **Don't** inventer de raccourci sur la rangée des chiffres : les claviers d'Yves sont
  AZERTY, où les chiffres demandent `⇧`. Les raccourcis propres au site et à l'éditeur sont
  des lettres (F, R, S, M dans l'essai ; V, F, L, R, E, C, S, T, M dans l'éditeur), Échap,
  Entrée et ⌘/Ctrl Z. `⇧ ⌘ 4` n'est pas une invention du site : c'est le raccourci du
  système que l'application reprend, et il est montré tel quel.
- **Don't** promettre une fonction absente. Texte reconnu, épingles, préréglages, capture
  de l'écran entier et le reste sont « Prévu », nulle part ailleurs.
- **Don't** lier vers un exécutable. Aucun binaire n'est encore publié (ADR 0015) ; les boutons de
  Télécharger restent désactivés tant que `premiereVersion` n'est pas renseigné, et mènent
  alors à la page de la version sur GitLab, pas à un fichier.
- **Don't** poser de dégradé sur un aplat, de fond photographique, de vidéo pilotée par le
  défilement, de texte cinétique, de bouton aimanté, ni d'indication « faites défiler ».
- **Don't** mettre d'ombre sous une surface de papier ; l'ombre est aux objets d'écran.
- **Don't** repeindre les écrans dessinés aux couleurs du site, ni poser la palette de
  l'application sur le papier.
- **Don't** faire voler une touche à la page : le clavier de l'essai n'écoute que quand
  l'essai a le focus.

### Ce qui reste incertain
- **Le rouge.** Le contrat dit « rouge seulement pour jamais ». Le site livré tient cette
  règle sur son papier, mais le rouge est aussi la couleur d'annotation par défaut dans les
  écrans dessinés. La règle est écrite ici dans sa forme livrée (deux palettes), pas dans
  celle du contrat.
- **Le texte des écrans dessinés.** À 1440 px, les légendes de la bibliothèque dessinée
  tombent à 8,4 px, sous le plancher de 11 px que relève le détecteur. Elles sont dans une
  image (`role="img"`, avec sa description) et se lisent comme une texture d'écran ; le
  texte qui porte le sens est celui des étapes, à côté. Sur téléphone, la chaîne entière
  est une miniature : la grossir rognerait l'éditeur et la bibliothèque.
- **Le rendu.** Ce document est écrit depuis le code. Les vues qui l'ont confronté au rendu
  ont été prises sur l'aperçu local le 2026-11-19, à 1440 et 390 px et sous mouvement
  réduit, dans Chrome seulement. Safari et Firefox n'ont pas été regardés.
