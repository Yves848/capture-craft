# 0002 — Architecture du projet

Date : 2026-11-18
Statut : proposé

## Contexte

Capture-Craft a été créé avec le profil « libre » : aucune architecture n'a été imposée par
gproj. La spécification, dans `docs/specification.md`, est la seule source.

L'issue #1 fixe trois contraintes : un seul outil, **écrit en Rust**, pour **Windows et
macOS** — Linux ensuite —, croisement de CleanShot X et de Snagit. Elle demande une analyse
des deux, une proposition, puis un brainstorming pour décider.

L'analyse et la proposition sont faites :

- [analyse de CleanShot X](../analyse/cleanshot-x.md) ;
- [analyse de Snagit](../analyse/snagit.md) ;
- [synthèse](../analyse/synthese.md), avec les questions du brainstorming ;
- [proposition](../proposition.md), avec une architecture recommandée.

Le brainstorming n'a pas eu lieu, et **aucune des recommandations de la proposition n'a été
éprouvée par un prototype**. Cet ADR reste donc « proposé », et ne tranche rien.

## Décision

À écrire, après le brainstorming et le prototype. Le langage est acquis — Rust, par
l'issue #1. Restent à trancher, chacun pesé dans la
[proposition](../proposition.md#les-choix-structurants-et-ma-recommandation) :

1. le découpage — un cœur sans dépendance système, une couche système à contrat, une
   application et une ligne de commande ;
2. un seul rendu, dans le cœur, partagé par l'éditeur et l'export ;
3. la boîte à outils graphique — egui recommandé, Tauri écarté ;
4. le chemin de capture par système, et s'il faut viser Windows 10 ;
5. le moteur de reconnaissance de texte — celui du système ;
6. le format éditable et la forme de la bibliothèque ;
7. la licence du projet, qui borne les dépendances admises.

Les points 3, 6 et 7 sont réellement disputables et difficiles à défaire : chacun recevra
son propre ADR plutôt que d'alourdir celui-ci.

## Conséquences

Tant que cette décision n'est pas prise, `scripts/verifier.sh` ne juge que la structure
documentaire et les liens internes des documents — rien ne vérifie le code, puisqu'il n'y en
a pas.
