# ADR 0040 — La rotation, le phylactère, le lien de la loupe et les repères : la version 5 du format

- **Date** : 2026-11-21
- **Statut** : proposé
- **Portée** :
  - Ce que les issues #45 à #49 ajoutent au document : ses champs (`coeur/src/document.rs`),
    leur rendu (`coeur/src/rendu.rs`, `coeur/src/bulle.rs`, `coeur/src/lien.rs`), leur boîte
    (`coeur/src/boite.rs`), l'assemblage (`coeur/src/assemblage.rs`).
  - L'éditeur qui les pose (`app/src/modele.rs`, `app/src/mise_en_page.rs`,
    `app/src/appli.rs`).
  - Ouvre la version 5 du format, selon
    l'[ADR 0017](0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md). La
    0.7.0 a figé la version 4
    ([ADR 0037](0037-le-projecteur-la-loupe-la-bulle-et-le-fond-degrade-la-versio.md)).

## Contexte

L'issue #44 veut faire de Capture-Craft un outil de manuels et de guides, au niveau de
CleanShot X et de Snagit. Cinq issues en précisent la suite :

- **#45 — la loupe** encadre d'office la zone qu'elle agrandit et la relie à sa lentille,
  dans plusieurs styles : net, bulle de bande dessinée, éclair.
- **#46 — le phylactère** : une bulle qui désigne une zone, dont la forme, la queue, l'ombre
  et la mise en forme du texte se règlent.
- **#47 — les règles** : graduées en haut et à gauche, d'où l'on tire des repères pour
  aligner.
- **#48 — le redimensionnement** : des poignées pour étirer en largeur et en hauteur, et une
  poignée de rotation.
- **#49 — l'alignement** :
  - sélection multiple ;
  - aligner et répartir sur la sélection, sur l'image ou sur les repères ;
  - aimantation à une grille, aux repères et aux autres annotations.

Le document dit tout ce qui se dessine, et il n'y a qu'un rendu
([ADR 0004](0004-un-coeur-sans-dependance-systeme-et-un-seul-rendu.md)). Tout ce qui
change l'image passe donc par le format, et la version 4 est figée : une rotation, une bulle
en nuage ou une loupe reliée ouvrent la version 5. L'éditeur, lui, peut tout ajouter sans
toucher au format tant que rien de nouveau ne se dessine : les poignées, l'alignement, la
répartition, la grille et l'aimant n'écrivent que des annotations de la version 4.

## Options pesées

**La rotation.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un champ `rotation`, en degrés, horaire, autour du centre du corps, sur le rectangle, l'ellipse et le texte seulement** | Les trois formes que leurs champs tiennent droites se tournent ; tourner une ligne, une flèche ou un crayon, c'est déplacer leurs points, ce que le format dit déjà | Chaque rendu et chaque boîte de ces trois types passe par une transformation ; la boîte d'une annotation tournée est l'englobant de ses coins tournés | **retenue** |
| Une transformation sur toute annotation | Un seul mécanisme | Un masque tourné quitte la grille des pixels, et sa garantie ([spécification](../specification.md), § 5.3) ne se démontre plus pixel par pixel. Une loupe tournée agrandit en biais, ce qui casse l'agrandissement au plus proche. Une flèche porterait deux façons de dire son angle | écartée |
| Pas de rotation dans le format, l'éditeur aplatit | Rien de nouveau à lire | Un texte tourné ne se retouche plus | écartée |

Le masque tourné n'est pas perdu : un masque en `contour`
([ADR 0023](0023-la-zone-d-un-masque-rectangle-ellipse-ou-contour-sur-la-gril.md)) couvre
déjà n'importe quel quadrilatère, au pixel près.

**Le phylactère.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Le texte à fond reçoit `forme`, `queue`, `bord`, `ombre` et `alignement` ; absents, il est la bulle de la version 4** | La bulle reste une annotation : elle se déplace, se tourne, se restyle d'un geste. Une bulle de la version 4 donne les mêmes octets, car son chemin n'a pas changé | Cinq champs facultatifs de plus sur le texte. Forme, bord et ombre demandent un fond, et une queue demande une pointe : le validateur les refuse sans eux | **retenue** |
| Un type `bulle` à part | Le nom dit l'objet | Les champs et les règles du texte en double, et deux façons d'écrire la bulle de la version 4 | écartée, comme dans l'ADR 0037 |
| Des formes libres, en chemin | Tout est possible | Plus rien ne garantit qu'un texte tient dans sa bulle, et l'éditeur ne saurait plus la régler | écartée |

