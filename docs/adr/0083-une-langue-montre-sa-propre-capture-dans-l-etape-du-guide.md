# ADR 0083 — Une langue montre sa propre capture dans l'étape du guide

- **Date** : 2026-12-25
- **Statut** : proposé
- **Portée** : le format `capture-craft/guide`, qui passe en version 3 pour les guides qui s'en
  servent (critère 119.6, suivi #303). Complète l'[ADR 0072](0072-illustrations.md).

## Contexte

Une étape traduite dont l'image dit encore « Factures » n'aide pas un lecteur allemand. Le
critère 119.6 demande une image par langue quand la mise en page change.

La version 2 du guide n'offrait qu'un renvoi : la traduction désignait l'image d'une autre étape.
Pour donner à l'allemand sa capture, l'auteur devait donc ajouter une étape, que toutes les autres
langues affichaient aussi. L'essai à l'écran l'a montré : l'étape de trop se numérote, se traduit
et s'exporte.

`Guide::lire` refuse les champs inconnus. Tout champ ajouté rend donc le guide illisible à une
version antérieure, quel que soit le numéro écrit.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| L'image dans la traduction, `traductions.<code>.ecran`, avec ses fichiers dans `e1/de/` | Une étape reste une étape ; la capture d'une langue suit son accord et ses masques | Une version 3 du format, et un étage de plus dans le dossier de l'étape | **retenue** |
| Une étape réservée à des langues, que les autres sautent | Aucun nouveau dossier ; l'image s'annote et s'actualise comme les autres | La numérotation, les choix et les renvois dépendent de la langue lue. Un oubli laisse un trou que rien ne signale | écartée |
| Un guide par langue | Aucun changement de format | Les parcours divergent dès la première correction, et plus rien ne dit qu'une traduction est périmée | écartée |

L'étape réservée était la voie tentante : elle réemployait tout. Elle est écartée pour sa panne,
muette, dans ce que lit le destinataire.

## Décision

**La capture propre à une langue appartient à sa traduction, et l'emporte sur l'image de l'étape.**
Ses fichiers sont ceux d'une étape : original, document et rendu, dans le sous-dossier qui porte le
code de la langue. Ce code vient d'une liste fermée, jamais d'une saisie.

Elle obéit aux mêmes règles : ses masques se vérifient à part, et changer d'image périme l'accord
de cette langue seulement.

**La version 3 ne s'écrit que si une langue s'en sert.** Les autres guides restent en version 2.
Un guide en version 2 qui porterait ce champ est refusé.

## Conséquences

- **Ce que ça coûte** : une application plus ancienne refuse un guide en version 3, en entier, même
  pour les langues sans image propre. Elle le dit, et ne montre pas la mauvaise image.
- **Cette image vit à part.** « Actualiser », « Annoter » et « Simplifier la série » ne la touchent
  pas. Quand l'écran change, l'auteur la choisit de nouveau.
- **Un numéro dessiné dans cette image ne suit pas l'ordre du guide.**
- **Ce que ça ferme** : tout parcours des fichiers d'un guide doit compter ces sous-dossiers.
  Copier `e1/` sans sa descendance rend un guide que l'export refuse.
- **Ce qui la remettrait en cause** : devoir annoter ou actualiser par lot les captures de chaque
  langue. Il faudrait alors une vraie étape par langue.
