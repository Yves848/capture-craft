# Capture-Craft

## À quoi ça sert

Capturer l'écran, annoter, conserver et retrouver — avec **le même outil sous Windows et sous
macOS**. Il remplace CleanShot X sur l'un et Snagit sur l'autre, pour un travail d'analyste,
de développeur et d'architecte : preuves dans un ticket, modes opératoires, documents
d'analyse, références gardées sous les yeux.

## Direction

Le chemin court de CleanShot X — une vignette après la capture, et on décide —, posé sur la
mémoire et la cohérence de Snagit — une bibliothèque qui dure, des styles tenus.

Il refuse d'être un monteur vidéo, un service à compte ou à abonnement, un éditeur d'images
généraliste, et deux applications différentes sous un même nom.

Arrêtée au brainstorming du 2026-11-18.

## Portée

La [spécification](docs/specification.md#4-périmètre) fait foi. En bref, pour la première
version : capture figée zone, fenêtre, écran ; vignette ; image épinglée ; texte reconnu ;
éditeur d'annotation avec styles et thèmes ; masquage assisté ; bibliothèque permanente ;
préréglages ; ligne de commande. La vidéo, l'habillage et la transformation des captures
n'en sont pas.

## Architecture

À décider : [ADR 0002](docs/adr/0002-architecture.md), après un prototype. La
[proposition](docs/proposition.md#architecture-proposée) recommande un cœur sans dépendance
système — modèle, rendu, bibliothèque —, une couche système à contrat avec une réalisation
par plateforme, une application et une ligne de commande.

## Technologie

Rust. Cibles : macOS, et Windows 11 sur processeur Intel ou AMD ; sous Linux, tout sauf la
capture d'écran. Logiciel libre sous `MIT OR Apache-2.0`, sans dépendance à copyleft fort —
[ADR 0003](docs/adr/0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md).
Boîte à outils graphique, chemins de capture et moteur de reconnaissance de texte sont
recommandés dans la proposition, pas décidés.

## État actuel

**2026-11-18.** Le produit est cadré : analyses, synthèse, proposition, brainstorming,
spécification. Aucun code de l'outil. Un [prototype jetable](prototype/README.md) est écrit
et contrôlé sous Linux ; il attend d'être essayé sur le Mac et sur le PC, pour éprouver
l'architecture recommandée (A-2 d'`AMELIORATIONS.md`, issue #2).
