# Les icônes des boutons flottants

Les icônes de l'éditeur, de la sélection et de l'annotation sur l'écran : 32 objets en volume, en
deux versions (issue #87,
[ADR 0063](../../docs/adr/0063-les-icones-des-boutons-flottants-sont-des-images-d-objets-en.md),
[ADR 0065](../../docs/adr/0065-les-controles-flottants-sont-un-panneau-de-nuit-a-tuiles-te.md)).

- `sombre/` : ce que l'application embarque, 128 × 128, fond transparent. La table qui relie chaque
  icône à son fichier, et à la couleur de sa tuile, est dans `app/src/icones/images.rs`.
- `clair/` : les mêmes pour un fond clair. L'application ne s'en sert plus depuis l'ADR 0065, ses
  boutons étant de nuit dans les deux thèmes ; elles restent pour le site (issue #88).
- `planches/` : les quatre planches d'origine, quatre icônes sur quatre, 2048 × 2048.

Les fichiers de `clair/` et `sombre/` ne se retouchent pas à la main : ils se refont depuis les
planches par

```sh
uv run scripts/icones/decouper.py
```

## D'où elles viennent

Générées le 2026-12-19 par GPT-Image-2.5, à travers Kling, pour ce projet. Yves a choisi ce style
parmi trois. Aucune ne reprend une icône existante.

Six icônes claires — le dossier, les deux copies, le panneau, la fenêtre, le projecteur — se
découpent dans la planche sombre. Le papier blanc ne se distingue pas du gris clair de la planche
claire, et le projecteur y est sans couleur. Le script cerne le papier d'un filet, pour qu'il se
voie sur un bouton blanc.

## En ajouter une

1. Générer une planche avec `planches/clair-1.webp` en image de référence, en demandant « exactement
   le même style, les mêmes matières, la même lumière », une grille régulière, un fond uni `#E9EAEC`,
   et une silhouette qui se lise à 24 pixels.
2. En demander la version sombre : le même dessin sur un fond uni `#2B2D33`, les parties graphite en
   argent.
3. Les ranger dans `planches/`, nommer leurs icônes dans `PLANCHES`, en tête du script, et le lancer.
4. Ajouter la ligne de l'icône, et la couleur de sa tuile, dans `app/src/icones/images.rs`. Les
   tests vérifient qu'elle remplit son carré, qu'elle est en couleurs, et qu'elle se détache de sa
   tuile.
