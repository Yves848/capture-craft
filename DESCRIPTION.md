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

Décidé : un cœur sans dépendance système, qui porte le seul dessin des annotations
([ADR 0004](docs/adr/0004-un-coeur-sans-dependance-systeme-et-un-seul-rendu.md)), et un
document JSON qui désigne son image et refuse ce qu'il ne connaît pas
([ADR 0005](docs/adr/0005-le-document-d-une-capture-annotee.md)). À décider après le
prototype : la boîte à outils graphique, les chemins de capture, le moteur de reconnaissance
de texte — [ADR 0002](docs/adr/0002-architecture.md).

## Technologie

Rust. Cibles : macOS, et Windows 11 sur processeur Intel ou AMD ; sous Linux, tout sauf la
capture d'écran. Logiciel libre sous `MIT OR Apache-2.0`, sans dépendance à copyleft fort —
[ADR 0003](docs/adr/0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md).
Boîte à outils graphique, chemins de capture et moteur de reconnaissance de texte sont
recommandés dans la proposition, pas décidés.

## État actuel

**2026-11-18.** Le produit est cadré : analyses, synthèse, proposition, brainstorming,
spécification. Le cœur de l'outil existe — document, rendu des sept annotations, masques —,
avec la commande `ccraft` qui aplatit un document (issue #4). Rien ne capture, rien
n'affiche : pas d'application, pas d'éditeur. Un [prototype jetable](prototype/README.md)
attend d'être essayé sur le Mac et sur le PC (A-2 d'`AMELIORATIONS.md`, issue #2).
