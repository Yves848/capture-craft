# ADR 0032 — Le cadre posé d'office s'écrit dans la configuration comme un style de l'éditeur, et se dessine à chaque capture

- **Date** : 2026-11-20
- **Statut** : proposé
- **Portée** : le cadre de chaque capture (issue #42) — le champ `cadre` de la configuration,
  en version 5 (`coeur/src/configuration.rs`) ; sa lecture et sa composition avec le cadre
  d'une fenêtre (`app/src/cadres.rs`) ; son rangement (`app/src/chaine.rs`) ; son formulaire
  (`app/src/reglages.rs`). Prolonge l'[ADR 0031](0031-une-fenetre-capturee-recoit-d-office-un-cadre-ses-coins-un-fo.md).

## Contexte

Le cadre ne se posait qu'à la main, dans l'éditeur. Dans CleanShot X, Yves pose d'office un
filet d'un pixel autour de chaque capture. L'éditeur a six styles de cadre, chacun avec ses
réglages — taille, couleur, coins, fond, relief, côtés déchirés —, et les dessine en points,
convertis en pixels par une échelle (issue #18). Le document, lui, ne garde que le cadre
rendu, en pixels, sans le nom du style : « un style peut changer d'allure sans qu'un document
change de sens » (`app/src/cadres.rs`).

Une fenêtre capturée reçoit déjà son propre cadre (ADR 0031). Les deux doivent se composer :
un filet autour d'une fenêtre suit ses coins arrondis.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **La configuration écrit le style et ses réglages** — `filet`, `moyenne`, la couleur… —, et l'application le dessine à chaque capture | Le dessin des styles, déjà testé à toutes les échelles, sert tel quel ; chaque capture a sa densité et sa graine de déchirure ; la composition avec une fenêtre sait qu'elle compose un filet ; le formulaire relit exactement ce qu'il a écrit | Les noms des styles entrent dans le format de la configuration : en retirer un, ou le renommer, demandera une version | **retenue** |
| La configuration écrit un cadre du document, en points, que l'application convertit à chaque capture | Aucun nom nouveau dans un format | Une conversion de plus, champ par champ, où un champ oublié rendrait un filet trop fin sur un écran Retina, sans erreur ; la graine d'une déchirure figée pour toutes les captures ; un formulaire qui devine le style d'un cadre au plus proche | écartée |
| Un réglage par style, chacun à part | — | Six groupes de réglages pour un seul cadre | écartée |

## Décision

La configuration porte un champ `cadre`, absent par défaut : le style — `filet`, `ombre`,
`dechire`, `relief`, `passe_partout` —, sa taille, sa couleur, ses coins, son fond, son
relief, ses côtés. Seul le style est exigé ; le reste prend les valeurs de l'éditeur. Le champ
ouvre la version 5, comme les fenêtres détourées.

Au rangement, l'application lit ces réglages comme l'éditeur montre les siens, et dessine le
cadre à la densité de la capture, avec la graine de son image. Le cadre va dans le document :
l'éditeur le reconnaît, le change ou le retire, et l'original n'en sait rien.

Sur une fenêtre détourée, le cadre d'office prend les coins arrondis de la fenêtre et, s'il
n'en pose pas une à lui, son ombre ; il garde sa bordure, sa marge et son fond. Une
déchirure garde ses bords à elle.

## Conséquences

- **Ce que ça coûte** :
  - Les noms des styles et des tailles font partie du format. Changer l'allure d'un style
    change le cadre posé d'office à partir de la version qui la change ; pas celui des
    captures déjà rangées, que leur document garde.
  - L'aperçu des réglages ne montre pas le cadre : il montre le filigrane seul. Le cadre se
    voit sur la vignette de la capture suivante.
  - Une déchirure sur une fenêtre détourée perd les coins arrondis de la fenêtre là où elle
    ne déchire pas : le cœur n'a qu'un bord par cadre.
  - Le formulaire n'a pas de test : il a été vu sur l'écran virtuel.
- **Ce qui reste incertain** : rien n'a été vu sur l'écran du Mac ni sur celui du PC.
- **Ce qui la remettrait en cause** : un cadre que l'éditeur ne sait pas faire — un fond en
  dégradé, comme les fonds de CleanShot X : il demanderait d'abord un style, puis une version
  du format.
