# ADR 0037 — Le projecteur, la loupe, la bulle et le fond dégradé : la version 4 du format

- **Date** : 2026-11-21
- **Statut** : proposé
- **Portée** : quatre ajouts au document (issue #44) — leurs champs (`coeur/src/document.rs`,
  `coeur/src/cadre.rs`), leur rendu (`coeur/src/rendu.rs`, `coeur/src/projecteur.rs`,
  `coeur/src/loupe.rs`, `coeur/src/texte.rs`), leur boîte (`coeur/src/boite.rs`), et
  l'éditeur qui les pose (`app/src/modele.rs`, `app/src/cadres.rs`). Ouvre la version 4 du
  format, selon l'[ADR 0017](0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md).

## Contexte

L'issue #44 demande de quoi faire d'une capture une page de notice, de guide ou de manuel.
Les deux outils de référence ont, et Capture-Craft n'avait pas :

- le **projecteur**, qui assombrit tout sauf ce qu'on montre — CleanShot X, en rectangle ou
  en ellipse ([analyse](../analyse/cleanshot-x-application.md), § « L'éditeur ») ;
- la **loupe**, qui agrandit un détail trop petit pour se lire — Snagit
  ([analyse](../analyse/snagit.md), § « Inventaire ») ;
- la **bulle**, un texte qui désigne — Snagit, « l'outil Étape et les bulles », deuxième de
  ses points forts ;
- le **fond dégradé** sous la capture — CleanShot X, et Snagit sous macOS.

Le document dit tout ce qui se dessine, et il n'y a qu'un rendu
([ADR 0004](0004-un-coeur-sans-dependance-systeme-et-un-seul-rendu.md)). La 0.6.0 a figé la
version 3 : tout ajout ouvre la version 4. La loupe est la première annotation, après la
pixelisation, à **lire** l'image. Elle tombe donc sous la règle des masques : ce qu'un aplat
ou une mosaïque couvre ne sort jamais (spécification, § 5.3).

## Options pesées

**Le voile des projecteurs.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un seul voile pour tous, posé à la place du premier projecteur de la liste, percé de l'union de leurs zones ; des voiles différents sont refusés** | Deux projecteurs éclairent deux endroits. Ce qui est dessiné après le premier — flèches, bulles — reste vif | L'ordre de la liste compte : l'éditeur range les projecteurs en tête. Un projecteur peint hors de sa boîte. Deux densités dans une image sont impossibles | **retenue** |
| Chaque projecteur pose son voile | Une annotation indépendante de toutes les autres, comme les autres | Le second voile recouvre le trou du premier : deux projecteurs n'en éclairent qu'un, et le reste fonce deux fois | écartée |
| Un champ du document à part, comme le cadre | Un effet d'ensemble, hors de la liste ; pas d'ordre à régler | Ce qui doit rester vif au-dessus du voile ne se dirait plus, et l'éditeur devrait choisir, déplacer et annuler ses zones hors des annotations | écartée |

**Ce que lit la loupe.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **La toile à sa place dans la liste, sans le voile, les aplats et mosaïques qui la suivent posés d'abord ; chaque pixel agrandi en un carré entier** | Elle agrandit aussi ce qu'on a dessiné avant elle, et montre son détail net même hors des projecteurs. Les octets sont les mêmes partout, et une interface reste nette | Le rendu tient une seconde toile, sans voile, dès qu'une loupe suit le premier projecteur. Tout ce qui suit le voile s'y dessine aussi, masques compris | **retenue** |
| La toile telle quelle, voile compris | Une seule toile ; c'était la première version écrite | Vue à l'écran : le détail agrandi sort assombri, à côté d'un voile qui devait le mettre en avant | écartée |
| L'image d'origine, sans les annotations | Rien à enchaîner | Elle montrerait en grand ce que les masques posés avant elle cachent | écartée |
| Un agrandissement lissé, bilinéaire | Plus doux sur une photo | Des flottants dont l'arrondi varie d'une machine à l'autre ; un texte d'interface flou | écartée |

**La bulle.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **`pointe` sur un texte qui a un fond** ; la queue s'unit au fond en un seul chemin | Une annotation : la bulle se déplace, se choisit, se restyle d'un geste. Le texte garde ses règles, police et refus compris | Une pointe sans fond est refusée. La proportion de la base de la queue (0,42 de la taille) est figée par la version 4 | **retenue** |
| Un type `bulle` à part | Le nom dit l'objet | Tous les champs et toutes les règles du texte en double | écartée |
| Un texte encadré et une flèche | Rien de nouveau dans le format | Deux annotations qui ne bougent pas ensemble, et une flèche qui ne part plus du fond quand le texte grandit | écartée |

**Le fond dégradé.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un champ `degrade` du cadre, exclusif de `fond` : 2 à 4 couleurs également espacées, 4 sens, calcul en entiers, trame de Bayer 8 × 8** | Le `fond` de la version 2 ne change pas de type. Mêmes octets partout, et pas de bandes sur un dégradé lent | Le sens se choisit parmi quatre, sans angle libre ni arrêts placés à la main | **retenue** |
| `fond` qui accepte une couleur ou un dégradé | Un seul champ | Un champ de la version 2 changerait de forme selon sa valeur : la version requise se lirait dans la valeur, et l'erreur d'un `fond` mal écrit deviendrait vague | écartée |
| Un angle en degrés | Tous les sens | Il faut sinus et cosinus, dont l'arrondi n'est pas le même sur toutes les machines | écartée |
| Sans trame | Plus simple | Sur 1 000 pixels, un dégradé entre deux couleurs proches avance d'un cran tous les dix pixels : des bandes visibles | écartée |

**La configuration** n'est pas étendue. Le fond dégradé se pose dans l'éditeur, mais ne
devient pas un cadre posé d'office : la configuration ne connaît pas `degrade`. La version 6
qu'ouvre l'[ADR 0035](0035-un-prereglage-est-un-raccourci-un-mode-et-des-actions-qui-remplacent-celles-de-chaque-capture.md)
pour les préréglages pourrait l'accueillir ; ce n'est pas fait ici, rien ne le presse.

## Décision

La version 4 du format ajoute deux annotations, `projecteur` et `loupe`, et deux champs
facultatifs, `texte.pointe` et `cadre.degrade`. Chacun n'est écrit que quand il sert, et un
document reste dans la plus ancienne version qui le contient. Tous les projecteurs partagent
un voile, posé au premier d'entre eux. La loupe lit la toile sans ce voile, et après les
aplats et les mosaïques qui la suivent. Une bulle est un texte à fond qui a une pointe. Un
dégradé remplace le fond uni du cadre, sans s'y ajouter.

## Conséquences

- **Ce que ça coûte** :
  - Une seconde toile de la taille de l'image, le temps du rendu, quand une loupe suit un
    projecteur.
  - L'éditeur insère chaque projecteur en tête, donne au suivant le voile des précédents, et
    change le voile de tous quand on règle la densité de l'un.
  - La boîte d'un projecteur est sa zone, alors qu'il peint l'image entière : c'est la seule
    annotation dans ce cas, et `boite.rs` le dit.
  - `Annotation::version_requise` doit nommer `pointe` à la main : aucun `match` ne l'y
    oblige. Il en va de même du décalage d'une annotation accolée
    ([ADR 0036](0036-une-capture-accolee-a-une-autre-fait-une-nouvelle-image-d-origine.md)) :
    un `Texte { position, .. }` laissait la pointe à sa place.
  - **L'assemblage** (ADR 0036) promet que le document accolé se rend comme les deux captures
    rendues côte à côte. Le voile partagé l'aurait rompue : celui d'une capture aurait voilé
    l'autre, et la marge. Chacune garde donc son voile sur elle seule — des zones
    rectangulaires, ajoutées à la fin, éclairent la capture sans projecteur et la marge, et ce
    que la pièce posait avant son premier projecteur passe devant le reste de la base. Deux
    voiles différents ne font pas un document : la pièce prend celui de la base, et l'éditeur
    comme `ccraft` le disent, comme pour son cadre. Ces zones se voient dans l'éditeur : ce
    sont des projecteurs comme les autres. **Le piège** : le format ne les marque pas. Qui
    supprime ensuite le projecteur de la capture garde le voile — ces zones le portent encore
    —, et il couvre d'un coup toute la capture. Il couvre même ses flèches et ses bulles : il
    se pose désormais à la première zone ajoutée, en fin de liste. Il faut supprimer ces
    zones aussi, et rien ne le dit à l'écran. Vu par `ccraft` sur l'essai accolé, le
    2026-11-21 ; relevé par la voie #37.
- **Ce que ça ferme** :
  - deux densités de voile dans une image ;
  - un dégradé d'angle quelconque ;
  - une loupe lissée ;
  - une bulle sans fond.

  Chacun demanderait une version 5 du format.
- **Ce qui reste incertain** :
  - Les quatre ajouts n'ont été vus que sur un écran virtuel du P720 : rien encore sur l'écran
    du Mac ni sur celui du PC.
  - La saisie d'une bulle au clavier n'a pas pu s'y faire, faute de focus clavier sous Xvfb ;
    elle est couverte par les tests du modèle.
- **Ce qui la remettrait en cause** : qu'un projecteur doive voiler ce qui est dessiné après
  lui, ou qu'une loupe doive montrer le voile. Il faudrait alors un champ qui le dise, dans une
  autre version.
