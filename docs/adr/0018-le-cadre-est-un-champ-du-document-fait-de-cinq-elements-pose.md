# ADR 0018 — Le cadre est un champ du document fait de cinq éléments, posé après les annotations sans lire l'image

- **Date** : 2026-11-19
- **Statut** : proposé
- **Portée** : ce que le format du document dit d'un cadre (`coeur/src/document.rs`,
  `coeur/src/cadre.rs`), et ce que le rendu du cadre a le droit de lire. Le numéro de
  version suit l'[ADR 0017](0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md),
  dont la règle ne change pas.

## Contexte

L'issue #18 demande d'encadrer la capture « suivant une série de styles configurables
(simple, déchiré, ombres, relief…) ». L'analyse des outils voisins
([cadres](../analyse/cadres.md)) en tire six styles : sans cadre, filet, ombre, déchiré,
relief, passe-partout.

Trois faits contraignent la place du cadre :

- **La version 1 du format est figée, la version 2 ouverte.** La 0.1.0 a figé la version 1
  ([ADR 0007](0007-la-version-1-du-format-reste-ouverte.md)) ; la version 2, ouverte par
  l'étape numérotée, reçoit tout ajout jusqu'à la prochaine version publiée de l'outil, et
  chaque document s'écrit dans la plus ancienne version qui le contient
  ([ADR 0017](0017-le-format-passe-en-version-2-et-un-document-s-ecrit-dans-la.md)). Tout ce
  qui entre au format pour le cadre entre donc en version 2, et la 0.1.0 le refusera.
- **Un document se rouvre et se modifie.** Les annotations y restent modifiables ; c'est
  la raison d'être du format (ADR 0005). Un cadre qu'on ne pourrait plus changer après
  l'enregistrement serait le seul élément figé de l'image.
- **La garde du masque** (spécification, § 5.3 ; `coeur/src/rendu.rs`) : ce qu'un masque
  couvre ne doit se retrouver nulle part dans l'image aplatie. Une ombre ou un relief tirés
  des pixels de l'image — une ombre qui suit l'alpha, un biseau qui éclaircit le bord —
  porteraient au-dehors une trace de ce qui est dessous, si le cadre était calculé avant les
  masques ou à partir de l'origine.

## Options pesées

| Option | Ce qu'elle apporte | Ce qu'elle coûte | Verdict |
|---|---|---|---|
| **Un champ `cadre` du document, version 2, fait de cinq éléments — bord, bordure, ombre, marge, fond — et rendu par le cœur après les annotations, sans lire l'image** | Le cadre se rouvre et se change comme une annotation ; le même rendu partout (ADR 0004) ; un style de plus dans l'éditeur ne change pas le format ; le cadre ne peut rien révéler de ce qu'un masque couvre | Une version 2 que la 0.1.0 refuse — ce refus dit « version 2 inconnue », pas autre chose ; des styles dont le nom n'est pas dans le document : l'éditeur doit reconnaître un cadre pour en montrer le style | **retenue** |
| Des styles nommés dans le format : `"cadre": {"style": "dechire", "taille": "moyenne"}` | Un document plus court, qui dit ce que l'utilisateur a choisi | Chaque style ajouté ou retouché est un changement de format : changer l'allure d'un « filet moyen » changerait l'image de tous les documents existants, ce que l'ADR 0005 interdit sans nouvelle version. Les mesures dépendraient d'une échelle d'écran que le document ne connaît pas | écartée : fige l'allure des styles dans le format |
| Le cadre comme réglage d'export, hors du document — ce que fait l'outil Capture de Windows 11 avec sa bordure | Aucun changement de format, la 0.1.0 lit tout | Le cadre ne se rouvre pas ; deux exports du même document diffèrent selon les réglages de la machine ; l'image de la bibliothèque, aplatie à l'enregistrement (ADR 0011), ne le porterait pas | écartée : le cadre deviendrait le seul élément qui ne survit pas à l'enregistrement |
| Le cadre comme type d'annotation | Pas de champ nouveau : un type de plus dans `annotations` | Il agrandit l'image, ce qu'aucune annotation ne fait ; un ordre parmi les annotations qui n'a pas de sens (deux cadres ? un cadre sous une flèche ?) ; et c'est de toute façon une version 2 | écartée : même coût de version, et un modèle faux |

## Décision

Le cadre est un champ facultatif `cadre` du document, de la version 2 du format, fait
d'éléments — forme du bord, bordure, ombre, marge, fond — et non de styles nommés ; un
document qui le porte s'écrit en version 2, et un document de version 1 qui le porte est
refusé (ADR 0017) ; le cœur pose le cadre après les annotations, et ne lit l'image que pour
la recopier là où le bord la garde.

## Conséquences

- **Ce que ça coûte** : la version 0.1.0 refuse un document encadré, en le disant trop
  récent ; son cadre retiré, il s'écrit de nouveau en version 1. La version du cadre est dite
  une fois, `VERSION_DU_CADRE` dans `coeur/src/document.rs`, pour l'écriture comme pour la
  lecture — c'est un champ, que le `match` sans cas par défaut de l'ADR 0017 ne garde pas.
  Les styles de l'éditeur (`app/src/cadres.rs`) doivent reconnaître un cadre pour montrer
  le style qui l'a fait ; un cadre écrit à la main, qu'aucun style ne fait, s'affiche sous
  le style le plus proche et reste tel qu'écrit tant qu'on ne touche pas aux réglages.
- **Ce que ça coûte aussi** : rien dans le cadre ne peut s'adapter à l'image — pas d'ombre
  qui suit la transparence d'une fenêtre, pas de bordure dont la couleur vient du bord de la
  capture. Un tel effet devrait lire l'image annotée, masques compris, et prouver qu'il ne
  rapporte rien de ce qui est dessous.
- **Ce que ça ferme** : changer le dessin d'un élément — l'éclairage du relief, la forme
  des dents d'une déchirure, l'estompage de l'ombre — change l'image des documents
  existants. C'est un changement de version, comme celui d'une annotation ; le test
  `le_rendu_d_un_cadre_de_reference_est_fige` le signale.
- **Ce qui la remettrait en cause** : un cadre qui doive lire l'image (une ombre de
  fenêtre détourée, un cadre « appareil » qui s'ajuste au contenu), ou un besoin de styles
  partagés entre machines sous leur nom — des préréglages qui voyagent avec le document.

## Suites

- [Le format du document](../format-document.md) décrit la version 2 et le champ `cadre`.
- La spécification dit où le cadre se pose dans le rendu, et qu'il passe après les masques.
