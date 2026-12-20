# ADR 0063 — Les icônes des boutons flottants sont des images d'objets en volume

- **Date** : 2026-12-19
- **Statut** : remplacé par [ADR 0067](0067-l-application-suit-relyohub-a-la-lettre-icones-au-trait.md), amendé avant lui par ADR 0065
- **Portée** : les boutons de l'éditeur, de la sélection et de l'annotation sur l'écran
  (`app/src/flottant.rs`, `app/src/selection.rs`), leurs icônes (`app/icones/`,
  `app/src/icones/images.rs`) et leur découpe (`scripts/icones/decouper.py`). Remplace
  l'[ADR 0062](0062-les-boutons-flottants-sont-opaques-et-leurs-icones-en-couleu.md). Amende
  l'[ADR 0009](0009-les-icones-de-l-interface-se-dessinent-dans-le-code-et-s-ani.md) (des icônes
  dessinées dans le code, et leur geste), pour ces boutons seulement.

## Contexte

L'ADR 0062 avait donné à chaque bouton la couleur de son icône, et à chaque icône un dessin en
aplats, écrit dans le code. À l'essai, le jour même, Yves l'a refusé : « ça fait vraiment *cheap* »,
je veux des icônes de qualité, quitte à les faire générer.

Deux causes se voient sur les captures :

- les dessins sont faits de primitives — disques, rectangles, dégradés à deux teintes. Ni la
  matière ni la lumière d'une icône d'application n'en sortent, même en y passant du temps ;
- seize fonds et seize bords de couleurs différentes font une guirlande, où l'icône se perd.

Trois jeux ont été générés, montés dans la barre à leur taille réelle, et soumis à Yves avant tout
code : A, des objets en volume ; B et C, deux autres styles. Il a choisi A.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Des images générées, une par thème, découpées par un script et embarquées ; des boutons neutres** | La qualité d'une icône d'application. La couleur ne vient que d'elle | Des fichiers binaires dans le dépôt. Un outil ajouté demande une image du même style. Le geste de chaque outil se perd | **retenue** |
| Reprendre les dessins du code | Le geste reste, rien d'embarqué | C'est ce qui vient d'être refusé | écartée |
| Un jeu d'icônes existant, libre | De la qualité tout de suite, des outils nouveaux déjà dessinés | Les outils propres à l'annotation — projecteur, masquage, repère numéroté — seraient à dessiner à côté, dans un style emprunté. Aucun inventaire n'a été fait | écartée |
| Une seule image pour les deux thèmes | Moitié moins de fichiers | Un curseur ou un outil de rognage graphite ne se voit pas sur un bouton anthracite | écartée |
| Laisser la carte graphique réduire une grande image | Pas de code de réduction | Entre 24 et 72 pixels, une texture de 128 se crénelle ou se brouille | écartée |

## Décision

**L'icône d'un bouton flottant est une image d'objet en volume, en deux versions, claire et
sombre, dans `app/icones/` ; le bouton, opaque, est neutre, et l'accent n'y marque que l'outil en
main.**

- L'application réduit chaque image à la taille exacte, en pixels de l'écran, où elle la montre, et
  garde la texture.
- Le bouton a le chrome du système et un bord de son encre. L'outil en main a un bord d'accent deux
  fois plus épais, sur un fond à peine teinté : il se voit aussi sans distinguer les couleurs.
- « Copier » reste seul plein de l'accent.
- Au survol, l'icône se soulève un peu. Éteinte, elle perd sa couleur et s'efface.
- Un réglage — épaisseur, style, forme — garde son dessin au trait, dans l'encre du système.
- De l'ADR 0062 restent l'opacité des boutons et leur ombre sur l'écran figé.
- La bibliothèque, les réglages, l'accueil, la vignette et les menus gardent les icônes au trait
  d'`icones.rs`.

## Conséquences

- **Ce que ça coûte** :
  - Un outil nouveau demande une image du même style : il faut la générer, avec une planche comme
    référence, et la découper. `chaque_outil_a_son_image` refuse un outil sans la sienne.
  - Environ un mégaoctet de plus dans l'exécutable, et les planches dans le dépôt.
  - Le geste propre à chaque outil, dont l'ADR 0009 faisait la signature de l'application, ne
    reste qu'ailleurs que sur ces boutons.
  - Une image générée ne se retouche pas d'un nombre dans le code.
- **Ce que ça ferme** : changer la couleur d'une icône pour l'accorder au système.
- **Ce qui la remettrait en cause** : un essai où les objets distraient de l'image qu'on annote, ou
  des outils nouveaux qu'on n'arrive plus à générer dans ce style.