**Le lien de la loupe.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un champ `lien` de la loupe : `net`, `pointille`, `faisceau`, `bulle`, `eclair` ; le détail se cerne d'un cadre de la forme et du trait de la lentille, posé à l'extérieur de la zone** | Le lien suit la lentille quand on la déplace. Rien n'entre dans le détail, et ce que la lentille montre ne change donc pas | Le rendu calcule l'enveloppe du cadre et de la lentille. Lentille et cadre qui se touchent ne se relient pas | **retenue** |
| Un cadre et une flèche posés à part | Rien de nouveau dans le format | Trois annotations qui ne bougent pas ensemble ; le cadre entrerait dans le détail agrandi | écartée |

**Les repères, la grille, les règles.**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Les repères dans le document, `reperes`, que le rendu ignore ; la grille et les règles valent pour la session** | Rouvrir une capture rend ses repères, qui s'annulent comme une annotation. Rien ne change à l'image | Un champ que le rendu ne lit pas, et des repères qui suivent leur capture quand on l'accole à une autre | **retenue** |
| Les repères pour la session seulement | Rien dans le format | Une mise en page reprise le lendemain n'a plus ses guides | écartée |
| Les repères dans la configuration | Partagés par toutes les captures | Un repère n'a de sens que sur son image | écartée |

## Décision

La version 5 du format ajoute :

- `rotation` au rectangle, à l'ellipse et au texte ;
- `forme`, `queue`, `bord`, `ombre` et `alignement` au texte ;
- `lien` à la loupe ;
- `reperes` au document.

Chacun ne s'écrit que s'il sert. Un document reste dans la plus ancienne version qui le
contient. Les poignées, l'alignement, la répartition, la grille et l'aimant appartiennent à
l'éditeur et n'entrent pas dans le format.

## Conséquences

- **Ce que ça coûte** :
  - `Annotation::version_requise` (`coeur/src/document.rs:670`) nomme chaque champ à la
    main : aucun `match` ne l'y oblige. Le test
    `chaque_element_de_la_mise_en_page_seul_fait_la_version_5` les prend un par un.
  - La boîte d'une annotation tournée, d'une bulle ombrée, d'une loupe reliée s'agrandit de ce
    qu'elles peignent hors de leur zone (`coeur/src/boite.rs`), sinon la vignette et l'aperçu
    les rogneraient.
  - Une bulle translucide à bord ou à queue en trait se peint opaque sur un calque, puis se
    pose avec son opacité : c'est la seule façon de ne pas foncer là où trait et fond se
    recouvrent.
  - L'éditeur tient un geste de plus par poignée, un aimant et des lignes de rappel. Un
    repère s'annule comme une annotation : `Etat` porte les repères.
- **Ce que ça ferme** :
  - un masque, une loupe ou un projecteur tournés ;
  - une bulle de forme libre ;
  - une loupe reliée à plusieurs détails ;
  - une grille enregistrée avec la capture.

  Chacun demanderait une version 6. Un document de la version 5 n'est pas lu par la 0.7.0,
  qui refuse d'office une version qu'elle ne connaît pas.
- **Ce qui reste incertain** :
  - L'interface n'a été vue que sur un écran virtuel du P720, sous Linux. Rien encore sur le
    Mac, où AppKit réalise la rangée de réglages, ni sur le PC.
  - La saisie d'une bulle au clavier n'a pas pu s'y faire, faute de focus clavier sous Xvfb.
    Elle est couverte par les tests du modèle.
  - La rangée d'une bulle choisie est longue : couleurs, formes, queues, habillage,
    alignement, tailles. Sa tenue dans une fenêtre étroite n'est pas vérifiée.
- **Ce qui la remettrait en cause** :
  - qu'un manuel demande de tourner un masque ou une loupe ;
  - que les repères doivent valoir pour toutes les captures d'un même mode opératoire.
