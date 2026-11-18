# ADR 0007 — La version 1 du format reste ouverte jusqu'au premier exécutable distribué

- **Date** : 2026-11-18
- **Statut** : accepté
- **Portée** : le numéro de version du format du document, tant qu'aucun exécutable de
  l'outil n'est distribué. Précise une conséquence de
  l'[ADR 0005](0005-le-document-d-une-capture-annotee.md), dont la décision ne change pas.

## Contexte

L'ADR 0005 en tire une conséquence : « chaque nouveau type d'annotation fait passer le format
à la version suivante ». L'issue #5 ajoute six types — texte, bulle, étape numérotée,
projecteur, rognage, découpe de bande. Appliquée à la lettre, la règle produirait les
versions 2 à 7 d'un format dont aucun lecteur n'existe hors de ce dépôt : aucun exécutable
n'a été distribué, et la décision de les signer, A-7 d'`AMELIORATIONS.md`, n'est pas prise.

Ce que la version protège est déjà protégé autrement. Le lecteur refuse un type
d'annotation inconnu (ADR 0005, `coeur/src/document.rs`) : un document qui emploie un type
ajouté plus tard est refusé par un outil plus ancien, que le numéro de version ait changé ou
non. La version n'ajoute qu'une chose, un refus qui dit « document trop récent » plutôt que
« type inconnu ». Elle ne sert qu'à qui détient une version ancienne de l'outil, et
personne n'en détient.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **La version 1 s'enrichit sans changer de numéro jusqu'au premier exécutable distribué ; ensuite, la règle de l'ADR 0005 s'applique** | Une seule version au départ de l'outil, qui contient tout ce que la première version sait faire. Le lecteur n'a qu'une version à connaître | D'ici là, un document écrit par une construction récente est refusé par une construction plus ancienne pour « type inconnu », sans être annoncé comme trop récent — ce qui n'arrive que sur les machines d'Yves, entre deux essais | **retenue** |
| Une version par type ajouté, comme l'écrit l'ADR 0005 | La règle telle qu'écrite, sans exception à retenir | Six versions avant le premier utilisateur, et un lecteur qui doit les accepter toutes et savoir quels types chacune admet — du code qui ne protège personne | écartée |
| Une version par lot : la version 2 pour les six types de l'issue #5 | Un seul changement de numéro, la règle presque respectée | Une version 1 que seul ce dépôt aura connue, et le même problème au prochain lot | écartée : déplace la question sans la régler |

## Décision

Tant qu'aucun exécutable de l'outil n'est distribué, la version 1 du format reçoit les
nouveaux types d'annotation et les nouveaux champs sans changer de numéro. Le premier
exécutable distribué la fige ; à partir de lui, tout ajout fait passer le format à la version
suivante, comme le veut l'ADR 0005.

## Conséquences

- **Ce que ça coûte** : jusqu'au premier exécutable distribué, le numéro de version ne dit
  pas à lui seul ce qu'un document contient. Un document rédigé sur la référence d'un jour
  peut être refusé par une construction de la veille.
- **Ce que ça ferme** : rien sur les documents — un ajout ne retire rien, et un document de
  version 1 écrit aujourd'hui reste lisible par la version 1 de demain. Ce qui serait
  retiré ou changé de sens, en revanche, n'est pas couvert : un champ qui change de sens est
  un changement de version, distribué ou non.
- **Ce qui la remettrait en cause** : un document qui circule hors de ce dépôt avant la
  distribution — une construction donnée à quelqu'un d'autre qu'Yves. Elle compte alors
  comme une distribution.

## Suites

- [Le format du document](../format-document.md) dit que la version 1 est ouverte, et
  jusqu'à quand.
- A-7 : distribuer le premier exécutable fige la version 1.
