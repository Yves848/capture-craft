# ADR 0014 — Supprimer une capture : ses trois fichiers à la corbeille, l'original d'abord

- **Date** : 2026-11-19
- **Statut** : proposé, complété par ADR 0048
- **Portée** : toute suppression d'une capture de la bibliothèque — aujourd'hui le
  gestionnaire de bibliothèque (`app/src/gestionnaire.rs`, `app/src/bibliotheque.rs`,
  issue #10), demain la ligne de commande ou un ménage — et ce qu'on fait des originaux
  dont l'image visible a disparu. Complète l'[ADR 0011](0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md).

## Contexte

Une capture vit en trois fichiers de même nom
([ADR 0011](0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md)) : l'image
aplatie à la vue, `2026-11/nom.png` ; l'image d'origine et le document à l'écart, dans
`.originaux/2026-11/`. L'image d'origine porte, sous les masques, ce que les masques
cachent.

Jusqu'à l'issue #10, rien dans l'outil ne supprimait une capture : on effaçait l'image dans
le Finder ou l'Explorateur, les seuls à la montrer. Ce geste laisse l'original et le
document dans le dossier caché, que l'utilisateur ne voit pas : **une capture qu'on croit
supprimée garde ses pixels non masqués sur le disque, et rien ne le dit**. La spécification
le veut pourtant ainsi en partie : « rien ne s'efface de soi-même » (§ 4.1).

Le gestionnaire de bibliothèque de l'issue #10 ajoute « Mettre à la corbeille ». Trois
questions se posent avec lui : où vont les fichiers, dans quel ordre, et que faire de ceux
qu'un effacement à la main a laissés derrière lui.

Une suppression peut échouer à mi-chemin — fichier verrouillé, droits, volume sans corbeille.
Ce qui reste alors sur le disque dépend de l'ordre.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| Les trois fichiers à la corbeille du système, l'original d'abord, puis le document, puis l'image visible ; arrêt au premier échec | Le geste se défait ; un échec à mi-chemin laisse l'image visible en place, donc la capture dans la bibliothèque, et l'échec se dit — la suppression se reprend, et reprend ce qui reste par le nom | La corbeille garde l'original non masqué jusqu'à ce qu'on la vide ; trois fichiers à y rechercher pour restaurer une capture entière | **retenue** |
| Effacer les trois fichiers pour de bon | Rien ne traîne nulle part, pas même dans la corbeille : la suppression tient sa promesse | Une capture effacée par erreur est perdue — un clic, une touche ; aucun gestionnaire de fichiers n'efface sans corbeille par défaut | écartée : irréversible pour le geste le plus courant |
| L'image visible d'abord, puis l'original et le document | L'ordre « naturel » : ce qu'on voit part en premier, comme dans le Finder | Un échec après la première étape laisse un original non masqué, invisible, que plus rien dans la bibliothèque ne montre — exactement la panne qu'on veut fermer | écartée : la seule panne silencieuse des trois ordres |
| Laisser les originaux orphelins tels quels | Rien à écrire ; « rien ne s'efface de soi-même » | La panne du contexte reste entière, et invisible | écartée : remplacée par un signalement, sans effacement d'office |

La troisième option était la plus tentante : c'est celle du Finder, et c'est celle qu'on
écrit sans y penser. Elle est écartée parce qu'elle est la seule dont l'échec ne se voit
pas — l'ordre retenu fait de l'image visible le témoin : tant qu'elle est là, la capture
l'est aussi pour l'utilisateur.

Sous macOS, la corbeille se remplit par `NSFileManager` (`trashItemAtURL`), pas en pilotant
le Finder : le Finder offre « Remettre » mais demande une autorisation de plus — piloter
une autre application — et joue son son ; `NSFileManager` n'offre pas toujours « Remettre »
([trash-rs, issue 14](https://github.com/ArturKovacs/trash-rs/issues/14)), on tire alors le
fichier hors de la corbeille.

## Décision

Supprimer une capture met à la corbeille du système, dans cet ordre et en s'arrêtant au
premier échec, son image d'origine, son document, puis son image visible, chacun retrouvé
par son nom au moment de la suppression ; et le gestionnaire signale les captures dont
l'image visible a disparu, en offrant de la restaurer ou de mettre le reste à la corbeille,
sans jamais rien effacer de lui-même.

## Conséquences

- **Ce que ça coûte** : la corbeille garde l'original, ce que cachaient les masques
  compris, jusqu'à ce qu'on la vide — comme elle garderait tout fichier jeté. Restaurer une
  capture demande d'y retrouver trois fichiers, dont deux portent le même nom. Une
  dépendance de plus, `trash` (MIT), sur les trois systèmes. Sous Windows, un volume sans
  corbeille fait demander au système s'il faut effacer pour de bon.
- **Ce que ça ferme** : toute suppression future — ligne de commande, ménage par lot —
  suit le même ordre et passe par la corbeille ; effacer pour de bon demanderait un geste
  distinct, nommé comme tel.
- **Ce qui la remettrait en cause** : qu'on veuille un effacement sûr de l'original —
  une capture d'un secret qu'il faut faire disparaître du disque, corbeille comprise. Ce
  serait un geste à part, sous un nouvel ADR, pas un changement de celui-ci.
