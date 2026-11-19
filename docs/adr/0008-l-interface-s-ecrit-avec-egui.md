# ADR 0008 — L'interface s'écrit avec egui, sans attendre les essais du prototype

- **Date** : 2026-11-18
- **Statut** : accepté
- **Portée** : la boîte à outils graphique de l'application — l'éditeur d'abord, puis la
  sélection, la vignette, les épingles et la bibliothèque. Tranche le point 3 de
  l'[ADR 0002](0002-architecture.md), avant les essais qui devaient l'éprouver.

## Contexte

L'ADR 0002 remettait le choix de la boîte à outils graphique après le prototype de l'issue #2.
Le prototype est écrit, et contrôlé sous Linux ; ses essais sur le Mac et le PC d'Yves n'ont
pas eu lieu. En attendant, tout ce qui a été livré est invisible pour qui veut se servir de
l'outil : le cœur, la ligne de commande `ccraft`, le prototype — qui n'annote rien. Devant
la version testable de la demande de fusion !9, Yves, le 2026-11-18 : « il n'y a aucun
éditeur, c'est toujours la même app jetable ». Une version testable à chaque demande de
fusion (AGENTS.md) ne donne rien à juger tant qu'aucun écran n'existe.

Les quatre questions du prototype ([`prototype/README.md`](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/16c26358178d30718bd11dec366801951f4ae2e3/prototype/README.md))
touchent peu l'éditeur :

| Question du prototype | L'éditeur en dépend-il ? |
|---|---|
| 1. La sélection sur des écrans figés | non — c'est la sélection |
| 2. La capture par ScreenCaptureKit et Windows Graphics Capture | non — l'éditeur ouvre une image |
| 3. Le glisser-déposer d'une vignette vers une autre application | non — c'est la vignette |
| 4. La saisie des accents par touches mortes dans un champ egui | **oui** — l'outil texte |

Ce qu'on sait d'egui sur les machines visées, mesuré le 2026-11-18 : le prototype, en egui
et eframe 0.37, se compile sur un Mac Apple Silicon sous macOS 27, et ses 22 tests y passent.
Rien de son interface n'y a encore été lancé.

La [proposition](../proposition.md#1-la-boîte-à-outils-graphique) a pesé les boîtes à outils
— egui, Tauri, GPUI, Slint et Iced, une interface native par système — et recommandé egui.
Cet ADR ne refait pas cette pesée ; il décide de ne plus attendre pour la suivre.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Écrire l'éditeur sous egui maintenant** | Un écran dont Yves se sert dès la prochaine livraison ; l'outil texte éprouve la question 4 en usage réel, pas dans un champ d'essai ; le cœur, le format et la ligne de commande ne sont pas touchés | Si les essais condamnent egui, la couche fenêtres de l'éditeur est à réécrire | **retenue** |
| Attendre les essais de #2 | Une décision éprouvée avant la première ligne d'interface | Rien d'utilisable avant que les essais aient lieu, et chaque livraison d'ici là est de nouveau invisible — c'est ce qui a produit la situation présente | écartée — c'est l'option prudente, et elle était tenable tant qu'il restait du cœur utile à écrire sans écran |
| Tauri, pour sa saisie de texte | La meilleure saisie de texte, accents compris | Deux rendus des annotations, ou le cœur en WebAssembly — ce que l'[ADR 0004](0004-un-coeur-sans-dependance-systeme-et-un-seul-rendu.md) refuse ; trois moteurs web à contenter | écartée, pour les raisons de la proposition, que rien n'a changées |

## Décision

L'interface de Capture-Craft s'écrit avec egui et eframe, et l'éditeur s'écrit dès
maintenant, sans attendre les essais du prototype ; son code vit dans un paquet à part,
`app/`, qui ne dessine aucune annotation : il affiche l'image que rend le cœur.

## Conséquences

- **Ce que ça coûte** : un pari sur egui avant son essai. Pour borner ce qu'il ferait
  perdre, la logique de l'éditeur — outils, gestes, sélection, historique — s'écrit en Rust
  sans egui, et se teste sans fenêtre ; seule la couche qui lit la souris et affiche
  dépend d'egui.
- **Ce que ça coûte aussi** : l'application lie les frameworks d'Apple. Sa version macOS ne
  se construit plus sur la machine de développement, par croisement ; elle se construit sur
  un Mac (A-12 d'`AMELIORATIONS.md`).
- **Ce que ça ferme** : l'allure d'une application du système, et une accessibilité
  complète — les coûts d'egui que nomme la proposition.
- **Ce qui la remettrait en cause** : les deux conditions de la proposition — le
  glisser-déposer depuis la vignette, ou la saisie des accents par touches mortes,
  inutilisables sous egui. La seconde, l'éditeur la rencontre le premier.

## Suites

- L'éditeur : issue #6.
- Les essais du prototype restent dus (#2) : ils jugent la capture, la sélection et le
  glisser-déposer, que l'éditeur n'éprouve pas.
