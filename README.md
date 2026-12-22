# Capture-Craft

Outil de capture d'écran (screen-shot) commun à macOs et Windows

Le projet en est à ses débuts. L'application `capture-craft` vit en tâche de fond : un
raccourci fige les écrans, on trace une zone, on l'annote à sa place sur l'écran figé, et Entrée
la copie et la range dans la bibliothèque — `Images/Capture-Craft`. Un réglage montre à la place
une vignette, d'où on la copie, la glisse ou l'annote dans l'éditeur. La bibliothèque a sa fenêtre, où l'on retrouve et cherche ses captures, et
l'éditeur la porte en tiroir, à gauche. Sous macOS et Windows, cette chaîne attend encore ses
premiers essais ; sous Linux, elle demande Hyprland, celui d'Omarchy par exemple
([ADR 0057](docs/adr/0057-la-capture-sous-linux-se-fait-sous-hyprland-qui-mene-nos-fen.md)).

[Voir la démonstration vidéo en français (49 s)](docs/presentation/presentation.mp4) ·
[Sous-titres français](docs/presentation/presentation.fr.srt) ·
[Watch the demo in English (49 s)](docs/presentation/presentation.en.mp4) ·
[English captions](docs/presentation/presentation.en.srt) ·
[L'article de présentation pour LinkedIn](docs/article-linkedin/article.md)

## Par où commencer

1. La [spécification](docs/specification.md) — ce que l'outil fait et ne fait pas.
2. La [proposition](docs/proposition.md) — le raisonnement, et l'architecture recommandée.
3. La [synthèse](docs/analyse/synthese.md) — CleanShot X et Snagit face à face, les questions
   du brainstorming et leurs réponses.
4. Les analyses détaillées : [CleanShot X](docs/analyse/cleanshot-x.md),
   [Snagit](docs/analyse/snagit.md).

Voir aussi la [description du projet](DESCRIPTION.md) et le
[journal des décisions](docs/adr/README.md).

Pour [extraire du texte, des tableaux et des données](docs/extraction.md),
ouvre **Extraire** depuis l’éditeur ou la bibliothèque. Deux commandes fictives
et leur modèle permettent de tester le traitement par lots.

En essai, [Saisir l’instant](docs/instant.md) permet de retrouver une alerte
dans les dernières secondes d’une session et d’en préparer un ticket illustré.
Ouvre le viseur de la bibliothèque pour essayer une simulation locale.

Avec [Démo courte](docs/demo-courte.md), en essai, transforme la série en
GIF ou MP4 silencieux. Le scénario E42 permet d’essayer le guidage, le suivi
d’un nom masqué et l’export du dossier complet sans filmer le bureau.

Pour expliquer une manipulation, ouvre [Montrer en direct](docs/montrer-en-direct.md)
dans la bibliothèque. Cet atelier en essai sépare ton aperçu de la fenêtre
**Public** et permet de garder des étapes rééditables ou une démo annotée.

Pour documenter des captures réelles, essaie [Données d’exemple](docs/donnees-exemple.md).
Remplace les noms et coordonnées dans une sélection, un guide ou une
démo enregistrée. Sans sélection, l’atelier ouvre un exemple avec deux
personnes à distinguer et une notification à vérifier.

## Ligne de commande

```sh
cargo run --release -p ccraft -- nouveau capture.png        # écrit capture.json, sans annotation
cargo run --release -p ccraft -- rendre capture.json --sortie aplatie.png
cargo run --release -p ccraft -- reperer capture.json --sortie grille.png   # où tombent les coordonnées
cargo run --release -p ccraft -- aide document              # le format que lit ce ccraft
```

`rendre` aplatit le document sur son image d'origine et écrit l'image obtenue — la seule
forme sous laquelle une capture sort de l'outil. `--filigrane CONFIGURATION.json` y pose le
filigrane d'une configuration : voir [le format de la configuration](docs/format-configuration.md). Les annotations s'écrivent à la main dans
le document, en attendant l'éditeur : voir [le format du document](docs/format-document.md).
Sur la sortie standard, une description en JSON de ce qui a été produit ; code de retour 0
si réussi, 1 si refusé, 2 si mal appelée. [Comparer deux captures](docs/comparaison.md)
rend aussi le code 3 pour une régression visuelle. Les commandes de
[révision des guides](docs/guides.md) renvoient 3 quand une intervention est nécessaire.

`reperer` écrit une image de travail quadrillée, chaque ligne marquée de sa coordonnée en
pixels de l'image — `--zone X,Y,LARGEUR,HAUTEUR` en agrandit une région ; `aide document`
et `aide configuration` rendent les deux formats, tels que cette version les lit.

**Pour les agents.** [`skills/capture-craft`](skills/capture-craft/SKILL.md) apprend à un
agent qui a un terminal — Claude Code — à annoter et masquer une capture avec `ccraft`, à
vérifier ses masques, à monter un mode opératoire, à retrouver une capture dans la
bibliothèque. Il s'installe en copiant le dossier dans `~/.claude/skills/` ; chaque archive le
porte. `cli/tests/skill.rs` le tient contre `ccraft` : ses exemples se rendent, ses commandes
existent — [ADR 0027](docs/adr/0027-les-agents-pilotent-capture-craft-par-un-skill-qui-appelle-c.md).

| Dossier | Ce qu'il contient |
|---|---|
| `coeur/` | `ccraft-coeur` : document, rendu, masques, filigrane, configuration. Aucune dépendance système — [ADR 0004](docs/adr/0004-un-coeur-sans-dependance-systeme-et-un-seul-rendu.md) |
| `cli/` | `ccraft`, la ligne de commande |
| `skills/` | `capture-craft`, le skill des agents qui pilotent `ccraft` |
| `app/` | `capture-craft`, l'application : capture, sélection, bibliothèque, vignette, éditeur — [ADR 0010](docs/adr/0010-la-capture-se-fait-dans-l-application-par-screencapturekit-e.md), [ADR 0011](docs/adr/0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md) |

## Télécharger

Les versions publiées sont sur la page
[Releases](https://gitlab.yg-devworks.com/yves/capture-craft/-/releases) du projet, une
archive par système, chacune avec son `LISEZMOI.txt` :

- **macOS** 14 ou plus récent, Mac à puce Apple — signé et notarisé par Apple ;
- **Windows** 11 — signé au nom d'Yves Godart à partir de la version qui suit la 0.10.0
  ([ADR 0047](docs/adr/0047-les-executables-windows-se-signent-dans-le-pipeline-du-tag-a.md)) ;
  les précédentes ne le sont pas. Tant que Microsoft connaît peu l'éditeur,
  Windows peut encore avertir au premier lancement ;
- **Linux** x86_64 — l'éditeur, la bibliothèque et la ligne de commande partout ; la capture de
  l'écran sous Hyprland, avec `grim`, et `tesseract` pour lire le texte.

Une version se publie en posant un tag : voir [Publier une version](docs/publier-une-version.md).

## Essayer une version

Chaque demande de fusion, et `main`, a sa **version testable** : l'éditeur, la ligne de
commande, une capture d'essai annotée, et l'image qu'elle doit donner. `A-ESSAYER.md`, à
l'intérieur, dit comment la lancer et quoi regarder. Ce n'est pas une version publiée : ses
exécutables ne sont pas signés pour être distribués.

- **Windows et Linux** — elle se télécharge depuis la demande de fusion : pipeline, job
  `version-testable`, artefacts, réservés aux membres du projet. Elle se construit aussi à
  la main, sous Linux : `sh scripts/version-testable.sh`, qui demande
  [`cargo-zigbuild`](https://github.com/rust-cross/cargo-zigbuild) et zig.
- **macOS** — l'éditeur lie les bibliothèques d'Apple et se construit sur un Mac :
  `sh scripts/construire-sur-mac.sh HOTE`, depuis la machine de développement, le construit
  sur le Mac joignable en SSH sous ce nom et l'y dépose dans Téléchargements. L'archive du
  pipeline ne contient pour macOS que la ligne de commande.

## Le site

Le site public de l'outil (présentation, guide, téléchargement, en français et en anglais)
vit dans [`site/`](site/README.md). Il ne demande que node :

```sh
node site/construire.mjs && node site/servir.mjs    # aperçu sur http://localhost:4600/
```

Il est en ligne sous <https://capture-craft.yg-devworks.com/>, et propose la dernière version
publiée — [ADR 0016](docs/adr/0016-le-site-est-fait-de-pages-statiques-construites-sans-dependa.md).

## Contrôle

```sh
sh scripts/verifier.sh
```

Il vérifie les documents, et pour le code de l'outil : les tests, le contrôle de types pour
Windows et macOS, les licences des dépendances. Il refuse aussi toute
dépendance système dans le cœur. Quand node est présent, il lance aussi les contrôles du
site ; sinon il dit que le site n'a pas été contrôlé.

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
