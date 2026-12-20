# Les icônes de l'application

Les icônes de toutes les fenêtres sont au trait, d'une seule couleur
([ADR 0067](../../docs/adr/0067-l-application-suit-relyohub-a-la-lettre-icones-au-trait.md),
issue #89). Elles vivent dans `trait/` : 56 icônes, chacune en 16, 20 et 24 points.

Un fichier de `trait/` n'est pas une image à montrer. C'est un masque, huit fois plus fin que sa
taille : un gris par pixel, la part d'encre qui le couvre. L'application le réduit à la taille exacte
où elle le montre, le pose sur un pixel entier et lui donne sa couleur (`app/src/icones/masques.rs`).
Le trait est plein ; l'intérieur n'a qu'un cinquième de l'encre.

## D'où elles viennent

- **Fluent UI System Icons** 1.1.348, de Microsoft, sous licence MIT (`trait/LICENCE-FLUENT.txt`) :
  toutes, sauf le tampon. Fluent les dessine une à une pour chaque taille.
- **Phosphor** 2.1.1, sous licence MIT (`trait/LICENCE-PHOSPHOR.txt`) : le tampon, que Fluent n'a pas.

Les deux licences sont jointes à chaque archive publiée, par `scripts/preparer-version.sh`.

Ces fichiers ne se retouchent pas à la main. Ils se refont par

```sh
uv run scripts/icones/au-trait.py
```

Le script lit les deux jeux à une version et à une empreinte données. Quand le trait d'une icône
tombe entre deux rangées de pixels, il la décale d'un demi-pixel : sur un écran ordinaire, elle
pâlirait.

## En ajouter une

1. Chercher son nom dans <https://fluenticons.co>, et l'ajouter à `ICONES`, en tête du script.
2. Lancer le script.
3. Ajouter la variante dans `app/src/icones.rs` et sa ligne dans `app/src/icones/masques.rs`. Un
   essai vérifie qu'elle est nette à une fois sa taille.
4. La transcrire dans `site/actifs/icones.js`, sans quoi `scripts/verifier.sh` échoue.

## Les objets en volume

`sombre/`, `clair/` et `planches/` gardent les 32 objets en volume de l'issue #87 (ADR 0063).
L'application ne s'en sert plus. Ils restent pour le site, que l'issue #88 refait avec eux.

Générés le 2026-12-19 par GPT-Image-2.5, à travers Kling, pour ce projet : aucun ne reprend une icône
existante. Ils se découpent des planches par `uv run scripts/icones/decouper.py`.
