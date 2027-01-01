# Les captures d'écran de Capture-Craft

De quoi montrer l'application elle-même : dans le README, sur le site, dans un article, dans une
annonce. Un script lance l'application telle que la construisent les sources, et capture ses
fenêtres (issue #78).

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
| La bibliothèque | [`bibliotheque-fr.png`](../../site/actifs/images/captures/bibliotheque-fr.png) | [`bibliotheque-en.png`](../../site/actifs/images/captures/bibliotheque-en.png) | 2160 × 1440 |
| Les réglages, au filigrane | [`reglages-fr.png`](../../site/actifs/images/captures/reglages-fr.png) | [`reglages-en.png`](../../site/actifs/images/captures/reglages-en.png) | 2120 × 1400 |

Ce sont des images à l'échelle 2 : sur une page, les afficher à la moitié de leur taille.

| Option | Ce qu'elle change |
|---|---|
| `--langue fr` ou `en` | Une seule langue |
| `--vue editeur`, `bibliotheque`, `reglages` ou `accueil` | Une seule fenêtre ; l'accueil ne se fait que demandé, le site ne le montre pas |
| `--rubrique 1` à `10` | Une autre page des réglages que le filigrane, par son rang ; son rang entre dans le nom du fichier |
| `--allure macos` ou `windows` | La police et les mesures d'un autre système, dessinées ici ; les fichiers portent alors son nom |
| `--echelle 1` | Un pixel par point, comme sur un écran ordinaire : c'est là qu'une icône se juge ([ADR 0067](../../docs/adr/0067-l-application-suit-relyohub-a-la-lettre-icones-au-trait.md)). Avec `--sortie`, pour ne pas remplacer les images du site |
| `--sortie DOSSIER` | Un autre dossier que celui du site |

Sans changement de l'application, les images refaites sont identiques à l'octet : `git status`
ne montre que ce qui a vraiment changé. **Les regarder avant de les commiter** : le script
garantit qu'une fenêtre est dessinée, pas qu'elle est belle.

## L'annotation à l'écran

L'image qui ouvre le [README](../../README.md),
[`annotate-in-place.png`](../../docs/images/annotate-in-place.png), se fait à part : sans Hyprland,
l'application n'a qu'une mire à capturer. [`selection.py`](selection.py) passe par le
[banc Linux](../banc-linux/banc.py), qui loge un Hyprland sans écran, à part de la session. Il y
ouvre [`page.html`](page.html), une boutique inventée, puis trace la zone, pose les masques, la bulle
et la flèche comme une personne le ferait.

```sh
cargo build --release -p ccraft-app && cargo build -p ccraft-app --example gestes_de_banc
python3 scripts/captures/selection.py
```

Il faut une machine où Hyprland est installé, avec Chromium et ce que demande le banc. Sans
changement, l'image refaite est identique à l'octet sur la même machine ; sur une autre, la police
de la page peut différer.

## Un enregistrement

Le film de l'accueil du site et l'image de la fiche **Enregistrer l'écran** se font de même sous
Hyprland. [`enregistrement.py`](enregistrement.py) ouvre [`enregistrement.html`](enregistrement.html),
une réservation inventée qui se joue seule, et la filme avec l'application, dans chaque langue.

```sh
python3 scripts/captures/enregistrement.py
```

Il demande ce que demande `selection.py`, et une carte graphique : en machine virtuelle,
`virtio-vga-gl` avec `-display egl-headless`. Dans `target/captures/site/`, par langue :

| Fichier | Ce qu'il devient |
|---|---|
| `enregistrement-fr.mp4` | `site/actifs/films/`, tel quel ; son image d'attente en est tirée : `ffmpeg -ss 4.6 -i … -frames:v 1 -q:v 2` |
| `avant-fr.png` | `site/actifs/images/captures/enregistrer-fr.png`, coupé à 1920 × 860 |
| `pendant-fr.png` | Le contour et le panneau pendant l'enregistrement ; le site ne le montre pas |

## L'image d'un lien partagé

Une messagerie ou un réseau montre une image à côté d'un lien vers le site :
[`partage-fr.jpg`](../../site/actifs/images/partage-fr.jpg) ou
[`partage-en.jpg`](../../site/actifs/images/partage-en.jpg), en 1200 × 630.
[`partage.mjs`](partage.mjs) construit le site, ouvre l'accueil et le recompose à ce format : le
titre et l'exemple sont ceux de la page. À refaire quand son ouverture change.

```sh
node scripts/captures/partage.mjs
```

Il faut Chromium et `puppeteer-core` (`npm install --global puppeteer-core`). Le script s'arrête si
un titre trop long sort du cadre.

## Pourquoi de l'extérieur

Sous Linux, Capture-Craft ne se capture que dans une session Hyprland, et le script doit tourner
partout, sans écran. Il passe donc par un écran virtuel, Xvfb, où il lit la fenêtre de
l'application, lancée avec `--factice`.

Ces images montrent donc **l'application sous Linux** : son allure, sans barre de titre. Celles
de macOS et de Windows se font sur ces systèmes, avec Capture-Craft lui-même
([ADR 0056](../../docs/adr/0056-l-editeur-la-bibliotheque-et-les-reglages-se-capturent-comme.md)) ; rien ne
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
