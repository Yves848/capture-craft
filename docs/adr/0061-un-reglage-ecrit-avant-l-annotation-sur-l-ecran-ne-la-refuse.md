# ADR 0061 — Un réglage écrit avant l'annotation sur l'écran ne la refuse pas

- **Date** : 2026-12-19
- **Statut** : accepté
- **Portée** : la lecture de `apres_capture` dans une configuration d'avant la version 11, et la
  version dans laquelle `["vignette", "copier"]` s'écrit (`coeur/src/configuration.rs`). Amende
  l'[ADR 0060](0060-l-annotation-se-fait-sur-l-ecran-fige-et-la-capture-n-en-gar.md), qui gardait
  telle quelle toute liste écrite.

## Contexte

La 0.17.0 fait de l'annotation sur l'écran figé ce qui suit chaque capture, par défaut. Le défaut
ne s'écrit pas : qui n'avait rien réglé l'a eue aussitôt. Qui avait réglé quelque chose a gardé sa
liste.

Le demandeur de cette annotation (#83) était dans le second cas. Sa configuration, en version 7,
dit `["vignette", "copier"]`. Il a installé la 0.17.0, tracé une zone, et retrouvé la vignette puis
la fenêtre de l'éditeur : exactement ce qu'il avait refusé. Rien ne lui disait pourquoi (#86).

Or cette liste n'est pas un refus. Avant la 0.17.0, la vignette était le défaut : cocher « Copier
l'image » suffisait à écrire les deux. La vignette seule, elle, ne s'écrivait jamais.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **`["vignette", "copier"]`, lue avant la version 11, devient `["sur_l_ecran", "copier"]` ; choisie depuis, elle s'écrit en version 11** | Chacun voit le nouveau parcours, la copie reste. Le choix fait en connaissance de cause se garde | Qui tenait vraiment à la vignette la retrouve dans les réglages. Une version d'avant la 0.17.0 refuse ce réglage écrit depuis | **retenue** |
| Garder toute liste écrite, et proposer le changement une fois | Aucun réglage ne change sans accord | Une question de plus, au moment où l'on veut capturer ; et un état « déjà demandé » à garder dans la configuration | écartée : elle demande ce que la liste ne dit pas, au lieu de la lire pour ce qu'elle est |
| Remplacer la vignette dans toutes les listes d'avant la version 11 | Une règle plus simple à dire | « Vignette » seule n'a pu être écrite que par la 0.17.0, donc exprès ; avec « Ouvrir dans l'éditeur », on annoterait deux fois de suite | écartée : elle efface de vrais choix |
| Ne rien faire, et le dire dans les notes de version | Aucun code | La panne est silencieuse, et elle a trompé celui-là même qui demandait la fonction | écartée |

## Décision

**`["vignette", "copier"]` dans une configuration d'avant la version 11 se lit
`["sur_l_ecran", "copier"]` ; la même liste, choisie depuis, s'écrit en version 11 et se garde.**

Les autres listes, et celles des préréglages, se lisent telles qu'écrites : chacune dit un choix.

## Conséquences

- **Ce que ça coûte** :
  - Un même texte change de sens selon la version que déclare le fichier.
  - Qui a choisi la vignette et la copie dans la 0.17.0 même, avant cette correction, l'a écrit en
    version 6 à 10 : il devra les cocher à nouveau, une fois.
  - Le fichier n'est pas réécrit à la lecture : il garde l'ancienne liste jusqu'au prochain
    enregistrement des réglages, et chaque lecture refait le même passage.
- **Ce que ça ferme** : lire `apres_capture` sans regarder la version.
- **Ce qui la remettrait en cause** : un défaut qui change encore. Il faudrait alors écrire ce qui
  a été choisi, défaut compris, plutôt que d'interpréter une liste de plus.
