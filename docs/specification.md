# Spécification — Capture-Craft

Outil de capture d'écran (screen-shot) commun à macOs et Windows

## État

**Cette spécification n'est pas encore écrite.** Elle le sera à partir des décisions du
brainstorming prévu par l'issue #1. D'ici là, rien de ce qui suit ne fait autorité : ce sont
les documents qui la préparent.

| Document | Ce qu'il contient |
|---|---|
| [Analyse de CleanShot X](analyse/cleanshot-x.md) | Fonctions, points forts, limites de l'outil utilisé sous macOS |
| [Analyse de Snagit](analyse/snagit.md) | Fonctions, points forts, limites de l'outil utilisé sous Windows |
| [Synthèse](analyse/synthese.md) | Les deux face à face, ce qu'on prend à chacun, et les questions à trancher |
| [Proposition](proposition.md) | L'outil proposé : parcours, périmètre, architecture, pannes à prévenir |
| [ADR 0002](adr/0002-architecture.md) | L'architecture, en attente de décision |

## Ce qui est acquis

Posé par l'issue #1, et par rien d'autre :

- un seul outil, aux mêmes fonctions, sous **Windows** et sous **macOS** ; Linux ensuite ;
- écrit en **Rust** ;
- un croisement de CleanShot X et de Snagit, pour un travail d'analyste, de développeur et
  d'architecte.
