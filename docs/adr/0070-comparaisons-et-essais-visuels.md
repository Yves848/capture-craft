# 0070 — Comparer des rendus et conserver les références approuvées

## Décision proposée pour essai

L’éditeur, la bibliothèque et `ccraft comparer` confient deux rendus aplatis au même calcul
du cœur. L’image de gauche donne le repère des zones et du déplacement. La zone exclue
reste visible. Une seule différence stricte impose une régression. L’absence de pixels
comparables, un conflit de règles ou un alignement douteux empêchent de conclure.

Une référence est un instantané volontaire. Chaque enregistrement crée un nouveau dossier
privé contenant les deux images aplaties, les règles et le résultat. La densité et les
dimensions font partie de l’identité de l’image, avec l’empreinte des pixels. L’application
vérifie ces données et recalcule le verdict à la réouverture. Seule une confirmation après
comparaison côte à côte change la référence active. Une exécution en ligne de commande
ne peut promouvoir de référence.

La recapture est indépendante de la dernière sélection générale. Les coordonnées ne sont
reprises que sur un écran unique de même nom, même position et mêmes dimensions. En cas de
doute, la sélection revient à l’utilisateur. Le profil Confidentiel empêche la conservation
des essais et l’écriture du rapport.

Le [format et les codes de retour](../comparaison.md) sont indépendants du document
d’annotation et des réglages. Le code 3 permet au pipeline de distinguer la régression
d’un échec technique.
