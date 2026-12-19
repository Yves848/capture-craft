# ADR 0062 — Les boutons flottants sont opaques, et leurs icônes en couleurs

- **Date** : 2026-12-19
- **Statut** : remplacé par [ADR 0063](0063-les-icones-des-boutons-flottants-sont-des-images-d-objets-en.md)
- **Portée** : les boutons de l'éditeur, de la sélection et de l'annotation sur l'écran
  (`app/src/flottant.rs`, `app/src/selection.rs`) et leurs icônes (`app/src/icones/vives.rs`).
  Amende l'[ADR 0009](0009-les-icones-de-l-interface-se-dessinent-dans-le-code-et-s-ani.md) (le
  trait d'une seule encre),
  l'[ADR 0058](0058-l-editeur-et-la-selection-ont-la-meme-forme-sous-les-trois-s.md) (des teintes
  qui ne viennent que du système) et
  l'[ADR 0060](0060-l-annotation-se-fait-sur-l-ecran-fige-et-la-capture-n-en-gar.md) (des
  contrôles translucides).

## Contexte

L'issue #87, après l'essai de l'annotation sur l'écran : la superposition est très bien, mais les
boutons sont ternes et peu visibles ; il faut les colorer si besoin, et leur faire de vraies
icônes, vives et colorées.

Le code dit pourquoi ils le sont :

- le fond d'un bouton était le chrome du système voilé de 4 % d'encre, son bord un gris : aucune
  couleur, sauf « Copier » ;
- sur l'écran figé, ce fond était à 78 %. Il prenait la teinte du voile, donc celle de ce dont il
  devait se détacher ;
- l'icône était un trait de 1,5 sur 18 points, de la même encre pour les seize outils : on les
  distinguait en lisant chaque dessin.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Des boutons opaques, teintés et bordés de la couleur de leur icône ; des icônes pleines, en plusieurs couleurs, dessinées dans le code** | On vise un outil par sa couleur. Le bouton se détache de tout écran, clair ou sombre. Le geste au survol reste | Huit couleurs qui ne sont pas celles du système, à tenir lisibles dans six jeux de teintes ; une icône nouvelle demande un dessin en aplats | **retenue** |
| Les mêmes icônes au trait, colorées | Une ligne à changer par icône | Un trait de 1,5 porte trop peu de couleur pour être vif, et l'issue demande de nouveaux dessins | écartée |
| Des images, SVG ou PNG, dans un dossier d'icônes | Un graphiste les remplace sans toucher au code | Une dépendance pour les lire, deux versions par thème, et plus de geste au survol (ADR 0009) | écartée |
| Des boutons pleins de leur couleur, icône blanche | Le plus voyant | Seize pavés saturés devant l'image annotée ; l'outil en main et « Copier » ne se verraient plus | écartée |
| Garder les boutons translucides, avec une icône colorée | On voit l'écran à travers eux | Le contraste du bouton dépend de ce qu'il couvre, la cause même du défaut | écartée |

## Décision

**Un bouton flottant est opaque, teinté et bordé de la couleur de son icône ; son icône est un
petit objet plein, en plusieurs couleurs, dessiné dans `app/src/icones/vives.rs`.**

- Huit couleurs, chacune en deux valeurs de trait, claire et sombre. Deux outils voisins n'ont
  jamais la même.
- **La couleur aide, elle ne dit rien à elle seule.** L'outil en main se reconnaît à un bord
  d'encre deux fois plus épais ; sur l'écran figé, un anneau du chrome l'entoure. Un bouton éteint
  n'a plus de couleur.
- **« Copier » reste seul plein de l'accent.** Son icône y est de l'encre posée sur l'accent.
- Un réglage — épaisseur, style, forme — garde son dessin au trait, dans la couleur de son outil.
- Sur l'écran figé, une ombre détache chaque bouton. Les pastilles de texte, le voile, la zone et
  ses poignées ne changent pas : c'est ce que l'issue dit très bien.
- La bibliothèque, les réglages, l'accueil, la vignette et les menus gardent les icônes au trait
  d'`icones.rs`.

## Conséquences

- **Ce que ça coûte** :
  - L'image de l'utilisateur n'est plus la seule chose vive de l'écran.
  - Certains outils ont deux dessins : au trait dans un menu ou la bibliothèque, en couleurs sur
    un bouton. En changer un sans l'autre ne casse aucun test.
  - On ne voit plus ce que la barre couvre. **Espace** tenu l'efface (ADR 0060).
  - Une couleur nouvelle doit passer les planchers dans les six jeux : 4,5:1 pour le texte, 3:1
    pour le trait de l'icône, 2:1 entre le bouton et tout gris de l'écran.
- **Ce que ça ferme** : des boutons qui ne prennent leurs couleurs qu'au système.
- **Ce qui la remettrait en cause** : un essai où la barre distrait de l'image qu'on annote. On
  baisserait d'abord la teinte des fonds, qui tient en deux nombres dans `flottant::teinte`.
