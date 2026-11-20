# ADR 0023 — La zone d'un masque : rectangle, ellipse ou contour sur la grille des pixels, couverte par le centre des pixels

- **Date** : 2026-11-20
- **Statut** : proposé
- **Portée** : ce que le format du document dit de la zone d'un masque
  (`ZoneMasque`, `coeur/src/document.rs`), la règle qui décide des pixels couverts
  (`coeur/src/masque.rs`), et ce que l'éditeur doit produire quand on trace une zone. Le
  motif posé dans la zone est l'objet de
  l'[ADR 0022](0022-la-pixelisation-lit-ce-qu-elle-couvre-l-aplat-et-la-mosaique.md).

## Contexte

L'issue #20 demande que la sélection d'un masque puisse être « rectangulaire, lasso,
ellipse ou libre ». Jusqu'ici, la zone d'un masque est un rectangle de pixels entiers,
`{ "x", "y", "largeur", "hauteur" }` ; le type `RectPx` l'impose parce qu'« un pixel couvert
à moitié garderait la moitié de l'image d'origine » (`coeur/src/geometrie.rs`). La version 1
du format est figée par la 0.1.0 ; la version 2 est ouverte
([ADR 0017](0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md)).

Une ellipse ou un contour quelconque ne suit pas la grille : leur bord coupe des pixels.
Il faut une règle qui décide, pour chacun, s'il est couvert en entier ou pas du tout — et la
même sur toutes les machines, parce qu'un pixel qui changerait de camp d'une version à
l'autre laisserait voir un morceau de ce que l'utilisateur a masqué. Deux cas sont pièges :

- un contour tracé à main levée se croise presque toujours ; la règle pair-impair, celle par
  défaut de bien des bibliothèques de dessin, laisse **découvert** ce que le tracé entoure deux
  fois — un trou dans le masque, sans que rien ne le signale ;
- un pixel dont le centre tombe exactement sur le bord : un calcul en flottants le range d'un
  côté ou de l'autre selon l'ordre des opérations.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Trois zones : le rectangle de la version 1, inchangé ; `{ "ellipse": { x, y, largeur, hauteur } }`, inscrite dans son rectangle ; `{ "contour": [[x, y], …] }`, polygone fermé. Sommets et rectangles sur la grille, en entiers. Un pixel est couvert si son centre est dans la zone ou sur son bord ; un contour couvre ce qu'il entoure au moins une fois (enroulement non nul). Le tout calculé en entiers, sans arrondi** | Un masque rectangulaire s'écrit toujours en version 1 ; l'ellipse se rouvre et se redimensionne comme une ellipse ; un lasso qui se croise ne s'ouvre jamais ; la même couverture partout, prouvée contre un calcul pixel par pixel | Trois formes à rendre, valider, déplacer et toucher dans l'éditeur ; un contour à main levée perd ce qu'il avait de plus fin que le pixel | **retenue** |
| Couvrir tout pixel que la zone touche, même d'un coin | Plus prudent : la zone déborde plutôt qu'elle ne laisse | Une ellipse ou un lasso grossit d'un pixel tout autour ; et la prudence est déjà ailleurs : l'éditeur montre le masque par le même rendu que l'export (ADR 0004), on voit donc exactement les pixels couverts | écartée : déforme la zone sans rien protéger de plus |
| L'ellipse comme un contour à beaucoup de sommets | Une seule forme courbe de moins dans le format | Une ellipse de 64 sommets ne se redimensionne plus comme une ellipse ; l'approximation dépend du nombre de sommets, qu'il faudrait figer | écartée : la forme que l'utilisateur a choisie se perd au premier enregistrement |
| Sommets en flottants, comme les traits du crayon | Le contour garde le tracé tel que la main l'a fait, au zoom près | Le pixel dont le centre est sur le bord change de camp selon l'arithmétique ; il faut alors une tolérance, donc une décision de plus à figer | écartée : un masque se décide au pixel, la précision en deçà ne sert qu'à rendre la règle fragile |
| Garder dans le document les pixels couverts, en bandes ou en image | Aucune règle de couverture à figer : la zone *est* sa couverture | Le document « ne contient aucun pixel » (ADR 0005) ; un masque ne se reforme plus, il grossit le fichier à la taille de la zone | écartée : contraire au format, pour une règle qui se fige en quelques lignes |
| La règle pair-impair pour les contours | La plus répandue, et ce qu'on voit en remplissant un tracé dans la plupart des logiciels | Ce qu'un tracé croisé entoure deux fois reste découvert : la panne silencieuse décrite plus haut | écartée |

## Décision

La zone d'un masque est un rectangle `{ x, y, largeur, hauteur }`, une
`{ "ellipse": { x, y, largeur, hauteur } }` inscrite dans son rectangle, ou un
`{ "contour": [[x, y], …] }` d'au moins trois sommets, fermé, en entiers sur la grille des
pixels ; un pixel est couvert si et seulement si son centre est dans la zone ou sur son bord,
selon l'enroulement non nul pour un contour, et le cœur le décide en arithmétique entière.
L'ellipse et le contour demandent la version 2 du format ; une zone qui ne couvre aucun pixel
de l'image est refusée.

## Conséquences

- **Ce que ça coûte** : la zone n'est plus un rectangle partout où on la lit — boîte de
  sélection (`englobant`), déplacement, test du clic dans l'éditeur. La règle du centre vaut
  pour le rendu, et la garde de la couverture la compare, sur des zones tirées au hasard, à un
  calcul pixel par pixel (`le_balayage_couvre_les_pixels_dont_le_centre_est_dans_la_zone`) :
  c'est ce test, et non la lecture du balayage, qui la tient.
- **Ce que ça coûte aussi** : un lasso tracé à fort zoom s'arrondit au coin de pixel le
  plus proche. Un contour à main levée peut compter des milliers de sommets ; le balayage en
  table d'arêtes actives le rend en temps proportionnel aux lignes de la zone et aux côtés
  qu'elles croisent (4 000 sommets sur une image de 5 120 × 2 880 : quelques millisecondes de
  plus qu'un rectangle), mais le document grossit d'autant.
- **Ce que ça ferme** : changer la règle — le bord exclu, l'enroulement, l'inscription de
  l'ellipse — change les pixels couverts dans les documents existants ; une fois la version 2
  figée, c'est une nouvelle version. Une zone courbe (Bézier) ou percée (contour avec trous)
  serait une quatrième forme.
- **Ce qui la remettrait en cause** : un besoin de masques dont le bord suit autre chose que
  la grille de l'image — une capture affichée et masquée à une autre échelle que ses pixels,
  ou un masque qui doive survivre à un redimensionnement de l'image.
