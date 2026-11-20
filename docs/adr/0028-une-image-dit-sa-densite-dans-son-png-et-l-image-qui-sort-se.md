# ADR 0028 — Une image dit sa densité dans son PNG, et l'image qui sort se réduit à 1× au choix

- **Date** : 2026-11-20
- **Statut** : proposé
- **Portée** : la densité des captures (issue #31) — où elle vit, comment elle passe de la
  capture aux sorties, et la réduction de l'image qui sort à 1×. Revient sur une phrase
  d'`encoder_png`, « aucune métadonnée », pas sur un ADR. Prolonge
  l'[ADR 0020](0020-le-filigrane-est-un-tampon-de-sortie-pose-par-le-c-ur-sur-l.md) — le
  tampon de sortie — sans le changer.

## Contexte

Sur un écran Rétina, une capture garde les pixels de l'écran : deux fois plus, de chaque
côté, que de points. Le PNG qui sortait de Capture-Craft ne le disait pas, et une
application qui se fie à la densité suppose alors celle d'un écran à 1× : 72 ppp sous macOS,
96 sous Windows. Elle affiche l'image au double de sa taille d'écran.

Mesuré le 2026-11-20 sur le Mac d'Yves, macOS 27.0.1, au niveau d'AppKit :

- un PNG de 800 pixels sans densité donne une `NSImage` de 800 points ;
- le même avec un bloc `pHYs` à 144 ppp donne 400 points ;
- le presse-papiers donne la même chose.

Mail, Pages et Notes affichent une `NSImage` : ils n'ont pas été essayés eux-mêmes.

Une page web, une issue ou une messagerie ne lisent pas la densité : une image à 2× y paraît
au double, quoi qu'en dise le fichier.

CleanShot X propose deux remèdes, réduire à 1× ou ajouter `@2x` au nom. Yves a choisi le
premier ([analyse](../analyse/cleanshot-x-application.md#la-densité-rétina--une-panne-qui-ne-se-voit-pas-tout-de-suite)).

Ce qui tient déjà, et ne doit pas céder :

- **un seul rendu** ([ADR 0004](0004-un-coeur-sans-dependance-systeme-et-un-seul-rendu.md)) ;
- **la bibliothèque** ([ADR 0011](0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md)) :
  l'original, à l'écart, n'est jamais touché ; l'image visible est réécrite quand elle ne
  correspond plus à ce que rend son document ;
- **le tampon de sortie** ([ADR 0020](0020-le-filigrane-est-un-tampon-de-sortie-pose-par-le-c-ur-sur-l.md)) :
  ce qui se pose sur l'image qui sort se règle dans la configuration, et n'entre jamais dans
  le document ;
- **les formats se figent à chaque version publiée**
  ([ADR 0017](0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md)), et
  s'écrivent dans la plus ancienne version qui les contient ;
- **une capture vient d'un seul écran** : une zone ou une fenêtre s'arrête au bord de celui
  où on la choisit. Elle a donc une seule densité.

## Options pesées

**Où vit la densité.**

| Option | Ce qui en découle |
|---|---|
| **Dans le PNG de l'original, bloc `pHYs`** | C'est sa place dans le format. Le document ne change pas, et l'empreinte de l'original la couvre. Une capture du système, qui porte déjà 144 ppp, la garde quand on la donne à `ccraft nouveau`. Le cœur doit lire et écrire un bloc de plus. |
| Un champ du document | Ouvre la version 3 du document, que la 0.4.0 refuse, pour dire ce que le PNG sait déjà dire. Une image donnée à `ccraft nouveau` n'aurait pas ce champ. |
| Ne rien garder, la déduire à la sortie | Impossible : à la sortie, l'écran n'est plus là — une capture de la bibliothèque, un autre poste. |

**Comment servir les pages web.**

- *Écrire la densité seulement* ne change rien pour elles.
- *Réduire toujours* jette des pixels que les applications du système savent afficher.
- **Les deux** : la densité par défaut, qui ne perd rien, et la réduction en réglage.

**Quand réduire.**

- *À la capture* : l'original perd ses pixels pour toujours, et l'éditeur travaille à 1×.
- **À la sortie** : l'original reste entier, et retirer le réglage rend les pixels. Les
  annotations et les masques se dessinent sur l'image entière, puis l'ensemble est réduit.

**Comment réduire.**

- *Bilinéaire* : flou.
- *Lanczos* : des halos autour du texte.
- **Moyenne des surfaces, sur des composantes prémultipliées** : chaque pixel est la moyenne
  exacte de ce qu'il recouvre — à 2×, un bloc de 2 × 2 — et un pixel transparent ne déteint
  pas.

## Décision

1. **Une image du cœur porte sa densité**, quand on la connaît. Le PNG la lit et l'écrit dans
   un bloc `pHYs`, en pixels par mètre, aux pixels carrés. `encoder_png` écrit les pixels et
   la densité, rien d'autre : ni date, ni logiciel, ni profil. Sans densité, il écrit à
   l'octet ce qu'il écrivait avant.
2. **À la capture**, la densité est les pixels par point de l'écran, multipliés par la base
   du système : 72 ppp sous macOS, 96 sous Windows. Comme la zone, elle se déduit des
   tailles, pas de ce qu'annonce l'écran. À 1×, l'image n'en dit pas, et s'écrit comme
   avant. Toute image tirée d'une autre la garde : la découpe, le rendu, le filigrane, le
   cadre.
3. **Un réglage, `reduire_a_1x`**, désactivé par défaut, ouvre la version 4 de la
   configuration. Il ramène à la base l'image qui sort : copie, glisser-déposer, image visible
   de la bibliothèque, export. La réduction vient en dernier, après le cadre, par la moyenne
   des surfaces, et l'image réduite ne dit plus de densité. L'original garde ses pixels.
4. **Le tampon de sortie est le seul chemin du rendu d'une image qui sort** : il pose le
   filigrane et réduit ensemble. Son filigrane ne se donne à personne d'autre : une sortie
   qui rendrait l'image sans lui n'aurait pas de filigrane non plus.
5. **`ccraft`** garde la densité de l'original, et ne réduit pas.

## Conséquences

- Une capture Rétina collée dans une application du système y paraît à sa taille d'écran ;
  avec le réglage, sur une page web aussi.
- Retirer le réglage rend les pixels : l'image visible de la bibliothèque est réécrite à sa
  sortie suivante, par le mécanisme de l'ADR 0011.
- Une capture à 1× et une capture d'avant la 0.5.0 s'écrivent à l'octet comme avant. Ces
  dernières n'ont pas de densité, et n'en auront pas : leur original n'en dit pas.
- Choisir la réduction écrit la configuration en version 4, que la 0.4.0 refuse, et le dit.
  Elle se met à jour d'elle-même.
- **Sous Windows, une copie perd encore la densité** : la copie passe par egui, qui encode
  son propre PNG. La réduction, elle, s'applique. #32 mettra au presse-papiers le PNG de
  Capture-Craft, à côté du fichier.
- **Gardé par des essais vus échouer** :
  - une densité perdue en route, par chaque chemin ;
  - une sortie qui échappe à la réduction ;
  - un filigrane réduit avec l'image au lieu d'être posé sur l'image entière ;
  - une image qui s'agrandit ;
  - un pixel transparent qui déteint ;
  - une image sans densité dont les octets changent.
- **Jamais vu** :
  - l'image dans Mail, Pages, Word ou Teams ;
  - une application Windows qui lit la densité.

## Suites

- #32 : le fichier et l'image au presse-papiers, et sous Windows le PNG de Capture-Craft,
  densité comprise.
- L'essai sur le Mac et le PC (`essai/A-ESSAYER.md`).
