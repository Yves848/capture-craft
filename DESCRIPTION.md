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
([ADR 0005](docs/adr/0005-le-document-d-une-capture-annotee.md)) ; l'interface en egui
([ADR 0008](docs/adr/0008-l-interface-s-ecrit-avec-egui.md)) ; la capture dans l'application,
par ScreenCaptureKit et Windows Graphics Capture
([ADR 0010](docs/adr/0010-la-capture-se-fait-dans-l-application-par-screencapturekit-e.md)) ;
la bibliothèque sur disque
([ADR 0011](docs/adr/0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md)).
Le site public est fait de pages statiques construites sans dépendance et servies par le
Caddy du homelab
([ADR 0016](docs/adr/0016-le-site-est-fait-de-pages-statiques-construites-sans-dependa.md)).
Reste le moteur de reconnaissance de texte — [ADR 0002](docs/adr/0002-architecture.md).

## Technologie

Rust. Cibles : macOS, et Windows 11 sur processeur Intel ou AMD ; sous Linux, la capture
d'écran demande Hyprland ([ADR 0057](docs/adr/0057-la-capture-sous-linux-se-fait-sous-hyprland-qui-mene-nos-fen.md)).
Logiciel libre sous `MIT OR Apache-2.0`, sans dépendance à copyleft fort —
[ADR 0003](docs/adr/0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md).
Le moteur de reconnaissance de texte est recommandé dans la proposition, pas décidé.

## État actuel

**2026-11-19.** Le produit est cadré : analyses, synthèse, proposition, brainstorming,
spécification. Le cœur de l'outil existe — document, rendu des annotations, masques —, avec
la commande `ccraft` qui aplatit un document (issue #4). L'application `capture-craft` porte
la chaîne entière (issue #8) : raccourci global, sélection sur les écrans figés,
bibliothèque, vignette — copier, glisser, annoter —, et l'éditeur (issues #6 et #7) ; la
bibliothèque a sa fenêtre — recherche, partage, corbeille (issue #10) ; l'éditeur encadre
les captures, en six styles (issue #18). Sous
macOS et Windows, elle attend les premiers essais d'Yves ; le prototype jetable de l'issue
#2 a été retiré sans avoir été essayé. Le site public — présentation, guide, téléchargement,
en français et en anglais — est en ligne depuis le 2026-11-19 sous `capture-craft.yg-devworks.com` (issue #12), et propose
la version 0.1.0, publiée le même jour, pour macOS, Windows et Linux.
