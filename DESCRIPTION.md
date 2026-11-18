# Capture-Craft

## À quoi ça sert

Capturer l'écran, annoter, conserver et retrouver — avec **le même outil sous Windows et sous
macOS**. Il remplace CleanShot X sur l'un et Snagit sur l'autre, pour un travail d'analyste,
de développeur et d'architecte : preuves dans un ticket, modes opératoires, documents
d'analyse.

## Direction

Le chemin court de CleanShot X — une vignette après la capture, et on décide —, posé sur la
mémoire et la cohérence de Snagit — une bibliothèque qui dure, des styles tenus.

Il refuse d'être un monteur vidéo, un service à compte ou à abonnement, un éditeur d'images
généraliste, et deux applications différentes sous un même nom.

*Direction proposée, pas encore arrêtée* : voir la [proposition](docs/proposition.md).

## Portée

À décider au brainstorming. La [proposition](docs/proposition.md#périmètre-proposé) range les
fonctions en trois paliers — le socle, ensuite, plus tard ou jamais.

## Architecture

À décider : [ADR 0002](docs/adr/0002-architecture.md). La proposition recommande un cœur sans
dépendance système — modèle, rendu, bibliothèque —, une couche système à contrat avec une
réalisation par plateforme, une application et une ligne de commande.

## Technologie

Rust, par l'issue #1. Le reste — boîte à outils graphique, chemins de capture, moteur de
reconnaissance de texte — est recommandé dans la proposition et non décidé.

## État actuel

**2026-11-18.** Aucun code. L'issue #1 a livré l'analyse des deux outils de référence, leur
synthèse et une proposition. Prochaine étape : le brainstorming, sur les
[questions de la synthèse](docs/analyse/synthese.md#questions-pour-le-brainstorming).
