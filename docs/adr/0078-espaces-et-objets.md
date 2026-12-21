# 0078 — Les propriétés suivent le document, les panneaux suivent l’écran

## Ce qui accompagne l’image

Les [propriétés des objets](../format-document.md#les-propriétés-des-objets--version-11)
sont facultatives dans la version 11 du document. La position dans la liste
distingue deux annotations identiques. Une insertion, une suppression, un
changement d’ordre, une découpe et un assemblage remettent les rangs en
correspondance. Chaque morceau assemblé reçoit ses propres numéros de groupe.
L’historique conserve la pile et ses propriétés ensemble. Pour aligner ou
répartir un groupe, l’éditeur utilise le rectangle qui contient ses membres.

Le moteur dessine la pile visible, y compris dans une loupe ou sous le voile
d’un projecteur. Une modification de cette pile impose une nouvelle revue
de l’illustration. Les noms et les verrous ne changent aucun pixel. Les masques
ne peuvent porter aucune de ces propriétés. Le bouton de repérage dessine
leurs contours dans la vue de l’éditeur uniquement.

## Ce qui appartient au poste

Express, Documentation, Confidentiel, Comparaison, Studio et Personnalisé
ont chacun leur disposition de départ. Le menu d’un panneau permet de
l’ancrer, le redimensionner ou le fermer sans glisser. Quand la place manque,
les panneaux ouverts partagent une zone temporaire. Le mode Concentration
cache les panneaux et garde la vue de départ en mémoire. Le document et son
historique restent ouverts.

`espaces.json`, à côté de la configuration, contient uniquement la version 1,
les empreintes de 24 configurations d’écran au plus et les valeurs de disposition.
La clé combine dimensions, densité et, si elle est disponible, la sortie Hyprland,
le périphérique Windows ou la position de l’écran macOS. Deux écrans identiques
sans identifiant distinct peuvent partager la même disposition. Une résolution,
une échelle ou une position différente peut ouvrir une nouvelle disposition.

Les dimensions sont bornées à la lecture et adaptées à la fenêtre au dessin.
Un fichier invalide, inconnu ou modifié ailleurs est préservé. Les changements
restent alors temporaires. Une session confidentielle suspend les écritures.
Changer d’espace ne change jamais le profil ni la protection de la capture.
La palette appelle les mêmes commandes que l’éditeur, y compris la
[vérification du partage](0069-controle-du-partage.md).

Le [parcours d’essai](../../essai/A-ESSAYER.md) utilise des données fictives.
