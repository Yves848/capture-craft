# ADR 0010 — La capture se fait dans l'application, par ScreenCaptureKit et Windows Graphics Capture

- **Date** : 2026-11-19
- **Statut** : accepté, complété par ADR 0056 (nos propres fenêtres)
- **Portée** : la capture d'écran, sur les trois systèmes — `app/src/capture/` et ce qui
  l'appelle ; tranche le point 4 de l'[ADR 0002](0002-architecture.md).

## Contexte

L'ADR 0002 remettait le chemin de capture sous macOS « après le prototype ». Le prototype
de l'issue #2 a été écrit et contrôlé sous Linux, où aucune capture n'existe ; son propre
bilan le dit : « La capture sous macOS et sous Windows — **jamais exécutée** »
([`prototype/README.md`, au dernier commit qui le porte](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/16c26358178d30718bd11dec366801951f4ae2e3/prototype/README.md#ce-qui-est-déjà-su-et-ce-qui-ne-lest-pas)).
Ses essais sur le Mac et le PC d'Yves n'ont pas eu lieu.

Le 2026-11-19, dans l'issue #8, Yves décide que la capture entre dans l'application, par les
chemins que recommandait la [proposition](../proposition.md#2-la-capture), et que le
prototype est retiré une fois la capture en place : ses questions seront jugées par les
essais de l'application, sur le code qui sera livré.

Ce qui bornait le choix :

- **sous macOS, l'autorisation d'enregistrer l'écran se donne à une application**, pas à un
  exécutable nu — depuis macOS 26.1, ces derniers n'apparaissent même plus dans les
  réglages (proposition, § 5). La capture vit donc dans l'application qui demande cette
  autorisation en son nom ; la ligne de commande devra la lui demander ;
- **la seule bibliothèque multiplateforme répandue, `xcap`**, capture sous macOS par une
  interface qu'Apple a déclarée obsolète dans macOS 15, et qu'un fil du forum développeurs
  d'Apple dit rendre une image grise sur macOS 27 — le système du Mac d'Yves ;
- **Windows 11 seulement** (spécification, § 2) : un seul chemin, Windows Graphics Capture,
  dont la bordure jaune se retire ;
- **`scripts/verifier.sh` contrôle en types, depuis Linux, le code macOS et Windows** : c'est
  la seule garde de ce code tant qu'il ne tourne que chez Yves. Une liaison qui exige Xcode
  pour se compiler la ferait tomber.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| ScreenCaptureKit (`SCScreenshotManager`) par les liaisons brutes `objc2-screen-capture-kit`, Windows Graphics Capture par `windows-capture`, derrière un contrat à nous (`Capteur`) | Les interfaces que chaque système recommande aujourd'hui ; tout se contrôle en types depuis Linux ; un capteur factice prend leur place dans les tests | Du code `unsafe` écrit contre les en-têtes d'Apple, qui n'a jamais tourné avant les essais d'Yves ; macOS 14 au minimum | **retenue** |
| `xcap`, une seule dépendance pour les deux systèmes | Une interface commune déjà écrite et maintenue ; moins de code à nous | Sous macOS, l'interface obsolète : image grise sans erreur sur le système d'Yves — exactement la panne que la spécification interdit (§ 5, exigences 4 et 5) | écartée : une panne silencieuse achetée pour une économie de code |
| La caisse `screencapturekit`, qui enveloppe ScreenCaptureKit en Swift | Une interface Rust confortable, sans `unsafe` à écrire | Exige Xcode et Swift pour se compiler : le code macOS ne se contrôle plus depuis Linux, et perd sa seule garde avant les essais | écartée |
| Garder le prototype et attendre ses essais (#2) avant de décider | La décision prise sur des mesures plutôt que sur des lectures | Les essais auraient jugé du code jetable, à réécrire ensuite dans l'application — et les mêmes questions se seraient reposées sur ce second code | écartée par Yves le 2026-11-19 |

La quatrième option était le plan de l'ADR 0002, et elle était tentante pour une raison
juste : décider sur une mesure. Elle a été écartée parce que la mesure portait sur le
mauvais objet. Les questions du prototype — densités mêlées, capture du système,
glisser-déposer — se posent à l'identique dans l'application, et s'y jugent sur le code qui
sera livré.

## Décision

La capture d'écran se fait dans l'application `capture-craft`, derrière le contrat
`Capteur` d'`app/src/capture/` : ScreenCaptureKit (`SCScreenshotManager`, par
`objc2-screen-capture-kit`) sous macOS, Windows Graphics Capture (par `windows-capture`)
sous Windows 11, une capture factice — deux écrans inventés de densités différentes — sous
Linux et dans les tests. Le prototype de l'issue #2 est retiré.

## Conséquences

- **Ce que ça coûte** : le code de capture de macOS et de Windows se contrôle en types et
  n'a jamais tourné ; seuls les essais d'Yves dans l'issue #8 le jugent. Ce qui peut se
  tester sans le système l'est, et chaque garde a été vue échouer : géométrie des
  densités, conversion du HDR, refus d'une capture sans autorisation, refus d'images
  unies. La garde du gamut large — demander du sRGB à ScreenCaptureKit
  (`app/src/capture/macos.rs`) — n'est qu'une ligne de code macOS, sans test : elle ne se
  voit que sur un écran P3.
- **macOS 14 au minimum**, à cause de `SCScreenshotManager` ; l'application le déclare
  (`LSMinimumSystemVersion`). Descendre à macOS 12.3 demanderait de capturer par un flux
  `SCStream` d'une seule image.
- **Sous Windows, rien n'exclut nos propres fenêtres de la capture** : la fenêtre principale
  se cache, et la capture attend 250 ms qu'elle ait disparu (`DISPARITION`,
  `app/src/chaine.rs`). Un compositeur plus lent la laisserait dans l'image — une faiblesse
  connue, qui se voit au lieu de se taire.
- **Ce que ça ferme** : la ligne de commande ne capture pas elle-même ; elle devra le
  demander à l'application lancée.
- **La quatrième question du prototype reste ouverte** : la saisie des accents par touches
  mortes dans un champ egui, sur AZERTY, concerne l'éditeur, que l'issue #8 n'éprouve pas.
- **Ce qui la remettrait en cause** : une capture que ScreenCaptureKit refuserait sur le Mac
  d'Yves sans remède ; la disparition de `SCScreenshotManager` ; un rendu du HDR faux sous
  Windows malgré la conversion au blanc SDR.
