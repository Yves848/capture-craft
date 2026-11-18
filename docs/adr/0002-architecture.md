# 0002 — Architecture du projet

Date : 2026-11-18
Statut : proposé

## Contexte

Capture-Craft a été créé avec le profil « libre » : aucune architecture n'a été imposée par
gproj. La spécification, dans `docs/specification.md`, est la seule source.

## Décision

À écrire : langage, outils de compilation et de test, découpage en modules, dépendances
assumées.

## Conséquences

Tant que cette décision n'est pas prise, `scripts/verifier.sh` ne juge que la structure
documentaire — rien ne vérifie le code.
