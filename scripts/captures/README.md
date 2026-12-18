# Les captures d'écran de Capture-Craft

De quoi montrer l'application elle-même : sur le site, dans un article, dans une annonce. Un
script lance l'application telle que la construisent les sources, et capture ses fenêtres
(issue #78).

## Refaire les captures

Sur le P720, depuis n'importe quel dossier :

```sh
node /home/yves/git/capture-craft/scripts/captures/capturer.mjs
```

Il faut Linux, node, cargo, et `bwrap`, `Xvfb`, `xdotool`, `xwd` et `magick` ; le script nomme
ce qui manque. Il construit l'application, puis écrit six images dans
[`site/actifs/images/captures/`](../../site/actifs/images/captures/), à la place des
précédentes :

| Vue | Français | Anglais | Pixels |
|---|---|---|---|
| L'éditeur, sur une capture annotée | [`editeur-fr.png`](../../site/actifs/images/captures/editeur-fr.png) | [`editeur-en.png`](../../site/actifs/images/captures/editeur-en.png) | 2560 × 1640 |
| La bibliothèque | [`bibliotheque-fr.png`](../../site/actifs/images/captures/bibliotheque-fr.png) | [`bibliotheque-en.png`](../../site/actifs/images/captures/bibliotheque-en.png) | 2000 × 1400 |
| Les réglages, au filigrane | [`reglages-fr.png`](../../site/actifs/images/captures/reglages-fr.png) | [`reglages-en.png`](../../site/actifs/images/captures/reglages-en.png) | 2120 × 1400 |

Ce sont des images à l'échelle 2 : sur une page, les afficher à la moitié de leur taille.

| Option | Ce qu'elle change |
|---|---|
| `--langue fr` ou `en` | Une seule langue |
| `--vue editeur`, `bibliotheque` ou `reglages` | Une seule fenêtre |
| `--theme sombre` | Le thème sombre ; les fichiers finissent alors par `-sombre.png` |
| `--sortie DOSSIER` | Un autre dossier que celui du site |

Sans changement de l'application, les images refaites sont identiques à l'octet : `git status`
ne montre que ce qui a vraiment changé. **Les regarder avant de les commiter** : le script
garantit qu'une fenêtre est dessinée, pas qu'elle est belle.

## Pourquoi de l'extérieur

Capture-Craft ne peut pas se capturer lui-même : sous macOS et Windows, il écarte ses propres
fenêtres de ce qu'il capture, pour que la vignette d'une capture n'entre pas dans la
suivante ; sous Linux, sa capture est factice. Le script passe donc par un écran virtuel,
Xvfb, où il lit la fenêtre de l'application.

Ces images montrent donc **l'application sous Linux** : son allure, sans barre de titre. Celles
de macOS et de Windows se font sur ces systèmes, avec leur propre outil de capture ; rien ne
les automatise.

## Ce qu'on y voit

Rien n'y est réel. Les quatre captures de la bibliothèque, leurs textes et le filigrane sont
écrits dans [`scenes.mjs`](scenes.mjs), par langue, et dessinés par `ccraft`. C'est là qu'on
change ce que montrent les images.

L'application affiche le chemin de sa bibliothèque et de sa configuration. Elle tourne donc
dans un bac à sable où `/home` ne contient que le dossier d'une personne inventée : le chemin
de la machine ne peut pas finir dans une image publique.

## Ajouter une fenêtre

Une entrée de `VUES`, dans [`capturer.mjs`](capturer.mjs) : le titre de la fenêtre, sa taille,
d'où elle s'ouvre et où cliquer. Un clic qui tombe à côté arrête le script, qui nomme les
fenêtres ouvertes ; c'est ce qui arrive si l'application déplace un de ces boutons.
