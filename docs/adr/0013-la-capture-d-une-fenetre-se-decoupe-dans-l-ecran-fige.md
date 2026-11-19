# ADR 0013 — La capture d'une fenêtre se découpe dans l'écran figé

- **Date** : 2026-11-19
- **Statut** : proposé
- **Portée** : le mode fenêtre de la sélection — `app/src/selection.rs`, `app/src/chaine.rs` —
  et le contrat `Capteur` d'`app/src/capture/`, qui n'a pas de capture de fenêtre.

## Contexte

Le premier retour d'un testeur (issue #9) : avec ⇧⌘5, on ne peut pas encore « sélectionner
uniquement une fenêtre ». La spécification prévoit le mode fenêtre, choisi par une lettre
dans la sélection — **F** dans la proposition (§ 6) —, sans dire d'où vient son image.

Ce qui existe déjà au moment du raccourci ([ADR 0010](0010-la-capture-se-fait-dans-l-application-par-screencapturekit-e.md)) :

- **l'image figée de chaque écran**, que la sélection montre plein cadre et où une zone se
  découpe (`Capteur::capturer_tout`) ;
- **la liste des fenêtres à l'écran**, de la plus en avant à la plus en arrière, avec leur
  cadre : sous macOS les bornes que donne `CGWindowListCopyWindowInfo`, sans l'ombre
  (`app/src/capture/macos.rs`, `kCGWindowBounds`) ; sous Windows le cadre visible, sans les
  bords de redimensionnement invisibles (`app/src/capture/windows.rs`,
  `DWMWA_EXTENDED_FRAME_BOUNDS`). Elle ne sert jusqu'ici qu'à la provenance d'une zone.

Le geste de référence du testeur est celui de macOS — ⇧⌘4 puis Espace : la fenêtre sous le
pointeur s'éclaire, un clic la prend, **entière même si une autre la couvre, avec son ombre
et ses coins transparents**. C'est ScreenCaptureKit qui le permet, en capturant une fenêtre
seule (`SCContentFilter(desktopIndependentWindow:)`) ; Windows Graphics Capture sait aussi
capturer une fenêtre par sa poignée.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| Découper le cadre de la fenêtre dans l'image figée de l'écran où on la choisit | Ce qu'on voit éclairé est ce qu'on obtient, au même instant que l'écran figé ; aucun appel système de plus ; le même code sur les trois systèmes, éprouvé sous Linux sur la capture factice | Pas d'ombre ni de coins transparents ; ce qui couvre la fenêtre est dans l'image ; une fenêtre à cheval sur deux écrans s'arrête au bord de celui où on la choisit | **retenue** |
| Capturer la fenêtre seule, par le système, au clic | Le rendu de ⇧⌘4 puis Espace : la fenêtre entière, découverte, avec son ombre, sur plusieurs écrans | Une seconde capture, prise **après** l'écran figé : la fenêtre a pu changer entre les deux — une infobulle partie, une vidéo avancée —, et l'image obtenue n'est plus celle qu'on a vue éclairée ; une méthode de plus au contrat `Capteur`, deux fois du code `unsafe` qui ne tourne que chez Yves, l'identifiant système de chaque fenêtre à garder dans `Fenetre` | écartée : elle échange la cohérence de l'instant figé contre un rendu, et elle ne se contrôle pas avant les essais |
| Capturer chaque fenêtre seule dès le raccourci, avec les écrans | Le rendu de macOS et l'instant figé à la fois | Une capture par fenêtre à chaque raccourci — souvent des dizaines —, avant même que la sélection paraisse : le délai qu'on voit, et la mémoire, pour une fenêtre qu'on ne prendra peut-être pas | écartée |

La deuxième option était la plus tentante : c'est le geste même que cite le testeur, et le
rendu d'Apple est celui que l'œil attend sur un Mac. Elle est écartée parce qu'elle casse ce
que l'écran figé garantit — la capture est ce qu'on a vu au moment du raccourci, menus
ouverts compris —, et qu'elle ajoute deux chemins de capture natifs qu'aucun test ne garde.

## Décision

La capture d'une fenêtre découpe son cadre dans l'image figée de l'écran où on la choisit, et
la fenêtre choisie fait la provenance de la capture ; le contrat `Capteur` ne capture pas de
fenêtre seule.

## Conséquences

- **Ce que ça coûte** : une fenêtre capturée n'a ni ombre ni coins transparents — les coins
  arrondis gardent le bureau qui est derrière ; une fenêtre couverte en partie l'est aussi
  dans la capture ; une fenêtre à cheval sur deux écrans est coupée au bord. Le testeur qui
  compare à ⇧⌘4 puis Espace verra la différence.
- **Ce que ça ferme** : rien de définitif. Le mode fenêtre, la barre des modes et la
  provenance ne dépendent pas d'où vient l'image ; seule la découpe changerait.
- **Ce qui la remettrait en cause** : que les essais montrent qu'on attend l'ombre ou la
  fenêtre découverte plus que l'instant figé. Une capture native viendrait alors **en plus**,
  par une touche à elle dans la sélection, sous un nouvel ADR.
