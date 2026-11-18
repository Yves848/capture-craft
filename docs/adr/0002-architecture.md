# ADR 0002 — Architecture du projet

- **Date** : 2026-11-18
- **Statut** : proposé
- **Portée** : tout le dépôt — découpage en modules, boîte à outils graphique, chemins de capture

## Contexte

Capture-Craft a été créé avec le profil « libre » : aucune architecture n'a été imposée par
gproj. La spécification, dans `docs/specification.md`, est la seule source.

L'issue #1 fixe trois contraintes : un seul outil, **écrit en Rust**, pour **Windows et
macOS** — Linux ensuite —, croisement de CleanShot X et de Snagit.

L'analyse, la proposition et le brainstorming ont eu lieu le 2026-11-18 :

- [analyse de CleanShot X](../analyse/cleanshot-x.md) et [analyse de Snagit](../analyse/snagit.md) ;
- [synthèse](../analyse/synthese.md), avec les questions du brainstorming et leurs réponses ;
- [proposition](../proposition.md), avec une architecture recommandée ;
- [spécification](../specification.md), qui porte ce qui a été décidé.

Le brainstorming a tranché le produit, pas l'architecture : **aucune des recommandations
d'architecture de la proposition n'a été éprouvée par un prototype**. Cet ADR reste donc
« proposé ».

## Décision

À écrire après le prototype. Sont acquis, et bornent la décision :

- le langage — Rust, par l'issue #1 ;
- les cibles — macOS et **Windows 11 sur processeur Intel ou AMD** ; Windows 10 n'est pas
  visé, ce qui laisse un seul chemin de capture sous Windows ;
- Linux — éditeur, bibliothèque, rendu et ligne de commande y tournent dès le début ; seule
  la capture d'écran y attend ;
- la licence et les dépendances admises —
  [ADR 0003](0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md).

Restent à trancher, chacun pesé dans la
[proposition](../proposition.md#les-choix-structurants-et-ma-recommandation) :

1. le découpage — un cœur sans dépendance système, une couche système à contrat, une
   application et une ligne de commande ;
2. un seul rendu, dans le cœur, partagé par l'éditeur et l'export ;
3. la boîte à outils graphique — egui recommandé, Tauri écarté ;
4. le chemin de capture sous macOS ;
5. le moteur de reconnaissance de texte — celui du système ;
6. le format éditable et la forme de la bibliothèque.

Les points 3 et 6 sont réellement disputables et difficiles à défaire : chacun recevra son
propre ADR plutôt que d'alourdir celui-ci.

## Conséquences

Tant que cette décision n'est pas prise, `scripts/verifier.sh` ne juge que la structure
documentaire et les liens internes des documents — rien ne vérifie le code, puisqu'il n'y en
a pas.
