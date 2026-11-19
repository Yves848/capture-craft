# ADR 0004 — Un cœur sans dépendance système, et un seul rendu des annotations

- **Date** : 2026-11-18
- **Statut** : accepté
- **Portée** : tout le code de l'outil — le découpage en paquets, et tout ce qui dessine une
  annotation, à l'écran comme dans un fichier

## Contexte

L'[ADR 0002](0002-architecture.md) laisse ouverts six choix, dont les deux premiers : le
découpage, et « un seul rendu, dans le cœur ». Ils attendaient le prototype de l'issue #2 avec
les quatre autres. Or le prototype ne les éprouve pas : ses quatre questions portent sur la
capture, la sélection figée, le glisser-déposer et la saisie des accents
([`prototype/README.md`](https://gitlab.yg-devworks.com/yves/capture-craft/-/blob/16c26358178d30718bd11dec366801951f4ae2e3/prototype/README.md#les-quatre-questions)). Aucune réponse,
bonne ou mauvaise, ne change ce qu'il faut décider ici. L'issue #4 commence le code de
l'outil, et ce code doit savoir de quel côté de la frontière il vit.

Trois faits bornent la décision.

**La machine de développement est sous Linux.** Ni la capture de macOS, ni celle de
Windows n'y tournent. Ce qui ne dépend d'aucun système s'y vérifie en entier ; le reste
n'est que contrôlé en types. La [proposition](../proposition.md#le-principe-qui-tient-tout-le-reste)
en tire le principe : la frontière entre le cœur et le système est la frontière entre ce qui
est prouvé et ce qui est supposé.

**La première exigence est « le même outil partout »** — [spécification, § 5](../specification.md#5-exigences-qui-ne-se-négocient-pas).
Une annotation doit donner la même image sous macOS, sous Windows et dans un fichier exporté.

**Deux pannes silencieuses de la proposition tiennent au rendu** : une annotation affichée
d'une façon et exportée d'une autre, et un masque qui n'a pas, dans le fichier, l'effet qu'il
avait à l'écran ([pannes 1 et 2](../proposition.md#les-pannes-silencieuses-à-tenir-en-respect)).

## Options pesées

Le découpage n'a pas d'alternative sérieuse ici : un paquet unique mêlerait la capture de
macOS à ce qui se teste sous Linux, et c'est précisément ce que la machine de développement
ne permet pas de vérifier. La question disputée est celle du rendu.

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Le cœur dessine, sur processeur ; l'éditeur affiche ce dessin** | Un seul code dessine une annotation : ce que l'éditeur montre est ce que le fichier contient, par construction. Se teste au pixel près sous Linux, sans carte graphique. Indépendant de la boîte à outils, qui reste à choisir | Lent pour un éditeur : il faut redessiner seulement ce qui change (voir *Conséquences*). L'éditeur ne peut pas dessiner lui-même ce qui est déjà annoté | **retenue** |
| La boîte à outils dessine à l'écran, l'export redessine dans le cœur | L'usage naturel d'egui : un dessin sur carte graphique, fluide quelle que soit la taille de l'image, sans transférer de pixels à chaque mouvement | Deux codes dessinent la même annotation. Ils divergent d'un pixel, puis d'une épaisseur de trait, puis d'une pointe de flèche, et aucun test ne compare un écran à un fichier : l'utilisateur annote une image et en exporte une autre | écartée : la panne qu'elle crée est silencieuse et permanente |
| La boîte à outils dessine aussi l'export, hors écran, sur carte graphique | Un seul rendu, et rapide | Le résultat dépend de la carte et de son pilote — lissage, arrondis — : « le même outil partout » cesserait d'être vérifiable. Rien de ce rendu ne se teste sur la machine de développement, qui n'a pas de carte utilisable par les tests. Et le cœur dépendrait d'une boîte à outils que l'ADR 0002 n'a pas encore choisie | écartée : le rendu passerait du côté de ce qui est supposé |

La deuxième option était la tentante : c'est ce que fait tout éditeur écrit avec une boîte à
outils graphique, et c'est celle qui donne l'éditeur le plus fluide pour le moindre effort.
Elle est écartée parce que le prix de sa divergence ne se paie pas chez nous mais dans un
document partagé, sans que personne ne le voie.

Le moteur de dessin du cœur est `tiny-skia` 0.12, celui de la sonde de la proposition
(BSD-3-Clause, Rust pur). Aucun autre moteur n'a été pesé : le changer ne toucherait que
[`coeur/src/rendu.rs`](../../coeur/src/rendu.rs), ce n'est pas l'objet de cette décision.

## Décision

Le code de l'outil se découpe en paquets d'un espace de travail Cargo, et le paquet
`ccraft-coeur` ne dépend d'aucun système : ni fenêtre, ni presse-papiers, ni capture, ni
boîte à outils graphique. Il porte le seul dessin des annotations qui existe — la fonction
`aplatir` —, et tout ce qui affiche ou exporte une annotation passe par lui.

## Conséquences

- **Ce que ça coûte** : le rendu sur processeur est lent pour un éditeur. Mesuré le
  2026-11-18 sur le P720 (Xeon Gold 6154, compilation optimisée), pour cinq annotations
  dont un masque en mosaïque : environ 28 ms de dessin et de conversions pour une image de
  1920 × 1080, 78 ms pour 3024 × 1964, 165 ms pour 5120 × 2880 — à quoi `aplatir` ajoute le
  décodage du PNG et le calcul de l'empreinte, 63, 184 et 448 ms en tout. Un éditeur qui
  redessinerait toute l'image à chaque mouvement de souris serait inutilisable sur un
  grand écran. **L'éditeur devra redessiner seulement la partie visible, à l'échelle
  affichée, et seulement ce qui a changé** : le cœur devra l'offrir, ce qu'il ne fait pas
  aujourd'hui.
- **Ce que ça ferme** : l'éditeur ne dessine jamais une annotation lui-même, pas même
  « juste pour l'aperçu pendant le tracé » — c'est par cette porte que la deuxième option
  reviendrait. Il ne dessine que ce qui n'est pas dans le document : poignées, cadre de
  sélection, curseur.
- **Ce qui la remettrait en cause** : si le rendu partiel ne suffit pas à rendre l'éditeur
  fluide sur les machines d'Yves. Il faudrait alors un rendu sur carte graphique, et un
  moyen de prouver qu'il donne les mêmes pixels que le cœur. Et si l'ADR 0002 retient une
  interface web plutôt qu'egui : le cœur se compile pour WebAssembly — contrôlé pour
  `wasm32-wasip2` le 2026-11-18 —, il faudrait alors y faire passer ses images.
- **Ce qui la garde** : `scripts/verifier.sh` refuse toute liaison à un système dans l'arbre
  des dépendances de `ccraft-coeur`, pour toutes les cibles — paquets `-sys`, `windows`,
  `objc2`, `x11rb`, `wayland`, `winit`, `egui`, `wgpu`… Vu échouer en y ajoutant `arboard`.

## Suites

- L'ADR 0002 n'a plus à trancher ses points 1 et 2.
- Le rendu partiel — une zone, une échelle — entre dans le cœur avec l'éditeur.
