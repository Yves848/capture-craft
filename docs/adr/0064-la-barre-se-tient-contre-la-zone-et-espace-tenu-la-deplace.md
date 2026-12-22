# ADR 0064 — La barre se tient contre la zone, et Espace tenu déplace la zone

- **Date** : 2026-12-20
- **Statut** : accepté
- **Portée** : la place des contrôles sur l'écran figé (`app/src/flottant.rs`,
  `app/src/selection.rs`, `app/src/appli/sur_l_ecran.rs`) et la touche Espace dans la sélection et
  pendant l'annotation. Amende l'[ADR 0058](0058-l-editeur-et-la-selection-ont-la-meme-forme-sous-les-trois-s.md)
  (les modes en haut de l'écran),
  l'[ADR 0060](0060-l-annotation-se-fait-sur-l-ecran-fige-et-la-capture-n-en-gar.md) (la barre au
  bord de l'écran, ce que fait Espace) et
  l'[ADR 0050](0050-dans-la-selection-la-souris-prend-au-relache-le-clavier-a-en.md) (Espace passe
  à la fenêtre).

## Contexte

La barre d'annotation se tenait au bord de l'écran, en haut ou en bas. Sur un grand écran, une
petite zone en est à plus de mille points : chaque changement d'outil est un aller-retour. L'issue
#87 demande que les boutons restent proches de la zone, et que la zone se déplace comme elle se
retaille — par exemple en tenant Espace.

Espace servait déjà, de deux façons :

- dans la sélection, elle passe au mode fenêtre, comme après ⇧⌘4 sous macOS. Pressée pendant un
  tracé, elle le jetait sans rien dire ;
- pendant l'annotation, tenue, elle efface les contrôles pour montrer ce qu'ils couvrent, et l'on
  pouvait y annoter.

## Options pesées

**La place de la barre**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Contre la zone : dessous, sinon dessus ; en haut de l'écran si la zone en prend toute la hauteur** | Le trajet le plus court, sans rien couvrir de la zone | La barre change de place avec la zone | **retenue** |
| Au bord de l'écran, une barre qu'on peut traîner | La place que chacun préfère | Un geste de plus à chaque capture, la zone n'étant jamais au même endroit | écartée |
| Près du pointeur | Encore plus court | Elle couvrirait ce qu'on annote, et bougerait sans cesse | écartée |

**Ce que fait Espace**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Tenue, elle déplace la zone : pendant le tracé, sur une zone posée, pendant l'annotation** | Le geste de macOS pendant le tracé ; le même partout ; ce que l'issue propose | Pendant l'annotation, on n'annote plus sous la barre en tenant Espace | **retenue** |
| Une autre touche, et Espace inchangée | Rien ne se perd | Deux touches pour deux gestes voisins ; celle de macOS ne marcherait pas | écartée |
| Un glisser dans la zone, avec l'outil « Sélection » | Aucune touche à connaître | Ce glisser choisit déjà ce qu'on a annoté | écartée |

## Décision

**Dès qu'il y a une zone, la barre se tient contre elle, et Espace tenu la déplace, d'où que parte
le glisser.**

- La barre est centrée sur la zone et reste dans l'écran. Elle s'efface pendant qu'on déplace ou
  qu'on retaille la zone, et reparaît au relâché, à sa nouvelle place. Les tampons et le masquage
  assisté s'ouvrent aussi contre la zone, jamais sous la barre.
- Sans zone encore tracée, les modes restent en haut de l'écran.
- Pendant le tracé, Espace tenue, la zone suit le pointeur à taille égale ; relâchée, le tracé
  reprend.
- Sur une zone posée, le glisser la laisse posée. **W** mène toujours à la fenêtre ; Espace n'y mène
  que sans zone.
- Pendant l'annotation, le déplacement vaut pour tous les outils et s'annule. Les annotations
  restent où elles sont sur l'écran : elles montrent quelque chose de lui.
- Un écran gardé entier n'a nulle part où aller : Espace tenu, on y annote sous la barre, comme avant.

## Conséquences

- **Ce que ça coûte** :
  - Une zone haute comme l'écran, sans en avoir toute la largeur, a la barre sur elle, et Espace ne
    permet plus d'annoter dessous. Il faut commencer le trait à côté.
  - La barre n'est plus au même endroit d'une capture à l'autre.
  - Sous Linux, une touche tenue coupe le pavé tactile : Hyprland le garde actif le temps de la
    capture (#241, [ADR 0057](0057-la-capture-sous-linux-se-fait-sous-hyprland-qui-mene-nos-fen.md)).
    Une paume posée sur le pavé pendant qu'on écrit une annotation peut donc bouger le pointeur.
- **Ce que ça ferme** : un autre emploi d'Espace sur l'écran figé.
- **Ce qui la remettrait en cause** : un besoin fréquent d'annoter sous la barre ; il faudrait
  alors pouvoir l'écarter.
