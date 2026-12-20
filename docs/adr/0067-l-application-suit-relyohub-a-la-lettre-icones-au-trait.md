# ADR 0067 — L'application suit RelyoHub à la lettre : des icônes au trait, la couleur pour ce qui est choisi

- **Date** : 2026-12-20
- **Statut** : accepté
- **Portée** : toutes les fenêtres, et les contrôles posés sur l'écran figé (`app/src/icones.rs`,
  `app/src/icones/masques.rs`, `app/src/flottant.rs`, `app/src/chrome.rs`, `app/icones/trait/`).
  Amende l'[ADR 0009](0009-les-icones-de-l-interface-se-dessinent-dans-le-code-et-s-ani.md) (des
  icônes dessinées à la main, qui s'animent),
  l'[ADR 0041](0041-la-barre-de-l-editeur-tient-sur-une-rangee-les-reglages-de-l.md) (les réglages
  en menus), l'[ADR 0058](0058-l-editeur-et-la-selection-ont-la-meme-forme-sous-les-trois-s.md)
  (aucune bande dans l'éditeur, l'image cernée d'un pointillé),
  l'[ADR 0063](0063-les-icones-des-boutons-flottants-sont-des-images-d-objets-en.md) (des objets en
  volume), l'[ADR 0065](0065-les-controles-flottants-sont-un-panneau-de-nuit-a-tuiles-te.md) (des
  tuiles teintées) et
  l'[ADR 0066](0066-toute-l-application-est-de-nuit-et-egui-dessine-ses-fenetres.md) (la barre de
  titre de l'éditeur, l'accueil en lignes).

## Contexte

L'ADR 0066 a rendu toute l'application bleu nuit. Yves l'a essayée le 2026-12-20 : « J'ai toujours
l'impression d'un visuel `bon marché` ». C'était la troisième fois, après le premier jeu d'icônes
(« ça fait vraiment cheap ») et les boutons teintés.

Les trois essais avaient été jugés sur des captures à deux pixels par point. Les écrans d'Yves n'en
ont qu'un. À cette densité :

- un objet en volume de 26 points n'est plus qu'une tache de couleurs ;
- trente tuiles teintées côte à côte font un jeu de pastilles, où rien ne ressort ;
- une icône tracée entre deux pixels pâlit et bave.

RelyoHub, la référence donnée par Yves, fait l'inverse : ses icônes sont au trait, d'un seul gris, et
la couleur y est rare.

Trois maquettes à taille réelle ont été posées dans l'issue #89, jugées à un pixel par point. Yves a
choisi la première.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **A : RelyoHub à la lettre. Des icônes au trait d'un seul gris ; la couleur pour ce qui est choisi et pour les badges des listes** | L'outil en main se voit d'un coup d'œil. Le trait reste net à un pixel par point | Les icônes en volume, faites la veille, quittent l'application | **retenue** |
| B : la même forme, des icônes au trait chacune de la couleur de sa famille | On vise une famille par sa couleur | Le bleu de ce qui est choisi se noie parmi cinq autres teintes | écartée |
| C : comme A, et les objets en volume en grand sur l'accueil | Les objets servent encore, là où ils ont la place de se lire | Deux langages d'icônes dans la même application | écartée |
| Garder les objets en volume, les retailler pour un pixel par point | Rien de perdu | À 26 pixels, un objet à lumière et à matière n'a plus assez de place pour se lire | écartée |

Restait l'origine des icônes au trait :

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| Reprendre celles de l'ADR 0009, dessinées dans le code | Rien à embarquer | Une seule grille de 20 pour toutes les tailles : le trait tombe entre deux pixels. C'est leur aspect d'origine qu'Yves avait refusé | écartée |
| **Fluent UI System Icons, de Microsoft, sous licence MIT** | Dessinées une à une en 16, 20 et 24 points, calées sur les pixels. Un seul jeu pour 55 icônes sur 56 | Une licence à joindre. Le tampon manque : il vient de Phosphor, sous licence MIT aussi | **retenue** |
| Les SF Symbols sous macOS | Les plus proches du système | Interdits ailleurs que sur les systèmes d'Apple : il faudrait deux jeux | écartée |

## Décision

**Un contrôle au repos n'a ni fond ni bord : une icône au trait, gris clair. La couleur dit une seule
chose dans les barres, « ceci est choisi », et ne sert ailleurs qu'aux badges des listes.**

- Une icône est un **masque** : la part d'encre de chaque pixel, huit fois plus fine que sa taille.
  L'application le réduit à l'une des trois tailles dessinées, le pose sur un pixel entier, et lui
  donne sa couleur à la peinture. Elle ne se montre jamais entre deux tailles.
- Le script décale d'un demi-pixel une icône dont le trait tomberait entre deux rangées.
- Les échantillons — une épaisseur, une pointe de flèche, un grain — restent dessinés par le code :
  ils montrent la valeur qu'ils règlent.
- L'éditeur a une barre dans sa tête de fenêtre ; sous macOS, elle passe sous les boutons de la
  fenêtre, comme celle des autres fenêtres. « Enregistrer » et « Copier et fermer » sont dans un menu
  accolé à « Copier ».
- Les réglages de l'outil en main flottent sur la toile, **à découvert** tant qu'ils tiennent. Faute
  de place, le reste passe dans un menu. Sur l'écran figé, ils sont sous la barre.
- Faute de place dans la barre, « Copier » perd son nom, puis les outils se replient en un menu. La
  largeur minimale de la fenêtre évite ce repli.
- L'accueil met la capture en avant, la bibliothèque et l'éditeur au-dessous, puis les quatre
  dernières captures, qu'un clic rouvre.
- Les lettres ne sont plus calées sur les pixels : ce calage les étirait d'un pixel en hauteur et les
  serrait.
- **Un rendu se juge à un pixel par point.** `scripts/captures/capturer.mjs --echelle 1` le montre.

## Conséquences

- **Ce que ça apporte** : les styles, les couleurs et les épaisseurs se prennent d'un clic au lieu de
  deux. L'application embarque 168 petits masques à la place de 32 images en couleurs.
- **Ce que ça coûte** :
  - Les icônes ne font plus le geste de leur outil au survol : seul leur gris s'éclaircit.
  - L'éditeur demande plus de largeur : 1050 points sous macOS, 970 ailleurs.
  - Sous macOS, l'éditeur n'a plus l'icône de son document dans la barre de titre, qu'on pouvait
    glisser. Le nom du fichier se lit en bulle, au bas de la fenêtre.
  - Deux jeux d'icônes extérieurs à suivre. Leur version et leur empreinte sont dans
    `scripts/icones/au-trait.py`, leurs licences jointes à chaque archive.
- **Le site** (complété le 2026-12-20, #88) : il montre l'application, donc ses icônes au trait, et
  non les objets en volume. Le script des icônes écrit aussi celles du site. Les objets en volume,
  leurs planches et leur découpe quittent le dépôt ; l'historique git les garde (`460aded`).
- **Ce qui la remettrait en cause** : une icône qu'on ne comprend pas sans sa couleur, ou un outil
  qu'on met plus de temps à trouver.
