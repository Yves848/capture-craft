# ADR 0031 — Une fenêtre capturée reçoit d'office un cadre : ses coins, un fond transparent, une ombre

- **Date** : 2026-11-20
- **Statut** : proposé
- **Portée** : le rangement d'une capture prise en mode fenêtre (issue #41) —
  `app/src/chaine.rs` (`ranger_la_zone`), `app/src/cadres.rs` (`de_fenetre`),
  `app/src/capture/geometrie.rs` (`fenetre_a_detourer`) — et la configuration, qui passe en
  version 5 (`fenetres_detourees`). Complète l'[ADR 0013](0013-la-capture-d-une-fenetre-se-decoupe-dans-l-ecran-fige.md)
  sans changer sa décision : la fenêtre se découpe toujours dans l'écran figé.

## Contexte

Retour d'Yves sur la 0.5.0 : « Visuellement, on ne s'est pas rapproché de CleanShot X. » Une
fenêtre capturée par CleanShot X, comme par ⇧⌘4 puis Espace, sort aux coins transparents et
avec son ombre. Chez nous, l'ADR 0013 en a fait le prix de l'écran figé : la découpe est le
rectangle de la fenêtre, et ses coins arrondis gardent le bureau qui est derrière.

Le document sait déjà encadrer une image (issue #18) : coins arrondis, ombre portée, fond
absent — transparent —, la marge de l'ombre ajoutée d'elle-même. L'éditeur en fait ses
styles ; l'image visible, la copie et l'export le rendent ; l'original ne le connaît pas.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un cadre du document, posé au rangement** : coins arrondis au rayon des fenêtres du système, sans fond, avec une ombre | Ce qui existe déjà le rend partout où l'image sort ; l'éditeur le change ou le retire ; l'original reste la découpe de l'écran ; aucun changement du format du document | Les coins sont ceux que l'outil suppose, pas ceux que le système a dessinés ; une fenêtre aux angles droits — maximisée, plein écran — en perdrait si on ne l'écartait pas | **retenue** |
| Capturer la fenêtre seule, par le système, avec ses coins et son ombre | Les coins et l'ombre mêmes du système, la fenêtre découverte | Ce que l'ADR 0013 a écarté : une seconde capture, après l'écran figé, et deux chemins natifs qu'aucun test ne garde. Sous Windows, la capture d'une fenêtre n'a pas d'ombre | écartée, pour les raisons de l'ADR 0013 |
| Arrondir les coins dans les pixels de l'original | Un fichier qui se suffit | Irréversible : le bureau des coins est perdu, et l'éditeur ne peut plus le rendre | écartée |

## Décision

Une fenêtre prise en mode fenêtre est rangée avec un cadre : `Bord::Arrondi` au rayon des
fenêtres du système, sans fond, et une ombre noire à 40 %, de 32 points de flou et 12 de
chute. Les mesures sont en points, converties en pixels par la densité de la capture.

- **Le rayon** : 16 points sous macOS — relevé sur macOS 27, `_cornerRadius` des fenêtres
  titrées, avec ou sans barre d'outils —, 8 sous Windows 11 — `DWMWCP_ROUND` —, 12 ailleurs.
- **Ce qui ne se détoure pas** : une zone tracée, même sur une fenêtre ; une fenêtre que le
  bord de son écran coupe, dont la découpe n'a plus ses coins ; une fenêtre qui couvre son
  écran de gauche à droite depuis le haut — plein écran, maximisée —, aux angles droits.
- **Le réglage** : « Détourer les fenêtres capturées », activé par défaut. Le défaut ne
  s'écrit pas ; seul le refus s'écrit, en version 5 de la configuration, que la 0.5.0 refuse.

## Conséquences

- **Ce que ça coûte** :
  - L'image visible d'une fenêtre est plus grande que la fenêtre, de la marge de l'ombre, et
    ses coins sont transparents. Le PNG le porte ; la copie aussi.
  - Une fenêtre aux angles droits qui ne couvre pas son écran — une fenêtre ancrée sur une
    moitié de l'écran sous Windows 11 — perd quelques pixels à chaque coin. L'éditeur retire
    le cadre ; l'original les a.
  - L'éditeur reconnaît ce cadre comme son style *Ombre* : il le garde tel qu'écrit tant
    qu'on ne touche pas à ses réglages, et le remplace par le style dès qu'on y touche.
- **Ce qui reste incertain** :
  - Rien n'a été vu sur l'écran du Mac ni sur celui du PC.
  - Les coins de macOS suivent une courbe continue ; ceux du cadre, un arc de cercle. Au
    même rayon, un liseré du bureau peut rester aux coins, ou un peu de la fenêtre partir.
  - Toutes les fenêtres n'ont pas le rayon des fenêtres titrées : un panneau, une fenêtre
    d'application qui dessine son propre cadre.
  - Sous Windows, une application qui ignore la transparence de l'image copiée peut montrer
    les coins et l'ombre sur du noir.
- **Ce qui la remettrait en cause** :
  - Un liseré ou des coins rognés visibles aux essais d'Yves : le rayon se règle, ou la courbe
    du cadre prend celle du système.
  - Une capture native de la fenêtre seule, si elle venait en plus (ADR 0013) : elle aurait
    ses propres coins et ne recevrait pas ce cadre.
