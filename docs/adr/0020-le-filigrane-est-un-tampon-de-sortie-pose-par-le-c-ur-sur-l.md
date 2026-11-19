# ADR 0020 — Le filigrane est un tampon de sortie, posé par le cœur sur l'image aplatie, jamais dans le document

- **Date** : 2026-11-19
- **Statut** : proposé
- **Portée** : où vit le filigrane de l'issue #21, qui le dessine, et à quels moments il se
  pose sur l'image qui sort de l'outil — la copie, l'image visible de la bibliothèque,
  l'export. Prolonge l'[ADR 0011](0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md)
  sans le changer.

## Contexte

L'issue #21 : « lors de la sauvegarde et/ou de la copie dans le presse-papiers, il faut
prévoir la possibilité d'ajouter un filigrane à l'image ». Deux sorties, réglables chacune
— l'une, l'autre, ou les deux.

Ce qui est déjà tenu, et ne doit pas céder :

- **ce qui sort de l'outil est aplati** (spécification § 5.2) : la vignette, le
  presse-papiers et le glisser-déposer ne prennent que ce que rend `bibliotheque::sortie`
  (`app/src/bibliotheque.rs:168`), le document rendu par le cœur ;
- **un seul rendu** ([ADR 0004](0004-un-coeur-sans-dependance-systeme-et-un-seul-rendu.md)) :
  ce que `ccraft` rend est ce que l'éditeur affiche et exporte ;
- **la bibliothèque** ([ADR 0011](0011-la-bibliotheque-sur-disque-l-image-aplatie-a-la-vue-l-origin.md)) :
  l'image visible est réécrite quand elle ne correspond plus au document ; l'original, à
  l'écart, n'est jamais touché ;
- **le format du document** se fige à chaque version publiée
  ([ADR 0007](0007-la-version-1-du-format-reste-ouverte.md),
  [ADR 0017](0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md)).

Un filigrane est un réglage de l'utilisateur — son nom, « Confidentiel », un logo —, pas un
élément d'une capture : il change avec l'année, l'employeur, le destinataire, et vaut pour
toutes les captures à la fois.

## Options pesées

**Où vit le filigrane**

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un tampon de sortie : réglé dans la configuration ([ADR 0019](0019-la-configuration-de-l-outil-est-un-seul-fichier-json-logo-co.md)), posé par le cœur sur l'image aplatie au moment où elle sort** | Le document et l'original restent ce qu'ils étaient ; changer ou retirer le filigrane, c'est changer un réglage, pas retoucher des captures ; deux sorties peuvent porter deux réglages différents ; le cœur le dessine, `ccraft rendre --filigrane` le vérifie au pixel près | L'image visible d'une capture dépend désormais du document **et** de la configuration : un réglage changé la rend périmée, il faut la réécrire (voir plus bas) | **retenue** |
| Une annotation `filigrane` dans le document | Le tentant : un type de plus dans le format, le même rendu, visible et déplaçable dans l'éditeur comme une flèche | Chaque capture porte sa copie du filigrane : le changer, c'est rouvrir chaque capture ; la copie et l'enregistrement ne peuvent pas en porter deux différents ; le format change — version 2 encore ouverte, mais la 0.1.0 refuserait alors toute capture filigranée — pour un réglage qui n'est pas une annotation | écartée |
| Brûlé dans l'image d'origine, à la capture | Rien à refaire ensuite | Détruit l'original, que l'ADR 0011 garde intact pour qu'on revienne sur un masque ; irréversible ; et faux pour la copie seule | écartée |
| Dessiné par l'application, en egui, à la copie | Proche de l'interface | Un second rendu, contre l'ADR 0004 ; `ccraft` ne pourrait pas le vérifier | écartée |

L'annotation était l'option tentante : elle ne demande rien de neuf, sauf un type, et
l'éditeur la montrerait. Elle est écartée parce qu'elle fait d'un réglage d'utilisateur une
propriété de chaque capture : l'issue demande un filigrane réglé une fois, dans la
configuration.

**À quels moments il se pose**

- **À l'enregistrement** : l'image visible de la bibliothèque est l'aplatie **plus** le
  filigrane de l'enregistrement — à la capture (`app/src/bibliotheque.rs:112`), à chaque
  enregistrement de l'éditeur (`app/src/fichiers.rs:221`), à la restauration
  (`app/src/bibliotheque.rs:573`) — et l'export de l'éditeur aussi
  (`app/src/appli.rs:364`). Le glisser-déposer emporte ce fichier : il porte ce filigrane.
- **À la copie** : l'image copiée part **toujours de l'aplatie**, avec le filigrane de la
  copie (`app/src/bibliotheque.rs:60`, `app/src/appli.rs:403`). Partie de l'image visible,
  elle porterait deux filigranes quand les deux sorties en ont un. Quand les deux sorties
  partagent le même, l'image visible déjà rendue sert telle quelle.
- **Quand le réglage change**, l'image visible d'une capture est réécrite à sa prochaine
  sortie — copiée ou glissée depuis la vignette ou la bibliothèque, enregistrée dans
  l'éditeur —, comme l'est déjà une image dont le document a changé hors de l'éditeur. Réécrire toute la
  bibliothèque à chaque changement a été écarté : un curseur qu'on fait glisser réécrirait
  des milliers de fichiers, et un filigrane retiré par erreur effacerait d'un coup celui de
  toutes les images.

**Comment il se dessine** : le calque du filigrane — texte, liseré, logo — est dessiné
opaque puis posé à l'opacité choisie, d'un bloc : posés chacun à demi transparents, le
liseré se verrait à travers les lettres. Hors de ce que le filigrane touche, l'image sort à
l'octet près, pixels translucides compris (`coeur/src/rendu.rs:136`).

## Décision

Le filigrane n'entre jamais dans le document ni dans l'original : il se règle dans la
configuration et le cœur le pose sur l'image aplatie au moment où elle sort — celui de
l'enregistrement sur l'image visible de la bibliothèque et sur l'export, celui de la copie
sur l'image copiée, qui part toujours de l'aplatie.

## Conséquences

- **Ce que ça coûte** : après un changement de réglage, les images visibles déjà rangées
  gardent l'ancien filigrane — dans le Finder, dans un dossier synchronisé — jusqu'à ce que
  l'outil les sorte à nouveau. C'est assumé et dit dans les réglages. Une image de la
  bibliothèque **sans document** — renommée, ou rangée par d'autres — ne se réécrit pas, et
  rien ne dit si elle porte déjà un filigrane : la copie pose le sien par-dessus.
- **Ce que ça ferme** : un filigrane propre à une capture, placé à la main dans l'éditeur.
  Ce serait une annotation, et un autre ADR.
- **Ce qui la remettrait en cause** : le besoin de retrouver, des mois plus tard, avec quel
  filigrane une image est partie — la configuration ne garde que le réglage en vigueur. Il
  faudrait alors l'inscrire dans la provenance du document, ce qui touche au format.

## Suites

- La spécification (§ 4.1) range le filigrane parmi ce qui suit la capture.
- `essai/configuration.json` et `ccraft rendre --filigrane` vérifient le dessin au pixel
  près sur chaque machine, comme l'essai du document.
