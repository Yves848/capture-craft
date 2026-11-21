# ADR 0002 — Architecture du projet

- **Date** : 2026-11-18
- **Statut** : proposé
- **Portée** : tout le dépôt — découpage en modules, boîte à outils graphique, chemins de capture

## Contexte

Capture-Craft a été créé avec le profil « libre » : aucune architecture n'a été imposée par
gproj. La spécification, dans `docs/specification.md`, est la seule source.

L'issue #1 fixe trois contraintes : un seul outil, **écrit en Rust**, pour **Windows et
macOS** — Linux ensuite —, croisement de CleanShot X et de Snagit.

L'analyse, la proposition et le brainstorming ont eu lieu le 2026-11-18 :

- [analyse de CleanShot X](../analyse/cleanshot-x.md) et [analyse de Snagit](../analyse/snagit.md) ;
- [synthèse](../analyse/synthese.md), avec les questions du brainstorming et leurs réponses ;
- [proposition](../proposition.md), avec une architecture recommandée ;
- [spécification](../specification.md), qui porte ce qui a été décidé.

Le brainstorming a tranché le produit, pas l'architecture : **aucune des recommandations
d'architecture de la proposition n'a été éprouvée par un prototype**. Cet ADR reste donc
« proposé ».

## Décision

Elle se tranche point par point, chacun dans son ADR ; le prototype, qui devait la précéder,
a été retiré sans avoir été essayé ([ADR 0010](0010-la-capture-se-fait-dans-l-application-par-screencapturekit-e.md)). Sont acquis, et bornent la décision :

- le langage — Rust, par l'issue #1 ;
- les cibles — macOS et **Windows 11 sur processeur Intel ou AMD** ; Windows 10 n'est pas
  visé, ce qui laisse un seul chemin de capture sous Windows ;
- Linux — éditeur, bibliothèque, rendu et ligne de commande y tournent dès le début ; seule
  la capture d'écran y attend ;
- la licence et les dépendances admises —
  [ADR 0003](0003-licence-mit-ou-apache-2-0-sans-dependance-a-copyleft-fort.md) ;
- le découpage et le rendu unique — un cœur sans dépendance système, qui porte le seul
  dessin des annotations : [ADR 0004](0004-un-coeur-sans-dependance-systeme-et-un-seul-rendu.md),
  décidé le 2026-11-18 sans attendre le prototype, qui ne l'éprouve pas ;
- le format du document éditable —
  [ADR 0005](0005-le-document-d-une-capture-annotee.md), le même jour.

Restent à trancher, chacun pesé dans la
[proposition](../proposition.md#les-choix-structurants-et-ma-recommandation) :

1. ~~le découpage~~ — ADR 0004 ;
2. ~~un seul rendu, dans le cœur~~ — ADR 0004 ;
3. ~~la boîte à outils graphique~~ — egui, [ADR 0008](0008-l-interface-s-ecrit-avec-egui.md), sans attendre le prototype ;
4. ~~le chemin de capture sous macOS~~ — ScreenCaptureKit, dans l'application, [ADR 0010](0010-la-capture-se-fait-dans-l-application-par-screencapturekit-e.md) ; le prototype est retiré ;
5. ~~le moteur de reconnaissance de texte~~ — celui du système, les codes QR et l'ordre des
   lignes dans le cœur, [ADR 0039](0039-le-texte-se-reconnait-par-le-moteur-du-systeme-les-codes-qr.md) ;
6. ~~le format éditable~~ — ADR 0005 ; ~~la forme de la bibliothèque sur disque~~ —
   [ADR 0011](0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md).

Les points 3 et 6 sont réellement disputables et difficiles à défaire : chacun reçoit son
propre ADR plutôt que d'alourdir celui-ci.

## Conséquences

`scripts/verifier.sh` juge le code de l'outil — cœur, ligne de commande, application :
tests, contrôle de types pour Windows et macOS, licences des dépendances, et l'absence de
toute dépendance système dans le cœur. Ce qui touche à la capture, aux fenêtres et au
presse-papiers ne se vérifie que sur les machines d'Yves, par les essais de l'issue #8.
