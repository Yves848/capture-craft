# ADR 0021 — L'application prend l'allure de chaque système, egui gardé

- **Date** : 2026-11-19
- **Statut** : proposé, revu en partie par ADR 0058 (l'éditeur et la sélection) et ADR 0066 (toute l'application de nuit)
- **Portée** : l'apparence de l'application — `app/src/apparence.rs`, `app/src/natif.rs`,
  `app/src/composants.rs`, `app/src/plateforme.rs` — et tout contrôle qui s'y ajoutera.
  Revient sur une conséquence de l'[ADR 0008](0008-l-interface-s-ecrit-avec-egui.md), dont
  la décision ne change pas.

## Contexte

L'ADR 0008 a choisi egui en acceptant de renoncer à « l'allure d'une application du
système ». L'issue #16 demande l'inverse : un aspect vraiment natif quel que soit le système,
qui en reprenne les codes exacts. Le premier testeur l'avait dit dans l'issue #9 : l'interface
« sort de l'univers d'Apple » (A-17).

Jusque-là, l'application avait une seule allure, la même partout : un chrome gris de macOS,
un seul accent bleu, des mesures uniques (`DESIGN.md`, « L'établi silencieux »). egui dessine
tout lui-même. Il n'a aucun contrôle du système et ne lit ni la couleur d'accentuation, ni le
réglage de réduction des animations (A-14 : « egui ne le lit pas »).

Les trois systèmes visés ne se ressemblent pas :
- **macOS 26** a changé d'allure : boutons de barre en capsules de verre, contrôle segmenté
  pour l'outil en main, barre de titre fondue dans la barre d'outils. Les valeurs ont été
  relevées sur macOS 27, sur le Mac d'Yves, par des sondes AppKit : capsule `#fbfbfb` /
  `#1c1c1c`, outil en main `#cccccc` / `#464646`, barre de 52 points, boutons de la fenêtre
  de x = 19 à 79.
- **Windows 11** suit Fluent 2.
- **GNOME** suit libadwaita.

Chacun a aussi sa forme de dialogue (NSAlert, ContentDialog, AdwAlertDialog), et place
autrement l'action principale.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **egui gardé, une allure par système** : mesures et jetons relevés pour chacun, couleurs et réglages du système lus au lancement, une API du système seulement là où egui ne peut rien | Les codes de chaque système, son accent, son contraste augmenté, son mouvement réduit ; le cœur, l'éditeur et les tests ne bougent pas ; tout se voit sous Linux en imposant l'allure d'un autre système (`CAPTURE_CRAFT_SYSTEME`) | Trois jeux de mesures et six jeux de couleurs à tenir, et à relever de nouveau quand un système change d'allure ; une imitation, pas les contrôles du système | **retenue** |
| Une seule allure maison, soignée | Un seul jeu à tenir ; une identité propre, la même sur toutes les machines — l'option la plus économe, et celle qui était en place | Ne répond pas à l'issue #16 ni à la remarque de #9 : sur un Mac, l'outil continue de ne pas avoir l'air d'en venir | écartée : c'est précisément ce que l'issue refuse |
| Une interface native par système (AppKit, WinUI, GTK 4) | Les contrôles exacts sans les imiter, l'accessibilité du système | Trois interfaces à écrire et à tenir, et la logique de l'éditeur partagée par une couche de liaison : c'est ce que l'ADR 0008 a écarté, et rien n'a changé depuis | écartée, par l'ADR 0008 |
| Les matériaux du système sous egui : vibrancy de macOS, Mica ou Acrylic de Windows, derrière une fenêtre transparente | Le vrai verre de macOS 26, la vraie transparence de Windows 11 | Une fenêtre transparente sous le rendu d'egui, avec des défauts de composition possibles sur chaque système ; rien ne peut se juger sans regarder un vrai écran, ce que l'agent ne fait pas | écartée pour cette version : à reprendre après les essais, si l'allure dessinée ne suffit pas |

## Décision

L'application garde egui et prend l'allure du système sur lequel elle tourne. Chaque système
a ses mesures et ses couleurs relevées en clair et en sombre (`app/src/apparence.rs:131`,
`:162`, `:178`, `:210`). Les couleurs et réglages que le système expose remplacent les
relevés au lancement (`app/src/natif.rs:47`, `apparence.rs:580`) : l'accent, le contraste
augmenté et le mouvement réduit. Un appel au système ne sert que là où egui ne peut rien :
- la barre de titre fondue sous macOS (`app/src/plateforme.rs:85`) ;
- la barre de titre teintée sous Windows 11 (`plateforme.rs:147`) ;
- les coins de la vignette sous Windows 11 (`plateforme.rs:201`).

## Conséquences

- **Ce que ça coûte** :
  - Tout contrôle nouveau se dessine dans les trois formes, et toute couleur nouvelle entre
    dans les six jeux.
  - Le test de contraste (`apparence.rs:1148`) porte sur les six jeux. Il garde le plancher
    de 4,5:1, avec des exceptions nommées à 3:1 là où le système lui-même descend plus bas :
    le texte second de macOS clair et de GNOME, le texte sur l'accent sous macOS et GNOME,
    l'accent pressé sous Windows.
  - La règle d'un seul accent bleu (`DESIGN.md`) devient « l'accent du système ».
  - La barre fondue repose sur AppKit, par `objc2`, et sur la façon dont winit monte la
    fenêtre. Elle n'a été vue que par des tests et des sondes, jamais sur l'écran du Mac.
- **Ce que ça ferme** :
  - Une identité visuelle propre à Capture-Craft dans le chrome. Elle reste dans les icônes
    dessinées ([ADR 0009](0009-les-icones-de-l-interface-se-dessinent-dans-le-code-et-s-ani.md)).
  - Une interface identique d'une machine à l'autre : une capture d'écran de l'aide ne vaut
    plus que pour un système.
- **Ce qui la remettrait en cause** :
  - Des essais d'Yves où l'imitation sonne faux, au point de gêner davantage qu'une allure
    maison. On reviendrait alors à la deuxième option, ou on pèserait de nouveau la
    troisième.
  - Une nouvelle allure de macOS ou de Windows, qui rendrait les relevés caducs. Il faudrait
    les reprendre, pas changer de décision.

## Suites

- Les essais d'Yves sur le Mac et le PC : barre fondue, clics sous la barre d'outils,
  barre de titre teintée par DWM (`essai/A-ESSAYER.md`).
- Les matériaux du système (quatrième option), si les essais les demandent.
