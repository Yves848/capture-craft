# Capture-Craft

Outil de capture d'écran (screen-shot) commun à macOs et Windows

Le projet en est à sa conception : le seul code est un [prototype jetable](prototype/README.md),
qui sert à éprouver l'architecture avant de la décider.

## Par où commencer

1. La [spécification](docs/specification.md) — ce que l'outil fait et ne fait pas.
2. La [proposition](docs/proposition.md) — le raisonnement, et l'architecture recommandée.
3. La [synthèse](docs/analyse/synthese.md) — CleanShot X et Snagit face à face, les questions
   du brainstorming et leurs réponses.
4. Les analyses détaillées : [CleanShot X](docs/analyse/cleanshot-x.md),
   [Snagit](docs/analyse/snagit.md).

Voir aussi la [description du projet](DESCRIPTION.md) et le
[journal des décisions](docs/adr/README.md).

## Contrôle

```sh
sh scripts/verifier.sh
```

Il vérifie les documents, et pour le prototype : ses tests, son contrôle de types pour
Windows et macOS, les licences de ses dépendances.

## Licence

Au choix, [MIT](LICENSE-MIT) ou [Apache 2.0](LICENSE-APACHE) — décision de
l'[ADR 0003](docs/adr/0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md).

## Contribuer

Le dépôt vit sur <https://gitlab.yg-devworks.com/yves/capture-craft> ; une contribution y
passe par une issue, puis une demande de fusion.

Sauf mention contraire explicite de ta part, toute contribution que tu soumets
intentionnellement pour être incluse dans le projet, au sens de la licence Apache 2.0, est
reçue sous la même double licence — MIT ou Apache 2.0, au choix de qui l'utilise —, sans
autre condition.

Une dépendance sous GPL, AGPL ou LGPL sans alternative permissive ne peut pas entrer :
`scripts/verifier.sh` la refuse.
