# ADR 0066 — Toute l'application est de nuit, et egui dessine ses fenêtres sous les trois systèmes

- **Date** : 2026-12-20
- **Statut** : accepté, amendé par ADR 0067 (la tête de l'éditeur, l'accueil)
- **Portée** : toutes les fenêtres de l'application : la bibliothèque, les réglages, l'accueil,
  l'éditeur et ses tiroirs, la vignette, les dialogues (`app/src/apparence.rs`,
  `app/src/natif.rs`, `app/src/chrome.rs`, `app/src/appkit.rs`).
  Amende l'[ADR 0021](0021-l-application-prend-l-allure-de-chaque-systeme-egui-garde.md) (les
  couleurs de chaque système, les deux thèmes),
  l'[ADR 0024](0024-sous-macos-le-chrome-est-fait-de-controles-appkit-egui-garde.md) (la
  bibliothèque et l'accueil en contrôles AppKit) et
  l'[ADR 0065](0065-les-controles-flottants-sont-un-panneau-de-nuit-a-tuiles-te.md) (la nuit
  réservée aux contrôles flottants).

## Contexte

L'issue #87 demandait que « le look de toute l'application » s'inspire de RelyoHub. L'ADR 0065 l'a
fait pour les contrôles flottants. Le reste est l'issue #89 : la bibliothèque et l'accueil sont
encore faits de contrôles AppKit sous macOS, les réglages sont une longue page à faire défiler, et
l'éditeur mêle un panneau de nuit et un tiroir au thème du système.

Trois maquettes à taille réelle ont été posées dans l'issue avant tout code. Yves a répondu, le
2026-12-20 : « A : tout de nuit, et le fond et le tiroir de l'éditeur suivent ».

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **A : tout de nuit, quel que soit le thème du système** | La plus proche de RelyoHub. Une seule palette, celle du panneau flottant ; l'éditeur n'a plus deux teintes | Une application sombre sur un bureau clair | **retenue** |
| B : le fond suit le système, des panneaux de nuit flottent dessus | Rien à changer dans l'éditeur | De grandes surfaces presque noires sur une fenêtre blanche, le contraste le plus fort des trois | écartée |
| C : la forme de RelyoHub, qui suit le thème | Respecte un thème clair, ce que l'ADR 0021 voulait | Deux palettes à tenir, et un panneau de nuit dans un éditeur clair | écartée |

Sous macOS, restait à savoir **qui dessine** la bibliothèque et l'accueil. Teinter les contrôles
d'AppKit était tentant : on gardait son champ de recherche et son menu de débordement. Mais une
`NSToolbar` ne donne ni la tuile teintée, ni la hauteur de la tête (62 points, 54 sous macOS), ni une image en couleurs à la
place d'un symbole : on aurait tenu deux réalisations pour obtenir deux allures. Le reproche de
l'ADR 0024, une imitation de macOS qui sonne faux, ne s'applique plus : ces fenêtres n'imitent rien.

## Décision

**Toutes les fenêtres de l'application sont de nuit, sous les trois systèmes et quel que soit leur
thème, et c'est egui qui les dessine.**

- `Jetons::NUIT` est la seule palette. Les six jeux relevés des systèmes disparaissent, et
  `CAPTURE_CRAFT_THEME` avec eux.
- Les barres de titre que le système garde (l'éditeur, les fenêtres de Windows et de GNOME) lui sont
  demandées sombres.
- Sous macOS, la bibliothèque, les réglages et l'accueil passent sous leur barre de titre : les
  boutons de la fenêtre se tiennent dans la tête de nuit. La barre d'outils et le panneau d'AppKit
  s'en vont, les SF Symbols aussi. Reste une `NSToolbar` vide et invisible : c'est elle qui donne à
  la barre de titre la hauteur où ces boutons se centrent.
- Les réglages se rangent en dix rubriques, une par page.
- L'accueil présente ses trois actions en lignes ; ce qui ne va pas s'y lit toujours.

Ce qui reste au système :

- sa police, ses tailles de texte, la forme de ses dialogues et l'ordre de leurs boutons ;
- l'alerte (`NSAlert`), le choix d'un fichier, les menus de l'icône, d'une épingle et de la vignette ;
- la réduction des animations ;
- l'accent, sur ce qu'on capture ou annote, jamais sur un contrôle : la zone et ses poignées, la
  fenêtre visée, l'annotation choisie (ADR 0065).

## Conséquences

- **Ce que ça coûte** :
  - Qui travaille sous un thème clair a une application sombre, sans réglage pour en changer.
  - Sous macOS, la bibliothèque perd le menu de débordement de `NSToolbar` et le champ de recherche
    du système : la largeur minimale de la fenêtre doit garantir que tout tient.
  - « Augmenter le contraste », que macOS appliquait à ses propres couleurs, ne change plus rien.
    La nuit tient 4,5:1 sur tout texte, sauf le blanc sur le bleu plein, en gras, qui descend à
    3,3:1 en haut du dégradé ; un test garde 3:1.
  - Les contrôles d'AppKit montraient lequel a le clavier. Les nôtres le montrent par un contour
    bleu, posé d'un seul endroit sur toutes les fenêtres, quand on avance avec Tab.
  - Les images du site montrent l'ancienne allure jusqu'à la prochaine version publiée.
- **Ce que ça ferme** : suivre le thème du système. Y revenir demanderait une seconde palette, et
  une seconde image pour chaque icône en volume.
- **Ce qui la remettrait en cause** : un essai où la nuit fatigue sur un bureau clair ou en plein
  jour. On pèserait alors la maquette C.
