# ADR 0056 — L'éditeur, la bibliothèque et les réglages se capturent comme toute fenêtre

- **Date** : 2026-12-18
- **Statut** : proposé
- **Portée** : ce que la capture prend de nos propres fenêtres — `app/src/capture/`
  (`nos_fenetres.rs`, `macos.rs`, `windows.rs`) ; complète
  l'[ADR 0010](0010-la-capture-se-fait-dans-l-application-par-screencapturekit-e.md).

## Contexte

L'issue #78 demande de pouvoir capturer Capture-Craft lui-même. Elle proposait d'abord sa
propre capture de fenêtre. Elle a été livrée une première fois par un script extérieur, qui
ne sert qu'au dépôt et ne montre que l'allure de Linux : Yves demandait une fonction de
l'application.

Ce qui l'empêchait n'était pas une limite des systèmes, mais un choix de l'ADR 0010, différent
de l'un à l'autre :

- **sous macOS**, toute l'application était exclue de l'image. L'éditeur ouvert disparaissait
  de la capture, qui montrait ce qu'il recouvrait ;
- **sous Windows**, l'éditeur était dans l'image, mais absent de la liste des fenêtres : le
  mode fenêtre prenait celle de derrière, et la provenance était la sienne.

L'exclusion servait à une chose : que la vignette d'une capture n'entre pas dans la suivante.
Or la chaîne cache déjà l'accueil, les vignettes et les épingles avant de figer les écrans.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Nos fenêtres de travail se capturent toujours ; ce qui sert à capturer, jamais** | La spécification tenue (§ 3 : « ce qui était affiché »), la même chose sur les deux systèmes, dans tous les modes, sans rien à régler | Sur le Mac, un éditeur resté ouvert devant ce qu'on veut capturer est maintenant dans l'image : il faut l'écarter, comme toute autre fenêtre | **retenue** |
| Un réglage « capturer les fenêtres de Capture-Craft », éteint par défaut | La plus tentante : rien ne change pour qui ne demande rien | Une fonction qu'on ne trouve pas, une version de plus de la configuration, et Windows et macOS toujours différents quand il est éteint | écartée : elle garde le défaut et lui ajoute un bouton |
| Une commande à part, « Capturer cette fenêtre », dans l'éditeur, la bibliothèque et les réglages | Un geste visible | Un second chemin de capture, trois boutons, et le raccourci habituel qui continue d'ignorer l'application | écartée |

## Décision

**L'éditeur, la bibliothèque et les réglages se capturent comme les fenêtres de n'importe
quelle application** : dans une zone, en mode fenêtre, dans l'écran entier, et ils font la
provenance. **L'accueil, les vignettes, les épingles et les fenêtres de sélection n'entrent
dans aucune capture.**

- Elles se distinguent par leur titre, que `nos_fenetres.rs` compose et reconnaît. On reconnaît
  **celles qui n'entrent pas**, et non les autres : sous macOS, l'éditeur porte le nom de son
  document, et une liste des titres admis l'aurait fait disparaître sans rien dire.
- Sous macOS, l'application reste exclue du filtre, et ses fenêtres de travail en sont
  exceptées. L'icône de la barre des menus, au-dessus du niveau ordinaire, reste donc exclue.

## Conséquences

- **Ce que ça coûte** : le changement d'habitude dit plus haut, sur le Mac. Et un titre qui
  décide : une nouvelle fenêtre éphémère doit prendre son titre dans `Ephemere`, sans quoi elle
  entrerait dans les captures — ce qui se verrait.
- **Ce que ça ne fait pas** : capturer l'accueil ou une vignette. Les cacher est ce qui permet
  de capturer ce qu'ils recouvrent. La capture reste factice sous Linux, et les images du dépôt
  se refont toujours par `scripts/captures/`.
- **Ce qui la remettrait en cause** : un éditeur qui gêne souvent les captures sur le Mac. Le
  réglage écarté reviendrait alors, allumé par défaut.
